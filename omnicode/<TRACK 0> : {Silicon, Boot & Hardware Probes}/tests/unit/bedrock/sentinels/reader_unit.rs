// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Tier-2 Unit Suite: 1:1 Mirror For `sentinels/reader.rs`       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/sentinels/reader_unit.rs        | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.unit.bedrock.sentinels.reader                                              | || [M.2] IDENTITY  ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Tier 2 Sentinels Reader Unit Isolation                                         | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 0 Dual Sentinels Reader (`bedrock/sentinels/reader.rs`)                           | || [M.4] SYSTEM    ||
// || | @role          Stress Option A 143-Col Walls, Pillar Faults, Line Origins & Flush Line Traps                    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 4-Section Isolated Reader Tests)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only Tier-2 test module                                                | || [M.5] CHASSIS   ||
// || | @scale         O(N) pure buffer dual parse checks + 13-slot provenance span verification                        | || [M.5] SCALE     ||
// || | @seams         tests_unit_of: bedrock/sentinels/reader.rs | reads: data/abi/sentinels.{toml,tablet}             | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 4-Section Micro Protocol & keeps #[test] strictly inside Block 4.                    | || [M.6] INVAR 2   ||
// || |                3. Verifies Option A 143-col sentinels.tablet rows, pillar traps, InvalidField(ln) & 13 spans.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 62:6                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "I have set watchmen upon thy walls, O Jerusalem, which shall never hold their peace                        : || [Z:-1] ANCHOR   ||
// ||   :    day nor night: ye that make mention of the LORD, keep not silence,"                                        : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Proverbs 2:8                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "that he may guard the paths of justice, and preserve the way of his saints."                               : || [Z:-1] LIGHT    ||
// ||   : @principle Unit sentinel reader proves dual TOML/tablet convergence, line origins, and wall traps             : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5cc99ba8b073a80accaf4ffd:458210e84864e0d10c4f03dcefe4bf8581caafd187a2ce04      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Proves .toml and 143-col .tablet sentinel files decode identically & report lines.   : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Exercises parse_sentinels_*_with_trace, PillarFracture & line traps.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Harness & Reader Imports                           || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Imports | O.3 Paths | O.4 Bounds | O.5 Dual Model | O.6 Intake Gate                        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation | Z=0 MACHINE SURFACE ]-----------------------------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Dedicated Tier-2 unit suite mirroring `bedrock/sentinels/reader.rs`. */                                          // | || [O.1] DOC_M1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Test Harness & Sentinels Reader Imports | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] Z=0 BOX   ||
use crate::common;                                                                                                   // | || [O.2] USE_CMN   ||
use omnicode_track0::scan::{                                                                                         // | || [O.2] USE_SC1   ||
    ScanError, SourceFormat, SourceZone, TABLET_VAULT_COLS, strip_toml_comment, trim_ascii,                          // | || [O.2] USE_SC2   ||
};                                                                                                                   // | || [O.2] USE_SC3   ||
use omnicode_track0::sentinels::{SENTINEL_COUNT, SentinelCode};                                                      // | || [O.2] USE_SC4   ||
use omnicode_track0::readers::sentinels::{                                                                           // | || [O.2] USE_SR1   ||
    SENTINEL_READER_MODULE_ID, is_sentinel_reader_ready, parse_sentinels_tablet,                                     // | || [O.2] USE_SR2   ||
    parse_sentinels_tablet_with_trace, parse_sentinels_toml, parse_sentinels_toml_with_trace,                        // | || [O.2] USE_SR3   ||
    sentinel_reader_self_audit, sentinel_reader_status,                                                              // | || [O.2] USE_SR4   ||
};                                                                                                                   // | || [O.2] USE_SR5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Disk Fixture Relative Paths | Z=0 PATHS ]--------------------------------------------------------------+ || [O.3] Z=0 BOX   ||
const SENT_TOML_REL: &str = "data/abi/sentinels.toml";                                                               // | || [O.3] TOML_PTH  ||
const SENT_TAB_REL: &str = "data/abi/sentinels.tablet";                                                              // | || [O.3] TAB_PTH   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Expected Sentinel Slot Count & Surface Bounds | Z=0 SURFACE ]------------------------------------------+ || [O.4] Z=0 BOX   ||
const SENT_READER_UNIT_SLOTS: usize = SENTINEL_COUNT;                                                                // | || [O.4] SLOTS_13  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms dual readers parse all 13 slots and pinpoint exact header & slot line numbers.: || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Imports 143-col TABLET_VAULT_COLS, PillarFracture & trace structs.      : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true                                                                : || [O.6] PROMISE   ||
// ||   : Sentinel reader trace and common disk helper imported cleanly; yielding to Block 3 suite anchor.              : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Suite Identity Anchor                                       || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Sentinels Reader Unit Suite Identity Anchor                                            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Suite Anchor Cogs | Z=0 NAVIGATION MAP ]------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Suite Identity Anchor (`UNIT_SENT_READER_ID`)                                                | || [B.0] COG_1     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Suite Identity Anchor | Z=0 COGS ]------------------------------------------------------------+ || [B.1] Z=0 BOX   ||
const UNIT_SENT_READER_ID: &str = "omnicode.track0.tests.unit.bedrock.sentinels.reader";                             // | || [B.1] SUITE_ID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps test module identity separate from Block 4 live disk parse assertions.           : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations in Block 3; isolates disk tests inside Block 4.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=1|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Self-Audit, Width Pins & 5 Reader Tests                                           || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] 4-Section Reader Suite                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Proves TOML and 143-col .tablet sentinel files agree 1:1 and catch tampered columns cleanly.      | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks TABLET_VAULT_COLS == 143; Validation tests dual trace, Wall/Pillar & line errs. | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=comment trim | Throw=Wall/Pillar/Field | Tripwire=self_audit/width (+1/0/-1/NULL T4)        | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=1|self_audit=true|unit_tests=5|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Option A Width Pin | Z=0 PINS ]-----------------------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TABLET_VAULT_COLS == 143);                                                                     // | || [A.1] PIN_V143  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Unit Sentinels Reader Self-Audit Probe | Z=0 AUDIT ]---------------------------------------------------+ || [A.2] Z=0 BOX   ||
fn unit_sent_reader_self_audit() -> Result<(), &'static str> {                                                       // | || [A.2] FN_SA     ||
    if UNIT_SENT_READER_ID.is_empty()                                                                                // | || [A.2] SA_CHK1   ||
        || SENTINEL_READER_MODULE_ID != "omnicode.track0.bedrock.sentinels.reader"                                   // | || [A.2] SA_CHK2   ||
    { return Err("sentinel reader unit ID drifted"); }                                                               // | || [A.2] SA_ERR    ||
    sentinel_reader_self_audit()                                                                                     // | || [A.2] SA_CALL   ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Reader Tests & Epilogue Verification | Z=0 SUITE ]----------------------------+ || [A.3] Z=0 BOX   ||
