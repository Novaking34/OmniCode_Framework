// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-2 Unit Suite: 1:1 Mirror For `bedrock/scan.rs`           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/scan/scan_unit.rs               | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.unit.bedrock.scan                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 2 Pure Scanner Unit Isolation                                             | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 0 Vault Collider & Radix Parsers (`bedrock::scan`)                                | || [M.4] SYSTEM    ||
// || | @role          Stress FixedStr, 143/140/100 Collider, Bounded Radices, Room Walls & Four Schemas                | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Section Full Scanner Unit Bench)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only Tier-2 scanner test bench                                         | || [M.5] CHASSIS   ||
// || | @scale         O(N) 143/140/100 collider, radix saturation, 11 traps & 4 .toml/.tablet identity pairs           | || [M.5] SCALE     ||
// || | @seams         tests_unit_of: bedrock/scan.rs | pairs: TRACK0_DATA_SCHEMA_PAIRS                                 | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol & keeps #[test] strictly inside Block 4.                    | || [M.6] INVAR 2   ||
// || |                3. Validates Option A 143 [3,120], 140 [3,117], 100 [2,74] walls & all 4 ABI/profile twins.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Proverbs 16:2                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "All the ways of a man are clean in his own eyes; but the LORD weigheth the spirits."                       : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 139:23                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Search me, God, and know my heart. Try me, and know my thoughts."                                          : || [Z:-1] LIGHT    ||
// ||   : @principle     Scanner unit bench proves 143/140/100 colliders, bounded radices, and four schema pairs        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5608cfeeb0de6838699b80dc:664844ceee663fdef54a0fb9d115c54657eddc049c9d5802      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Stress-tests the low-level text and border scanner so it never misreads numbers,     : || [Z:-1] HUMAN    ||
// ||   :     drops inline notes, or accepts broken borders in 100-, 140-, or 143-column blueprints.                    : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Exercises parse_digits_u64, parse_hex_bounded, FixedStr<N>,           : || [Z:-1] ENGINE   ||
// ||   :     validate_tablet_room_row parity, all 11 ScanError traps, and 4 live TOML/tablet DataIdentity pairs.       : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Scanner & Harness Imports                          || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Scanner Imports | O.3 Suite Anchor | O.4 Trap Map Size | O.5 Model | O.6 Posture           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Common Harness Import | Z=0 MACHINE SURFACE ]-----------------------------------+ || [O.1] Z=0 BOX   ||
/*! Dedicated Tier-2 unit suite mirroring `bedrock/scan/{types,parse,vault,mod}.rs`. */                              // | || [O.1] DOC_M1    ||
use crate::common;                                                                                                   // | || [O.1] USE_CMN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Scanner Constants, PODs & Parser Surface Imports | Z=0 FIREWALL ]--------------------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::scan::{                                                                                         // | || [O.2] USE_SC1   ||
    DataIdentity, FixedStr, SCAN_BIT_PARSE, SCAN_BIT_TYPES, SCAN_BIT_VAULT, SCAN_INTERFACE_REV,                      // | || [O.2] USE_SC1B  ||
    SCAN_MASK_ALL, SCAN_MASK_NONE, SCAN_MASK_PARSE, SCAN_MASK_TYPES, SCAN_MODULE_ID,                                 // | || [O.2] USE_SC1C  ||
    SCAN_PARSE_MODULE_ID, SCAN_SUBMODULE_COUNT, SCAN_TYPES_MODULE_ID, SCAN_VAULT_MODULE_ID,                          // | || [O.2] USE_SC1D  ||
    SCHEMA_LAYER_CAP, SCHEMA_RANK_UNSET, SCHEMA_STR_CAP, SCHEMA_VER_CAP, ScanError, SourceFormat,                    // | || [O.2] USE_SC2   ||
    SourceOrigin, SourceZone, TABLET_LEGACY_COLS, TABLET_LEGACY_PILLAR_IDX,                                          // | || [O.2] USE_SC3   ||
    TABLET_LEGACY_ROOM_LEFT_IDX, TABLET_LEGACY_ROOM_RIGHT_IDX, TABLET_PILLAR_IDX,                                    // | || [O.2] USE_SC4   ||
    TABLET_ROOM_LEFT_IDX, TABLET_ROOM_RIGHT_IDX, TABLET_TRANSITIONAL_COLS,                                           // | || [O.2] USE_SC5   ||
    TABLET_TRANSITIONAL_PILLAR_IDX, TABLET_TRANSITIONAL_ROOM_RIGHT_IDX, TABLET_VAULT_COLS,                           // | || [O.2] USE_SC6A  ||
    clamp_u16, extract_gutter_bracket, hex_nibble, is_scan_parse_ready, is_scan_ready,                               // | || [O.2] USE_SC6B  ||
    is_scan_types_ready, is_scan_vault_ready, leading_token, parse_block_marker, parse_bool_ascii,                   // | || [O.2] USE_SC7   ||
    parse_i8_dec, parse_i16_dec, parse_room_marker, parse_tablet_identity, parse_toml_identity,                      // | || [O.2] USE_SC8   ||
    parse_toml_kv, parse_u8_dec, parse_u8_hex, parse_u8_range, parse_u16_dec, parse_u16_hex,                         // | || [O.2] USE_SC9   ||
    parse_u32_dec, parse_u64_dec, parse_u64_hex, room_matches_block, scan_all_leaves_ready,                          // | || [O.2] USE_SC10  ||
    scan_mask_is_coherent, scan_parse_status, scan_self_audit, scan_status, scan_types_status,                       // | || [O.2] USE_SC10B ||
    scan_vault_status, split_pipes, strip_cr, strip_toml_comment, trim_ascii, unquote_toml_str,                      // | || [O.2] USE_SC11  ||
    validate_ascii, validate_tablet_line, validate_tablet_room_row,                                                  // | || [O.2] USE_SC12  ||
};                                                                                                                   // | || [O.2] USE_SCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Scanner Unit Suite Anchor | Z=0 BOUNDS ]---------------------------------------------------------------+ || [O.3] Z=0 BOX   ||
const SCAN_UNIT_MODULE_ID: &str = "omnicode.track0.tests.unit.bedrock.scan";                                         // | || [O.3] SUITE_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Expected Trap Variants & Vault Tier Geometry Anchors | Z=0 SURFACE ]-----------------------------------+ || [O.4] Z=0 BOX   ||
const SCAN_TRAP_COUNT: usize = 11;                                                                                   // | || [O.4] TRAP_CNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Assembles the full scanner workbench and schema pair helpers for direct testing.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Imports 143/140/100 constants, PODs & all decoders for Block 3/4.       : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_heap=true                                                 : || [Z:-1] PROMISE  ||
// ||   : Scanner surface and schema pairs staged cleanly; yielding to Block 3 pure tier-width lookup helpers.          : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Pure Multi-Tier Pillar Lookup                               || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Pure Tier-Width Pillar Index Lookup (`expected_pillar_for_cols`)                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Multi-Tier Pillar Lookup | Z=0 NAVIGATION MAP ]-----------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Pure Tier-Width Pillar Index Oracle (`expected_pillar_for_cols`)                             | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure Tier-Width Pillar Oracle | Z=0 COGS ]----------------------------------------------------+ || [B.1] Z=0 BOX   ||
const fn expected_pillar_for_cols(cols: usize) -> Option<usize> {                                                    // | || [B.1] FN_EPIL   ||
    match cols {                                                                                                     // | || [B.1] EP_M      ||
        TABLET_VAULT_COLS => Some(TABLET_PILLAR_IDX),                                                                // | || [B.1] EP_143    ||
        TABLET_TRANSITIONAL_COLS => Some(TABLET_TRANSITIONAL_PILLAR_IDX),                                            // | || [B.1] EP_140    ||
        TABLET_LEGACY_COLS => Some(TABLET_LEGACY_PILLAR_IDX),                                                        // | || [B.1] EP_100    ||
        _ => None,                                                                                                   // | || [B.1] EP_NONE   ||
    }                                                                                                                // | || [B.1] EP_ME     ||
}                                                                                                                    // | || [B.1] FN_EPILE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps test suite wiring pure so synthetic row allocations stay strictly inside Block 4.: || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations in Block 3; #[test] benches own Block 4 fixtures. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 5 Static Pins, Self-Audit & 4-Section Scanner Unit Suite                          || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 5 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Unit Suite                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms 143/140/100 column rules, number decoders, and 4 schema pairs parse identically.         | || [A.0] HUMAN     ||
// || | WHY Systems: Locks 5 static pins; executes unit_scan_self_audit() and 4 exhaustive unit test sections.          | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=trim/radix | Throw=ScanError | Tripwire=Wall/Pillar/Hex/0xFB (+1/0/-1/NULL T4)              | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=5|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Option A, Transitional & Legacy Geometry Pins | Z=0 PINS ]--------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TABLET_VAULT_COLS == 143);                                                                     // | || [A.1] PIN_V143  ||
const _: () = assert!(TABLET_PILLAR_IDX == 122);                                                                     // | || [A.1] PIN_P143  ||
const _: () = assert!(TABLET_TRANSITIONAL_COLS == 140);                                                              // | || [A.1] PIN_V140  ||
const _: () = assert!(TABLET_LEGACY_COLS == 100);                                                                    // | || [A.1] PIN_V100  ||
const _: () = assert!(SCHEMA_STR_CAP == 64);                                                                         // | || [A.1] PIN_SCAP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Scanner Unit Bench Self-Audit Probe | Z=0 AUDIT ]------------------------------------------------------+ || [A.2] Z=0 BOX   ||
fn unit_scan_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    if SCAN_UNIT_MODULE_ID != "omnicode.track0.tests.unit.bedrock.scan"                                              // | || [A.2] SA_CHK1   ||
        || SCAN_MODULE_ID != "omnicode.track0.bedrock.scan"                                                          // | || [A.2] SA_CHK2   ||
        || SCAN_INTERFACE_REV != 5                                                                                   // | || [A.2] SA_CHK3   ||
        || SCAN_SUBMODULE_COUNT != 3                                                                                 // | || [A.2] SA_CHK4   ||
        || !scan_mask_is_coherent(SCAN_MASK_ALL)                                                                     // | || [A.2] SA_CHK5   ||
        || !scan_all_leaves_ready()                                                                                  // | || [A.2] SA_CHK6   ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("scan unit module ID or Floor 2B hub drifted");                                                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    scan_self_audit()                                                                                                // | || [A.2] SA_CALL   ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Scanner Unit Tests | Z=0 SUITE ]----------------------------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (Radices, TOML Comments, Caps/Dividers, Markers & 4 Schema Twins)                          // | || [A.3] SEC1      ||
