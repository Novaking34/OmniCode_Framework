// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Tier-3 Integrated Suite: Bedrock + .omni/.tape + FaithNet Seam )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          tests/integrated/bedrock.rs
// @id            omnicode.track0.tests.integrated.bedrock
// @layer         Track 0 Layer 5 - Tier 3 Cross-Module & FaithNet Integration
// @archetype     verification | integrated_domain_suite
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Bedrock Integrated Pipeline
// @role          Verify Bedrock + Paired .omni/.tape + FaithNet 0xFF Parity
// @maturity      Leg 0 Pass 1 4-Section Ontological Test Module
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) cross-module and cross-repo invariant checks
// @seams         in: data/abi/* + bedrock/tablet_reader.{omni,tape} + FaithNet
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 4-Section Micro Protocol.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Verifies end-to-end Bedrock pipelines spanning `scan`, `sentinels`,
//   `registers`, paired `bedrock/tablet_reader.{omni,tape}`, and live sibling
//   repository `FaithNet/engine/trit.go` (`TritNullSentinel byte = 0xFF`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks the whole Bedrock neighborhood together: data sheets, Rust readers,
//   `.omni`/`.tape` machine specs, and FaithNet's radio sentinel agreement.
//
//   ### For Systems Programmers & Crate Architects:
//   Places the cross-repo FaithNet parity contract cleanly in Tier 3 so `unit/`
//   remains completely standalone while integration guards external seams.
// =============================================================================

//! Tier-3 integrated pipeline tests for Track 0 `bedrock` seams.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Common Harness & Bedrock Cross-Module Imports )
// =============================================================================

use std::fs;

use crate::common;
use omnicode_track0::registers::reader::{parse_registers_tablet, parse_registers_toml};
use omnicode_track0::sentinels::SentinelCode;
use omnicode_track0::sentinels::reader::{parse_sentinels_tablet, parse_sentinels_toml};
use omnicode_track0::{RegBank, RegisterTable, SentinelTable, bedrock_self_audit};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Suite Anchor )
// =============================================================================

const INT_BEDROCK_ID: &str = "omnicode.track0.tests.integrated.bedrock";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Self-Audit & Four-Section Ontological Integration Tests )
// =============================================================================

fn int_bedrock_self_audit() -> Result<(), &'static str> {
    if INT_BEDROCK_ID.is_empty() {
        return Err("integrated bedrock ID empty");
    }
    bedrock_self_audit()
}

#[test]
fn test_int_bedrock_sec1_always_pass_full_dual_triangle_and_regbank() {
    let s_tab = parse_sentinels_tablet(&common::track0_file("data/abi/sentinels.tablet")).unwrap();
    let s_toml = parse_sentinels_toml(&common::track0_file("data/abi/sentinels.toml")).unwrap();
    assert_eq!(s_tab, s_toml);
    assert_eq!(s_tab, SentinelTable::canonical());

    let r_tab = parse_registers_tablet(&common::track0_file("data/abi/registers.tablet")).unwrap();
    let r_toml = parse_registers_toml(&common::track0_file("data/abi/registers.toml")).unwrap();
    assert_eq!(r_tab, r_toml);
    assert_eq!(r_tab, RegisterTable::canonical());

    let mut bank = RegBank::zeroed();
    for spec in r_tab.entries {
        bank.write(spec.index, 0xFACE_0000 + (spec.storage_offset_bytes.max(0) as u64))
            .unwrap();
    }
    assert_eq!(bank.read(0), Ok(0));
    assert_eq!(bank.read(1), Ok(0xFACE_0000));
}

#[test]
fn test_int_bedrock_sec2_never_fail_trap_escalation_pipeline() {
    let mut corrupted = b"#!/bin/sh\n".to_vec();
    corrupted.extend_from_slice(&common::track0_file("data/abi/registers.tablet"));
    let err = parse_registers_tablet(&corrupted).unwrap_err();
    assert_eq!(err.trap_sentinel(), SentinelCode::Halt as u8);
}

#[test]
fn test_int_bedrock_sec3_invariants_faithnet_trit_null_sentinel_parity() {
    let big_house = common::track0_root()
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf();
    let faithnet_trit = big_house.join("FaithNet/engine/trit.go");
    if faithnet_trit.is_file() {
        let text = fs::read_to_string(&faithnet_trit).expect("read trit.go");
        assert!(text.contains("TritNullSentinel byte = 0xFF"));
    }
    let s_table = SentinelTable::canonical();
    assert_eq!(s_table.entries[12].byte_dec, 0xFF);
    assert_eq!(s_table.entries[12].symbol.as_str(), "TRIT_NULL_SENTINEL");
}

#[test]
fn test_int_bedrock_sec4_emergence_omni_tape_pair_and_readiness() {
    let tape = common::track0_file("bedrock/tablet_reader.tape");
    let omni = common::track0_file("bedrock/tablet_reader.omni");
    common::verify_five_block_code_envelope(&tape, "bedrock/tablet_reader.tape");
    common::verify_five_block_code_envelope(&omni, "bedrock/tablet_reader.omni");

    let t_str = String::from_utf8(tape).unwrap();
    let o_str = String::from_utf8(omni).unwrap();
    assert!(t_str.contains("data/abi/sentinels.tablet"));
    assert!(o_str.contains("data/abi/registers.tablet"));
    assert!(t_str.contains("TRIT_NULL_SENTINEL"));
    assert!(o_str.contains("TRIT_NULL_SENTINEL"));

    assert!(int_bedrock_self_audit().is_ok());
    assert!(is_int_bedrock_ready());
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

fn is_int_bedrock_ready() -> bool {
    int_bedrock_self_audit().is_ok()
}