// Section 1: Always Pass (Disk Dual Parse Parity & Header Provenance)                                               // | || [A.3] SEC1      ||
#[test]                                                                                                              // | || [A.3] T1_ATT    ||
fn test_unit_sent_reader_sec1_always_pass_local_toml_and_tablet() {                                                  // | || [A.3] T1_FN     ||
    let toml_bytes = common::track0_file(SENT_TOML_REL);                                                             // | || [A.3] T1_TM     ||
    let tab_bytes = common::track0_file(SENT_TAB_REL);                                                               // | || [A.3] T1_TB     ||
    let (t_toml, tr_toml) = parse_sentinels_toml_with_trace(&toml_bytes).unwrap();                                   // | || [A.3] T1_PTM    ||
    let (t_tab, tr_tab) = parse_sentinels_tablet_with_trace(&tab_bytes).unwrap();                                    // | || [A.3] T1_PTB    ||
    assert_eq!(t_toml, t_tab);                                                                                       // | || [A.3] T1_A1     ||
    assert_eq!((tr_toml.format, tr_tab.format), (SourceFormat::Toml, SourceFormat::Tablet));                         // | || [A.3] T1_A2     ||
    assert!(tr_toml.header_origin.line_start > 0 && tr_tab.header_origin.line_start > 0);                            // | || [A.3] T1_A3     ||
}                                                                                                                    // | || [A.3] T1_END    ||
// Section 2: Never Fail (W^X Shebang, Wall/Pillar Fracture, Hex Parity & Line Attribution)                          // | || [A.3] SEC2      ||
#[test]                                                                                                              // | || [A.3] T2_ATT    ||
fn test_unit_sent_reader_sec2_never_fail_trap_mutations() {                                                          // | || [A.3] T2_FN     ||
    let tab_bytes = common::track0_file(SENT_TAB_REL);                                                               // | || [A.3] T2_TB     ||
    let mut shebang = b"#!/bin/sh\n".to_vec();                                                                       // | || [A.3] T2_WX     ||
    shebang.extend_from_slice(&tab_bytes);                                                                           // | || [A.3] T2_WXP    ||
    let e_wx = parse_sentinels_tablet(&shebang).unwrap_err();                                                        // | || [A.3] T2_WXE    ||
    assert_eq!(e_wx, ScanError::ExecutableViolation(1));                                                             // | || [A.3] T2_A1     ||
    assert_eq!(e_wx.trap_sentinel(), SentinelCode::Halt as u8);                                                      // | || [A.3] T2_A2     ||
    let mut short = tab_bytes.clone();                                                                               // | || [A.3] T2_SH     ||
    short.remove(45);                                                                                                // | || [A.3] T2_RM     ||
    assert_eq!(parse_sentinels_tablet(&short), Err(ScanError::WallFracture(1)));                                     // | || [A.3] T2_A3     ||
    let tab_txt = core::str::from_utf8(&tab_bytes).unwrap();                                                         // | || [A.3] T2_TXT    ||
    let bad_pil = tab_txt.replacen("|| [Z:+1] METADATA ||", "|X [Z:+1] METADATA ||", 1);                             // | || [A.3] T2_PIL    ||
    assert_eq!(parse_sentinels_tablet(bad_pil.as_bytes()), Err(ScanError::PillarFracture(2)));                       // | || [A.3] T2_A4     ||
    let toml_txt = String::from_utf8(common::track0_file(SENT_TOML_REL)).unwrap();                                   // | || [A.3] T2_TM     ||
    let bad_hex = toml_txt.replacen("byte_hex = \"0xF8\"", "byte_hex = \"0xFF\"", 1);                                // | || [A.3] T2_HEX    ||
    let e_hex = parse_sentinels_toml(bad_hex.as_bytes()).unwrap_err();                                               // | || [A.3] T2_HXE    ||
    assert_eq!(e_hex, ScanError::ParityMismatch);                                                                    // | || [A.3] T2_A5     ||
    assert_eq!(e_hex.trap_sentinel(), SentinelCode::TrapParityCrc as u8);                                            // | || [A.3] T2_A6     ||
    let inc_toml = b"[tryte5]\n[[sentinels]]\nbyte_dec = 243\n";                                                     // | || [A.3] T2_INC    ||
    assert_eq!(parse_sentinels_toml(inc_toml), Err(ScanError::InvalidField(2)));                                     // | || [A.3] T2_A7     ||
}                                                                                                                    // | || [A.3] T2_END    ||
// Section 3: Invariants (Option A 143-Col Lines & Exact 13-Slot Line Provenance)                                    // | || [A.3] SEC3      ||
#[test]                                                                                                              // | || [A.3] T3_ATT    ||
fn test_unit_sent_reader_sec3_invariants_exact_entry_origins() {                                                     // | || [A.3] T3_FN     ||
    let toml_bytes = common::track0_file(SENT_TOML_REL);                                                             // | || [A.3] T3_TM     ||
    let tab_bytes = common::track0_file(SENT_TAB_REL);                                                               // | || [A.3] T3_TB     ||
    let (_, tr_toml) = parse_sentinels_toml_with_trace(&toml_bytes).unwrap();                                        // | || [A.3] T3_PTM    ||
    let (_, tr_tab) = parse_sentinels_tablet_with_trace(&tab_bytes).unwrap();                                        // | || [A.3] T3_PTB    ||
    let toml_lines: Vec<&str> = core::str::from_utf8(&toml_bytes).unwrap().lines().collect();                        // | || [A.3] T3_TML    ||
    let tab_lines: Vec<&str> = core::str::from_utf8(&tab_bytes).unwrap().lines().collect();                          // | || [A.3] T3_TBL    ||
    assert!(tab_lines.iter().filter(|l| !l.is_empty()).all(|l| l.len() == TABLET_VAULT_COLS));                       // | || [A.3] T3_143    ||
    assert_eq!(tr_tab.entry_origins[0].zone, SourceZone::TabletInnerAndGutter);                                      // | || [A.3] T3_A1     ||
    assert_eq!((tr_tab.entry_origins[0].block, tr_tab.entry_origins[0].room_major), (3, 3));                         // | || [A.3] T3_A2     ||
    assert_eq!((tr_tab.entry_origins[0].room_minor, tr_tab.entry_origins[12].room_minor), (1, 4));                   // | || [A.3] T3_A3     ||
    assert_eq!(tr_toml.entry_origins[0].zone, SourceZone::TomlSection);                                              // | || [A.3] T3_A4     ||
    for i in 1..SENT_READER_UNIT_SLOTS {                                                                             // | || [A.3] T3_LP     ||
        assert!(tr_tab.entry_origins[i].line_start > tr_tab.entry_origins[i - 1].line_start);                        // | || [A.3] T3_A5     ||
        assert!(tr_toml.entry_origins[i].line_start > tr_toml.entry_origins[i - 1].line_start);                      // | || [A.3] T3_A6     ||
    }                                                                                                                // | || [A.3] T3_LPE    ||
    assert!(tab_lines[(tr_tab.entry_origins[0].line_start - 1) as usize].contains("HALT"));                          // | || [A.3] T3_A7     ||
    let null_line = tab_lines[(tr_tab.entry_origins[12].line_start - 1) as usize];                                   // | || [A.3] T3_NLN    ||
    assert!(null_line.contains("TRIT_NULL_SENTINEL"));                                                               // | || [A.3] T3_A8     ||
    let null_toml = &tr_toml.entry_origins[12];                                                                      // | || [A.3] T3_NL     ||
    let first_toml = toml_lines[(tr_toml.entry_origins[0].line_start - 1) as usize];                                 // | || [A.3] T3_FTM    ||
    assert_eq!(trim_ascii(strip_toml_comment(first_toml)), "[[sentinels]]");                                         // | || [A.3] T3_A9     ||
    let ns = (null_toml.line_start - 1) as usize;                                                                    // | || [A.3] T3_NS     ||
    let ne = (null_toml.line_end - 1) as usize;                                                                      // | || [A.3] T3_NE     ||
    let null_span = toml_lines[ns..=ne].join("\n");                                                                  // | || [A.3] T3_SPN    ||
    assert!(null_span.contains("symbol = \"TRIT_NULL_SENTINEL\""));                                                  // | || [A.3] T3_A10    ||
}                                                                                                                    // | || [A.3] T3_END    ||
// Section 4: Emergence (Self-Audit & Epilogue Flag Readiness)                                                       // | || [A.3] SEC4      ||
#[test]                                                                                                              // | || [A.3] T4_ATT    ||
fn test_unit_sent_reader_sec4_emergence_readiness() {                                                                // | || [A.3] T4_FN     ||
    assert!(unit_sent_reader_self_audit().is_ok());                                                                  // | || [A.3] T4_A1     ||
    assert!(is_sentinel_reader_ready());                                                                             // | || [A.3] T4_A2     ||
    assert_eq!(sentinel_reader_status(), "READY");                                                                   // | || [A.3] T4_A3     ||
    assert!(is_unit_sent_reader_ready());                                                                            // | || [A.3] T4_A4     ||
    assert_eq!(unit_sent_reader_status(), "READY");                                                                  // | || [A.3] T4_A5     ||
    assert_eq!(UNIT_SENT_READER_MODULE_ID, "omnicode.track0.tests.unit.bedrock.sentinels.reader");                   // | || [A.3] T4_A6     ||
}                                                                                                                    // | || [A.3] T4_END    ||
#[test]                                                                                                              // | || [A.3] TEP_ATT   ||
fn test_unit_sent_reader_epilogue_flag() {                                                                           // | || [A.3] TEP_FN1   ||
    assert!(is_sentinel_reader_ready() && is_unit_sent_reader_ready());                                              // | || [A.3] TEP_FN2   ||
}                                                                                                                    // | || [A.3] TEP_FNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Sentinel Reader Unit Readiness Probe, 4 T4 Positions & Proverbs 2:8 Seal                   || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms isolated sentinels reader tests proved 143-col geometry and line spans cleanly.          | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_unit_sent_reader_ready(), unit_sent_reader_status(), UNIT_SENT_READER_MODULE_ID & T4.   | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 1 static pin, self_audit, and 5 reader unit tests in Block 4.              | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
fn is_unit_sent_reader_ready() -> bool { unit_sent_reader_self_audit().is_ok() }                                     // | || [C.1] FN_RDY    ||
fn unit_sent_reader_status() -> &'static str {                                                                       // | || [C.1] FN_STS1   ||
    if is_unit_sent_reader_ready() { "READY" } else { "UNAVAILABLE" }                                                // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 1 static pin + 5 tests green; Option A 143-col rows, faults, and 13 origins verified.            | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Sentinel reader bench ready at equilibrium waiting on Tier-3 integrated sentinels pipeline.      | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Wall fracture, pillar shift, hex mismatch, or InvalidField(ln) rejected cleanly in Section 2.    | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Option A width pin (143 cols) or self-audit failure locks isolated sentinel reader suite.        | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Sentinels Reader Unit Suite Identity Seal | Z=0 SEAL ]---------------------------------------+ || [C.3] Z=0 BOX   ||
pub const UNIT_SENT_READER_MODULE_ID: &str = "omnicode.track0.tests.unit.bedrock.sentinels.reader";                  // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Proverbs 2:8) | Z=-1 SANCTUARY ]--------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | GUARD THE PATHS OF JUSTICE ] -------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Numbers 14:9 (open:WEB) [C16.229[++000]]                                                 : || [Z:-1] 3RD KEY  ||
// ||   :   "Only don't rebel against Yahweh, neither fear the people of the land; for they are bread for us: their     : || [Z:-1] VERSE    ||
// ||   :    defense is removed from over them, and Yahweh is with us: don't fear them."                                : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