fn build_row_100(inner: &str, gutter: &str) -> String { format!("|{inner:<75}|{gutter:<22}|") }                      // | || [A.3] FN_R100   ||
fn build_row_140(inner: &str, gutter: &str) -> String { format!("||{inner:<117}||{gutter:<17}||") }                  // | || [A.3] FN_R140   ||
fn build_row_143(inner: &str, gutter: &str) -> String { format!("||{inner:<120}||{gutter:<17}||") }                  // | || [A.3] FN_R143   ||
fn build_border(cols: usize, pillar: Option<usize>) -> String {                                                      // | || [A.3] FN_BDR    ||
    let mut row = vec![b'='; cols];                                                                                  // | || [A.3] BDR_VEC   ||
    row[0] = b'+';                                                                                                   // | || [A.3] BDR_L     ||
    row[cols - 1] = b'+';                                                                                            // | || [A.3] BDR_R     ||
    if let Some(p) = pillar { row[p] = b'+'; }                                                                       // | || [A.3] BDR_P     ||
    String::from_utf8(row).unwrap()                                                                                  // | || [A.3] BDR_RET   ||
}                                                                                                                    // | || [A.3] FN_BDRE   ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_unit_scan_sec1_always_pass_radix_kv_walls_and_identity_parity() {                                            // | || [A.3] T1_FN     ||
    assert_eq!(parse_u8_dec("0", 1), Ok(0));                                                                         // | || [A.3] T1_U8A    ||
    assert_eq!((parse_u8_dec("243", 1), parse_u8_dec("255", 1)), (Ok(243), Ok(255)));                                // | || [A.3] T1_U8B    ||
    assert_eq!(parse_u16_dec("65535", 1), Ok(u16::MAX));                                                             // | || [A.3] T1_U16    ||
    assert_eq!(parse_u32_dec("192000", 1), Ok(192_000));                                                             // | || [A.3] T1_U32A   ||
    assert_eq!(parse_u32_dec("4294967295", 1), Ok(u32::MAX));                                                        // | || [A.3] T1_U32B   ||
    assert_eq!(parse_u64_dec("17179869184", 1), Ok(17_179_869_184));                                                 // | || [A.3] T1_U64A   ||
    assert_eq!(parse_u64_dec("18446744073709551615", 1), Ok(u64::MAX));                                              // | || [A.3] T1_U64B   ||
    assert_eq!(parse_i8_dec("-128", 1), Ok(-128));                                                                   // | || [A.3] T1_I8A    ||
    assert_eq!((parse_i8_dec("-13", 1), parse_i8_dec("+127", 1)), (Ok(-13), Ok(127)));                               // | || [A.3] T1_I8B    ||
    assert_eq!(parse_i16_dec("-32768", 1), Ok(i16::MIN));                                                            // | || [A.3] T1_I16A   ||
    assert_eq!(parse_i16_dec("32767", 1), Ok(i16::MAX));                                                             // | || [A.3] T1_I16B   ||
    assert_eq!((hex_nibble(b'0'), hex_nibble(b'9')), (Some(0), Some(9)));                                            // | || [A.3] T1_HNA    ||
    assert_eq!((hex_nibble(b'a'), hex_nibble(b'F')), (Some(10), Some(15)));                                          // | || [A.3] T1_HNB    ||
    assert_eq!(parse_u8_hex("0x0", 1), Ok(0));                                                                       // | || [A.3] T1_H8A    ||
    assert_eq!((parse_u8_hex("0X0f", 1), parse_u8_hex("0xFF", 1)), (Ok(15), Ok(255)));                               // | || [A.3] T1_H8B    ||
    assert_eq!(parse_u16_hex("0x8000", 1), Ok(0x8000));                                                              // | || [A.3] T1_H16A   ||
    assert_eq!(parse_u16_hex("0xFFFF", 1), Ok(u16::MAX));                                                            // | || [A.3] T1_H16B   ||
    assert_eq!(parse_u64_hex("0x0000800000001000", 1), Ok(0x0000_8000_0000_1000));                                   // | || [A.3] T1_H64A   ||
    assert_eq!(parse_u64_hex("0xFFFFFFFFFFFFFFFF", 1), Ok(u64::MAX));                                                // | || [A.3] T1_H64B   ||
    assert_eq!(parse_bool_ascii(" true ", 1), Ok(true));                                                             // | || [A.3] T1_BLT    ||
    assert_eq!(parse_bool_ascii(" false ", 1), Ok(false));                                                           // | || [A.3] T1_BLF    ||
    assert_eq!(parse_u8_range("243..255", 1), Ok((243, 255)));                                                       // | || [A.3] T1_RNG    ||
    assert_eq!(strip_cr("line\r"), "line");                                                                          // | || [A.3] T1_CR     ||
    assert_eq!(trim_ascii(" \tOMNI\r "), "OMNI");                                                                    // | || [A.3] T1_TRM    ||
    assert_eq!(leading_token("  head (nav) | col"), "head");                                                         // | || [A.3] T1_LT     ||
    assert_eq!(strip_toml_comment("key = \"a\\\"#b\" # drop"), "key = \"a\\\"#b\" ");                                // | || [A.3] T1_SC     ||
    assert_eq!(parse_toml_kv("name = \"head\" # tail"), Some(("name", "\"head\"")));                                 // | || [A.3] T1_KV     ||
    assert_eq!(unquote_toml_str("\"head\""), Some("head"));                                                          // | || [A.3] T1_UQ     ||
    for b in 1u8..=5 { assert_eq!(parse_block_marker(&format!("BLOCK {b}: OK")), Some(b)); }                         // | || [A.3] T1_BM     ||
    assert_eq!(parse_room_marker("| ROOM 2.4: DATA"), Some((2, 4)));                                                 // | || [A.3] T1_RM1    ||
    assert_eq!(parse_room_marker("+---[ ROOM 3.0: MAP ]---+"), Some((3, 0)));                                        // | || [A.3] T1_RM2    ||
    assert_eq!(parse_room_marker("+ - [ ROOM 5.4: ECHO ] - +"), Some((5, 4)));                                       // | || [A.3] T1_RM3    ||
    assert!(room_matches_block(2, 2));                                                                               // | || [A.3] T1_RMB    ||
    assert_eq!(extract_gutter_bracket(" [B3] CTRL"), Some("B3"));                                                    // | || [A.3] T1_EGB    ||
    for cols in [100usize, 140, 143] {                                                                               // | || [A.3] T1_CAP_LP ||
        let p = expected_pillar_for_cols(cols).unwrap();                                                             // | || [A.3] T1_CAP_P  ||
        assert_eq!(validate_tablet_line(&build_border(cols, None), 1), Ok(None));                                    // | || [A.3] T1_CAP    ||
        assert_eq!(validate_tablet_line(&build_border(cols, Some(p)), 2), Ok(None));                                 // | || [A.3] T1_DIV    ||
    }                                                                                                                // | || [A.3] T1_CAP_E  ||
    for (toml_rel, tablet_rel) in common::TRACK0_DATA_SCHEMA_PAIRS {                                                 // | || [A.3] T1_SCH_LP ||
        let toml_id = parse_toml_identity(&common::track0_file(toml_rel)).unwrap();                                  // | || [A.3] T1_TOML   ||
        let tab_id = parse_tablet_identity(&common::track0_file(tablet_rel)).unwrap();                               // | || [A.3] T1_TAB    ||
        assert!(toml_id.same_contract(&tab_id), "{toml_rel} vs {tablet_rel}");                                       // | || [A.3] T1_PAIR   ||
        assert_eq!((toml_id.rank, tab_id.origin.block), (0, 2));                                                     // | || [A.3] T1_ORIG1  ||
        assert_eq!(tab_id.origin.format, SourceFormat::Tablet);                                                      // | || [A.3] T1_ORIG2  ||
    }                                                                                                                // | || [A.3] T1_SCH_E  ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (Fault Inversion, Widths, Room Walls & Bounded Radix Rejections)                            // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_unit_scan_sec2_never_fail_rejects_wall_pillar_room_and_bounds() {                                            // | || [A.3] T2_FN     ||
    assert_eq!(validate_ascii("ok\nbad \u{2014}".as_bytes()), Err(ScanError::NonAscii(2)));                          // | || [A.3] T2_ASC1   ||
    assert_eq!(validate_ascii(b"\x00"), Err(ScanError::NonAscii(1)));                                                // | || [A.3] T2_ASC2   ||
    assert_eq!(validate_ascii(b"ok\n\x7F"), Err(ScanError::NonAscii(2)));                                            // | || [A.3] T2_ASC3   ||
    assert_eq!(validate_tablet_line("#!/bin/sh", 1), Err(ScanError::ExecutableViolation(1)));                        // | || [A.3] T2_SHB    ||
    for bad_len in [99usize, 142, 144] {                                                                             // | || [A.3] T2_WL_LP  ||
        assert_eq!(validate_tablet_line(&"x".repeat(bad_len), 7), Err(ScanError::WallFracture(7)));                  // | || [A.3] T2_WL     ||
    }                                                                                                                // | || [A.3] T2_WL_E   ||
    let bad_pillar = format!("|{}X{}|", " ".repeat(75), " ".repeat(22));                                             // | || [A.3] T2_BP1    ||
    let bad_140_pillar = format!("||{}X {}||", " ".repeat(117), " ".repeat(17));                                     // | || [A.3] T2_BP2    ||
    let bad_143_pillar = format!("||{}X {}||", " ".repeat(120), " ".repeat(17));                                     // | || [A.3] T2_BP3    ||
    assert_eq!(validate_tablet_line(&bad_pillar, 8), Err(ScanError::PillarFracture(8)));                             // | || [A.3] T2_BP1A   ||
    assert_eq!(validate_tablet_line(&bad_140_pillar, 9), Err(ScanError::PillarFracture(9)));                         // | || [A.3] T2_BP2A   ||
    assert_eq!(validate_tablet_line(&bad_143_pillar, 10), Err(ScanError::PillarFracture(10)));                       // | || [A.3] T2_BP3A   ||
    let bad_div = build_border(143, Some(121));                                                                      // | || [A.3] T2_BDV1   ||
    assert_eq!(validate_tablet_line(&bad_div, 2), Err(ScanError::PillarFracture(2)));                                // | || [A.3] T2_BDV2   ||
    for room_len in [75usize, 117, 120] {                                                                            // | || [A.3] T2_RM_LP  ||
        let mut no_gutter = vec![b' '; room_len];                                                                    // | || [A.3] T2_RM_NG  ||
        no_gutter[0] = b'|'; no_gutter[room_len - 2] = b'|';                                                         // | || [A.3] T2_RM_NB  ||
        assert!(!validate_tablet_room_row(core::str::from_utf8(&no_gutter).unwrap()));                               // | || [A.3] T2_RM_NA  ||
        let mut mismatch = vec![b' '; room_len];                                                                     // | || [A.3] T2_RM_MM  ||
        mismatch[1] = b'+'; mismatch[room_len - 2] = b'|';                                                           // | || [A.3] T2_RM_MB  ||
        assert!(!validate_tablet_room_row(core::str::from_utf8(&mismatch).unwrap()));                                // | || [A.3] T2_RM_MA  ||
    }                                                                                                                // | || [A.3] T2_RM_E   ||
    assert!(!validate_tablet_room_row(&" ".repeat(119)));                                                            // | || [A.3] T2_RM119  ||
    assert_eq!(parse_u8_dec("", 1), Err(ScanError::InvalidNumber(1)));                                               // | || [A.3] T2_EMP    ||
    assert_eq!(parse_u8_dec("256", 2), Err(ScanError::InvalidNumber(2)));                                            // | || [A.3] T2_O8     ||
    assert_eq!(parse_u16_dec("65536", 3), Err(ScanError::InvalidNumber(3)));                                         // | || [A.3] T2_O16    ||
    assert_eq!(parse_u32_dec("4294967296", 4), Err(ScanError::InvalidNumber(4)));                                    // | || [A.3] T2_O32    ||
    assert_eq!(parse_u64_dec("18446744073709551616", 5), Err(ScanError::InvalidNumber(5)));                          // | || [A.3] T2_O64    ||
    assert_eq!(parse_i8_dec("128", 6), Err(ScanError::InvalidNumber(6)));                                            // | || [A.3] T2_OI8P   ||
    assert_eq!(parse_i8_dec("-129", 7), Err(ScanError::InvalidNumber(7)));                                           // | || [A.3] T2_OI8N   ||
    assert_eq!(parse_i16_dec("- 5", 8), Err(ScanError::InvalidNumber(8)));                                           // | || [A.3] T2_ISPC   ||
    assert_eq!(parse_i16_dec("-32769", 9), Err(ScanError::InvalidNumber(9)));                                        // | || [A.3] T2_OI16N  ||
    assert_eq!(parse_i16_dec("32768", 10), Err(ScanError::InvalidNumber(10)));                                       // | || [A.3] T2_OI16P  ||
    assert_eq!(parse_u8_hex("0x00FF", 1), Err(ScanError::InvalidHex(1)));                                            // | || [A.3] T2_H8W    ||
    assert_eq!(parse_u8_hex("FF", 2), Err(ScanError::InvalidHex(2)));                                                // | || [A.3] T2_H8P    ||
    assert_eq!(parse_u8_hex("0xGG", 3), Err(ScanError::InvalidHex(3)));                                              // | || [A.3] T2_H8B    ||
    assert_eq!(parse_u16_hex("0x10000", 4), Err(ScanError::InvalidHex(4)));                                          // | || [A.3] T2_H16W   ||
    assert_eq!(parse_u64_hex("0x10000000000000000", 5), Err(ScanError::InvalidHex(5)));                              // | || [A.3] T2_H64W   ||
    assert_eq!(parse_bool_ascii("TRUE", 1), Err(ScanError::InvalidBool(1)));                                         // | || [A.3] T2_BL     ||
    assert_eq!(parse_u8_range("243-255", 1), Err(ScanError::InvalidField(1)));                                       // | || [A.3] T2_RNG1   ||
    assert_eq!(parse_u8_range("243..256", 2), Err(ScanError::InvalidNumber(2)));                                     // | || [A.3] T2_RNG2   ||
    assert_eq!(parse_toml_kv("[schema]"), None);                                                                     // | || [A.3] T2_KV1    ||
    assert_eq!(parse_toml_kv("= val"), None);                                                                        // | || [A.3] T2_KV2    ||
    assert_eq!(split_pipes::<3>("| a | b |"), None);                                                                 // | || [A.3] T2_SP1    ||
    assert_eq!(split_pipes::<2>("| a | b | c |"), None);                                                             // | || [A.3] T2_SP2    ||
    assert!(!room_matches_block(0, 0) && !room_matches_block(6, 6));                                                 // | || [A.3] T2_RMB1   ||
    assert!(!room_matches_block(2, 3));                                                                              // | || [A.3] T2_RMB2   ||
    assert!(FixedStr::<4>::from_checked_str("", 1).is_err());                                                        // | || [A.3] T2_FS1    ||
    assert!(FixedStr::<4>::from_checked_str("too_long", 2).is_err());                                                // | || [A.3] T2_FS2    ||
    assert_eq!(parse_toml_identity(b"#!/bin/sh\n"), Err(ScanError::ExecutableViolation(1)));                         // | || [A.3] T2_TSH    ||
    assert_eq!(                                                                                                      // | || [A.3] T2_TINC1  ||
        parse_toml_identity(b"[schema]\nid = \"only_one\"\n"),                                                       // | || [A.3] T2_TINC2  ||
        Err(ScanError::ParityMismatch),                                                                              // | || [A.3] T2_TINC3  ||
    );                                                                                                               // | || [A.3] T2_TINC4  ||
    assert_eq!(parse_tablet_identity(b""), Err(ScanError::ParityMismatch));                                          // | || [A.3] T2_BINC   ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (3 Tier Geometries, FixedStr, 11 Traps & DataIdentity Contract)                             // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_unit_scan_sec3_invariants_cols_caps_traps_and_origins() {                                                    // | || [A.3] T3_FN     ||
    assert_eq!((TABLET_VAULT_COLS, TABLET_PILLAR_IDX), (143, 122));                                                  // | || [A.3] T3_G143A  ||
    assert_eq!((TABLET_ROOM_LEFT_IDX, TABLET_ROOM_RIGHT_IDX), (3, 120));                                             // | || [A.3] T3_G143B  ||
    assert_eq!((TABLET_TRANSITIONAL_COLS, TABLET_TRANSITIONAL_PILLAR_IDX), (140, 119));                              // | || [A.3] T3_G140A  ||
    assert_eq!(TABLET_TRANSITIONAL_ROOM_RIGHT_IDX, 117);                                                             // | || [A.3] T3_G140B  ||
    assert_eq!((TABLET_LEGACY_COLS, TABLET_LEGACY_PILLAR_IDX), (100, 76));                                           // | || [A.3] T3_G100A  ||
    assert_eq!((TABLET_LEGACY_ROOM_LEFT_IDX, TABLET_LEGACY_ROOM_RIGHT_IDX), (2, 74));                                // | || [A.3] T3_G100B  ||
    assert_eq!(                                                                                                      // | || [A.3] T3_CAPS1  ||
        (SCHEMA_STR_CAP, SCHEMA_LAYER_CAP, SCHEMA_VER_CAP, SCHEMA_RANK_UNSET),                                       // | || [A.3] T3_CAPS2  ||
        (64, 32, 24, 255),                                                                                           // | || [A.3] T3_CAPS3  ||
    );                                                                                                               // | || [A.3] T3_CAPS4  ||
    let row100 = build_row_100(&format!(" | {:<69} | ", "a | b | c"), "[B3]");                                       // | || [A.3] T3_R100   ||
    let p100 = validate_tablet_line(&row100, 5).unwrap().unwrap();                                                   // | || [A.3] T3_P100   ||
    assert!(validate_tablet_room_row(p100.inner));                                                                   // | || [A.3] T3_A100A  ||
    assert_eq!(split_pipes::<3>(p100.inner), Some(["a", "b", "c"]));                                                 // | || [A.3] T3_A100B  ||
    let row140 = build_row_140(&format!(" | {:<111} | ", "x | y | z"), " [140]");                                    // | || [A.3] T3_R140   ||
    let p140 = validate_tablet_line(&row140, 6).unwrap().unwrap();                                                   // | || [A.3] T3_P140   ||
    assert!(validate_tablet_room_row(p140.inner));                                                                   // | || [A.3] T3_A140A  ||
    assert_eq!(split_pipes::<3>(p140.inner), Some(["x", "y", "z"]));                                                 // | || [A.3] T3_A140B  ||
    let row143 = build_row_143(&format!(" | {:<114} | ", "p | q | r"), " [143]");                                    // | || [A.3] T3_R143   ||
    let p143 = validate_tablet_line(&row143, 7).unwrap().unwrap();                                                   // | || [A.3] T3_P143   ||
    assert!(validate_tablet_room_row(p143.inner));                                                                   // | || [A.3] T3_A143A  ||
    assert_eq!(split_pipes::<3>(p143.inner), Some(["p", "q", "r"]));                                                 // | || [A.3] T3_A143B  ||
    let fs = FixedStr::<4>::from_str_trunc("SCAN_OVERFLOW");                                                         // | || [A.3] T3_FS1    ||
    assert_eq!(                                                                                                      // | || [A.3] T3_FS2A   ||
        (fs.len(), fs.is_empty(), fs.as_str(), fs.as_bytes()),                                                       // | || [A.3] T3_FS2B   ||
        (4, false, "SCAN", b"SCAN".as_slice()),                                                                      // | || [A.3] T3_FS2C   ||
    );                                                                                                               // | || [A.3] T3_FS2D   ||
    assert!(FixedStr::<4>::default().is_empty());                                                                    // | || [A.3] T3_FS3A   ||
    assert_eq!(format!("{fs}"), "SCAN");                                                                             // | || [A.3] T3_FS3B   ||
    assert_eq!(format!("{fs:?}"), "\"SCAN\"");                                                                       // | || [A.3] T3_FS3C   ||
    assert_eq!(clamp_u16(usize::MAX), u16::MAX);                                                                     // | || [A.3] T3_CLAMP  ||
    let cases = [                                                                                                    // | || [A.3] T3_CASES  ||
        (ScanError::ExecutableViolation(1), 0xF3),                                                                   // | || [A.3] T3_C01    ||
        (ScanError::MissingBlock(2), 0xF3),                                                                          // | || [A.3] T3_C02    ||
        (ScanError::WallFracture(3), 0xF9),                                                                          // | || [A.3] T3_C03    ||
        (ScanError::PillarFracture(4), 0xF9),                                                                        // | || [A.3] T3_C04    ||
        (ScanError::InvalidField(5), 0xF9),                                                                          // | || [A.3] T3_C05    ||
        (ScanError::NonAscii(6), 0xFB),                                                                              // | || [A.3] T3_C06    ||
        (ScanError::InvalidNumber(7), 0xFB),                                                                         // | || [A.3] T3_C07    ||
        (ScanError::InvalidHex(8), 0xFB),                                                                            // | || [A.3] T3_C08    ||
        (ScanError::InvalidBool(9), 0xFB),                                                                           // | || [A.3] T3_C09    ||
        (ScanError::CountMismatch { expected: 13, found: 1 }, 0xFB),                                                 // | || [A.3] T3_C10    ||
        (ScanError::ParityMismatch, 0xFB),                                                                           // | || [A.3] T3_C11    ||
    ];                                                                                                               // | || [A.3] T3_CE     ||
    assert_eq!(cases.len(), SCAN_TRAP_COUNT);                                                                        // | || [A.3] T3_CLEN   ||
    for (err, trap) in cases {                                                                                       // | || [A.3] T3_CLP    ||
        assert_eq!(err.trap_sentinel(), trap);                                                                       // | || [A.3] T3_CTRAP  ||
        assert!(!format!("{err}").is_empty());                                                                       // | || [A.3] T3_CDISP  ||
    }                                                                                                                // | || [A.3] T3_CLE    ||
    assert_eq!(SourceFormat::Compiled.as_tag(), "compiled");                                                         // | || [A.3] T3_SF1    ||
    assert_eq!((SourceFormat::Toml.as_tag(), SourceFormat::Tablet.as_tag()), ("toml", "tablet"));                    // | || [A.3] T3_SF2    ||
    assert_eq!(                                                                                                      // | || [A.3] T3_SZ1A   ||
        (SourceZone::WholeFile.as_tag(), SourceZone::TomlSection.as_tag()),                                          // | || [A.3] T3_SZ1B   ||
        ("file", "section"),                                                                                         // | || [A.3] T3_SZ1C   ||
    );                                                                                                               // | || [A.3] T3_SZ1D   ||
    assert_eq!(SourceZone::TabletInner.as_tag(), "inner");                                                           // | || [A.3] T3_SZ2    ||
    assert_eq!(SourceZone::TabletInnerAndGutter.as_tag(), "inner+gutter");                                           // | || [A.3] T3_SZ3    ||
    let mut orig = SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 3, 3, 2, 79);                          // | || [A.3] T3_ORG    ||
    orig.record_line(88);                                                                                            // | || [A.3] T3_OR1    ||
    orig.record_line(70);                                                                                            // | || [A.3] T3_OR2    ||
    assert_eq!((orig.format, orig.line_start, orig.line_end), (SourceFormat::Tablet, 70, 88));                       // | || [A.3] T3_ORA    ||
    let raw_sid = common::track0_file("data/abi/sentinels/sentinels.toml");                                          // | || [A.3] T3_DI0    ||
    let base_id: DataIdentity = parse_toml_identity(&raw_sid).unwrap();                                              // | || [A.3] T3_DI1    ||
    let mut diff_rank = base_id;                                                                                     // | || [A.3] T3_DI2    ||
    diff_rank.rank = 1;                                                                                              // | || [A.3] T3_DI3    ||
    diff_rank.origin = SourceOrigin::compiled();                                                                     // | || [A.3] T3_DI4    ||
    assert!(!base_id.same_contract(&diff_rank));                                                                     // | || [A.3] T3_DI5    ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (Self-Audit & Module Readiness Convergence)                                                  // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_unit_scan_sec4_emergence_readiness() {                                                                       // | || [A.3] T4_FN     ||
    assert!(unit_scan_self_audit().is_ok());                                                                         // | || [A.3] T4_SA     ||
    assert_eq!((SCAN_BIT_TYPES | SCAN_BIT_PARSE | SCAN_BIT_VAULT), SCAN_MASK_ALL);                                   // | || [A.3] T4_MSK1   ||
    assert!(scan_mask_is_coherent(SCAN_MASK_NONE) && scan_mask_is_coherent(SCAN_MASK_TYPES));                        // | || [A.3] T4_MSK2   ||
    assert!(scan_mask_is_coherent(SCAN_MASK_PARSE) && scan_mask_is_coherent(SCAN_MASK_ALL));                         // | || [A.3] T4_MSK3   ||
    assert_eq!((0u8..=SCAN_MASK_ALL).filter(|&m| scan_mask_is_coherent(m)).count(), 4);                              // | || [A.3] T4_4OF8   ||
    assert!(is_scan_types_ready() && scan_types_status() == "READY");                                                // | || [A.3] T4_L0     ||
    assert!(is_scan_parse_ready() && scan_parse_status() == "READY");                                                // | || [A.3] T4_L1     ||
    assert!(is_scan_vault_ready() && scan_vault_status() == "READY");                                                // | || [A.3] T4_L2     ||
    assert_eq!(SCAN_TYPES_MODULE_ID, "omnicode.track0.bedrock.scan.types");                                          // | || [A.3] T4_LID0   ||
    assert_eq!(SCAN_PARSE_MODULE_ID, "omnicode.track0.bedrock.scan.parse");                                          // | || [A.3] T4_LID1   ||
    assert_eq!(SCAN_VAULT_MODULE_ID, "omnicode.track0.bedrock.scan.vault");                                          // | || [A.3] T4_LID2   ||
    assert!(is_scan_ready());                                                                                        // | || [A.3] T4_SR     ||
    assert_eq!(scan_status(), "READY");                                                                              // | || [A.3] T4_SS     ||
    assert!(is_scan_unit_ready());                                                                                   // | || [A.3] T4_UR     ||
    assert_eq!(scan_unit_status(), "READY");                                                                         // | || [A.3] T4_US     ||
    assert_eq!(SCAN_UNIT_BENCH_MODULE_ID, "omnicode.track0.tests.unit.bedrock.scan");                                // | || [A.3] T4_UID    ||
}                                                                                                                    // | || [A.3] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Scanner Unit Readiness Probe, 4 T4 Switch Positions & Psalms 139:23 Seal                   || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms the 143/140/100 scanner tests, decoders, and all 4 schema pairs passed completely.       | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_scan_unit_ready(), scan_unit_status(), SCAN_UNIT_BENCH_MODULE_ID & T4 handoff.          | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 5 static pins, self-audit, and 4 unit test sections in Block 4.            | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_scan_unit_ready() -> bool { unit_scan_self_audit().is_ok() }                                                   // | || [C.1] FN_RDY    ||
fn scan_unit_status() -> &'static str {                                                                              // | || [C.1] FN_STS1   ||
    if is_scan_unit_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 5 static pins + 4 unit tests green; 143/140/100 colliders, radices & 4 schema pairs verified.    | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Scanner unit bench idle at equilibrium ready for SentinelReader and RegisterReader tests.        | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Shifted pillar, room wall mismatch, or radix overflow triggers ScanError trap immediately.       | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Vault col pin drift, shebang injection, or scan_self_audit failure halts downstream parsing.     | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Scanner Unit Bench Identity Seal | Z=0 SEAL ]------------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for the `bedrock/scan.rs` unit bench. */                                      // | || [C.3] DOC_ID    ||
pub const SCAN_UNIT_BENCH_MODULE_ID: &str = "omnicode.track0.tests.unit.bedrock.scan";                               // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Psalms 139:23) | Z=-1 SANCTUARY ]-------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | SEARCH ME, GOD, AND KNOW MY HEART ] ------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Romans 13:14 (open:WEB) [C116.100[0-+-0]]                                                : || [Z:-1] 3RD KEY  ||
// ||   :   "But put on the Lord Jesus Christ, and make no provision for the flesh, for its lusts."                     : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
