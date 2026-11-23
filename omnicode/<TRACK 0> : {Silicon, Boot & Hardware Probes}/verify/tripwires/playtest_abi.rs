// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Live Playtest Witness: Readable ABI Tables, Provenance & Traps )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          verify/tripwires/playtest_abi.rs
// @id            omnicode.track0.verify.playtest_abi
// @layer         Track 0 Layer 4 - Live ABI & Provenance Playtest Witness
// @archetype     verification | interactive_playtest_witness
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Verification Floor
// @role          Render Observable Side-by-Side .tablet/.toml Provenance & Traps
// @maturity      Leg 0 Pass 1 Live Playtest Runner
// @chassis       zero-deps | Rust 2024 Edition (std hosted runner)
// @seams         in: omnicode_track0 bedrock, data/abi/* | out: stdout/ExitCode
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external crates (`std` only); zero temp writes to disk.
//                3. Reports exact file/block/room/line provenance per ABI slot.
//                4. Emits fixed 60-col inner-width telemetry card at exit.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Turns silent pass/fail assertions into a transparent human-readable
//   playtest bench -- showing what `bedrock/` parsed from `.tablet` and `.toml`,
//   exactly where in each file every item lived, and how live fault traps fire.
//
//   ### For Everyday Builders & Non-Programmers:
//   Lets you watch the computer read `sentinels` and `registers` from both
//   formats side by side, printing the exact room and line number where it
//   found each piece and testing four deliberate broken files live.
//
//   ### For Systems Programmers & Engine Architects:
//   Hosted `std` verifier calling `no_std` [`omnicode_track0`] `*_with_trace`
//   parsers over live repository inputs and formatting exact `SourceOrigin` spans.
// =============================================================================

//! Track 0 Layer 4 live playtest witness displaying decoded ABI tables and
//! exact `.tablet`/`.toml` read provenance.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Imports, Identity Constants & Formatting Helpers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Track 0 Library Imports
// -----------------------------------------------------------------------------

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use omnicode_track0::registers::reader::{
    parse_registers_tablet_with_trace, parse_registers_toml_with_trace,
};
use omnicode_track0::registers::{RegBank, RegisterTable, negate_tribble};
use omnicode_track0::scan::SourceOrigin;
use omnicode_track0::sentinels::reader::{
    parse_sentinels_tablet_with_trace, parse_sentinels_toml_with_trace,
};
use omnicode_track0::sentinels::SentinelTable;

/// Canonical module identifier for this Track 0 playtest witness binary.
pub const PLAYTEST_MODULE_ID: &str = "omnicode.track0.verify.playtest_abi";

fn fmt_origin(orig: &SourceOrigin) -> String {
    if orig.block > 0 {
        format!(
            "B{}/R{}.{}:L{} [{}]",
            orig.block,
            orig.room_major,
            orig.room_minor,
            orig.line_start,
            orig.zone.as_tag()
        )
    } else {
        format!("L{}..L{} [{}]", orig.line_start, orig.line_end, orig.zone.as_tag())
    }
}

fn check_five_block_envelope(raw: &[u8]) -> Result<(usize, bool, bool), &'static str> {
    let text = std::str::from_utf8(raw).map_err(|_| "non-utf8 input")?;
    let mut lines = 0usize;
    let mut next_block = 1u8;
    for raw_line in text.lines() {
        lines += 1;
        let line = raw_line.trim_end_matches('\r');
        if !line.is_ascii() || line.len() > 100 {
            return Err("ascii or >100 col violation");
        }
        if let Some(rest) = line.strip_prefix("# BLOCK ")
            && let Some(b) = rest.as_bytes().first().copied()
            && b.is_ascii_digit()
            && (b - b'0') == next_block
        {
            next_block += 1;
        }
    }
    if next_block != 6 {
        return Err("missing BLOCK 1..5");
    }
    Ok((
        lines,
        text.contains("data/abi/sentinels.tablet"),
        text.contains("data/abi/registers.tablet"),
    ))
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Live Disk Playtest Report Renderer & Fault-Inversion Probes )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Uniform 60-Col Card & Complete Playtest Execution
// -----------------------------------------------------------------------------

/// Renders the fixed 60-col inner-width (`62` chars/line) Track 0 status card.
pub fn format_playtest_card(
    sents_ok: bool,
    regs_ok: bool,
    faults_caught: usize,
    omni_ok: bool,
) -> String {
    let verdict = if sents_ok && regs_ok && faults_caught == 4 && omni_ok {
        "READY (+1:PROCEED)"
    } else {
        "FAULT (-1:ROLLBACK)"
    };
    let summary = format!(
        "13 sent | 27 reg | {faults_caught}/4 traps | .omni/.tape"
    );
    let formats = "TOML <-> .tablet <-> Compiled <-> .omni/.tape";
    format!(
        "+------------------------------------------------------------+\n\
         | {:<58} |\n\
         +------------------------------------------------------------+\n\
         | Module:   {:<48} |\n\
         | Bridges:  {:<48} |\n\
         | Verified: {:<48} |\n\
         | Verdict:  {:<48} |\n\
         +------------------------------------------------------------+",
        "OMNICODE TRACK 0 PLAYTEST PROVENANCE WITNESS",
        "omnicode.track0.verify.playtest_abi",
        formats,
        summary,
        verdict,
    )
}

fn read_rel(base: &Path, rel: &str) -> Result<Vec<u8>, String> {
    let p = base.join(rel);
    fs::read(&p).map_err(|e| format!("failed to read {}: {e}", p.display()))
}

fn run_live_playtest(base: &Path) -> Result<(), String> {
    let s_tab_raw = read_rel(base, "data/abi/sentinels.tablet")?;
    let s_toml_raw = read_rel(base, "data/abi/sentinels.toml")?;
    let r_tab_raw = read_rel(base, "data/abi/registers.tablet")?;
    let r_toml_raw = read_rel(base, "data/abi/registers.toml")?;
    let tape_raw = read_rel(base, "bedrock/tablet_reader.tape")?;
    let omni_raw = read_rel(base, "bedrock/tablet_reader.omni")?;

    let (s_tab, s_tab_tr) =
        parse_sentinels_tablet_with_trace(&s_tab_raw).map_err(|e| format!("{e:?}"))?;
    let (s_toml, s_toml_tr) =
        parse_sentinels_toml_with_trace(&s_toml_raw).map_err(|e| format!("{e:?}"))?;
    let s_compiled = SentinelTable::canonical();

    let (r_tab, r_tab_tr) =
        parse_registers_tablet_with_trace(&r_tab_raw).map_err(|e| format!("{e:?}"))?;
    let (r_toml, r_toml_tr) =
        parse_registers_toml_with_trace(&r_toml_raw).map_err(|e| format!("{e:?}"))?;
    let r_compiled = RegisterTable::canonical();

    let sents_ok = s_tab == s_compiled && s_toml == s_compiled && s_tab == s_toml;
    let regs_ok = r_tab == r_compiled && r_toml == r_compiled && r_tab == r_toml;

    println!("=== TRACK 0 LIVE PLAYTEST & PROVENANCE WITNESS ===");
    println!("Root: {}", base.display());
    println!(
        "  sentinels.tablet : {} B ({} lines) | R2.2 @ {}",
        s_tab_raw.len(),
        s_tab_tr.lines_scanned,
        fmt_origin(&s_tab_tr.header_origin)
    );
    println!(
        "  sentinels.toml   : {} B ({} lines) | [tryte5] @ {}",
        s_toml_raw.len(),
        s_toml_tr.lines_scanned,
        fmt_origin(&s_toml_tr.header_origin)
    );
    println!(
        "  registers.tablet : {} B ({} lines) | R2.2 @ {}",
        r_tab_raw.len(),
        r_tab_tr.lines_scanned,
        fmt_origin(&r_tab_tr.header_origin)
    );
    println!(
        "  registers.toml   : {} B ({} lines) | [layout] @ {}",
        r_toml_raw.len(),
        r_toml_tr.lines_scanned,
        fmt_origin(&r_toml_tr.header_origin)
    );

    println!("\n[1] SENTINELS TRIANGLE (243..255 | 13 SLOTS):");
    println!(
        "  DEC | HEX  | SYMBOL             | T4          | TABLET               | TOML"
    );
    for i in 0..s_tab.entries.len() {
        let e = &s_tab.entries[i];
        let eq = s_tab.entries[i] == s_toml.entries[i] && s_tab.entries[i] == s_compiled.entries[i];
        println!(
            "  {:>3} | 0x{:02X} | {:<18} | {:<11} | {:<20} | {} [{}]",
            e.byte_dec,
            e.byte_dec,
            e.symbol.as_str(),
            e.t4_state.as_token(),
            fmt_origin(&s_tab_tr.entry_origins[i]),
            fmt_origin(&s_toml_tr.entry_origins[i]),
            if eq { "OK" } else { "DIFF" }
        );
    }

    println!("\n[2] REGISTERS TRIANGLE (-13..0..+13 | 27 SLOTS | 208B RegBank):");
    println!(
        "  IDX | TRI | NAME     | OFF | X86_64     | TABLET               | TOML"
    );
    for i in 0..r_tab.entries.len() {
        let e = &r_tab.entries[i];
        let tri = std::str::from_utf8(&e.tribble).unwrap_or("???");
        let eq = r_tab.entries[i] == r_toml.entries[i] && r_tab.entries[i] == r_compiled.entries[i];
        println!(
            "  {:>+3} | {} | {:<8} | {:>3} | {:<10} | {:<20} | {} [{}]",
            e.index,
            tri,
            e.name.as_str(),
            e.storage_offset_bytes,
            e.x86_64.as_str(),
            fmt_origin(&r_tab_tr.entry_origins[i]),
            fmt_origin(&r_toml_tr.entry_origins[i]),
            if eq { "OK" } else { "DIFF" }
        );
    }

    println!("\n[3] LIVE REGBANK (208B) & FAULT-INVERSION PROBES:");
    let mut bank = RegBank::zeroed();
    bank.write(0, 0xBAD0_0000).map_err(|e| format!("{e:?}"))?;
    let z0 = bank.read(0).map_err(|e| format!("{e:?}"))?;
    bank.write(4, 0xCAFE_BABE).map_err(|e| format!("{e:?}"))?;
    let it_val = bank.read(4).map_err(|e| format!("{e:?}"))?;
    let oob = bank.read(-14);
    println!(
        "  RegBank size={} B | Z0 after write={z0} | it(@+4)=0x{it_val:X} | @-14={oob:?}",
        core::mem::size_of::<RegBank>()
    );
    let sym_pairs = (1i8..=13)
        .filter(|&k| {
            negate_tribble(r_tab.entries[k as usize].tribble)
                == r_tab.entries[(13 + k) as usize].tribble
        })
        .count();
    println!("  Tribble negation symmetry pairs verified: {sym_pairs}/13");

    let mut faults_caught = 0usize;
    let mut shebang = b"#!/bin/sh\n".to_vec();
    shebang.extend_from_slice(&s_tab_raw);
    if let Err(err) = parse_sentinels_tablet_with_trace(&shebang) {
        faults_caught += 1;
        println!("  Trap 1 (shebang W^X)   : {err:?} -> 0x{:02X}", err.trap_sentinel());
    }
    let mut short_wall = s_tab_raw.clone();
    short_wall.remove(40);
    if let Err(err) = parse_sentinels_tablet_with_trace(&short_wall) {
        faults_caught += 1;
        println!("  Trap 2 (99-col wall)   : {err:?} -> 0x{:02X}", err.trap_sentinel());
    }
    let s_tab_text = String::from_utf8(s_tab_raw.clone()).map_err(|e| e.to_string())?;
    let bad_pillar = s_tab_text.replacen(
        "|| [Z:+1] METADATA ||",
        "|X [Z:+1] METADATA ||",
        1,
    );
    if let Err(err) = parse_sentinels_tablet_with_trace(bad_pillar.as_bytes()) {
        faults_caught += 1;
        println!("  Trap 3 (pillar shift)  : {err:?} -> 0x{:02X}", err.trap_sentinel());
    }
    let s_toml_text = String::from_utf8(s_toml_raw).map_err(|e| e.to_string())?;
    let bad_hex = s_toml_text.replacen("byte_hex = \"0xF8\"", "byte_hex = \"0xFF\"", 1);
    if let Err(err) = parse_sentinels_toml_with_trace(bad_hex.as_bytes()) {
        faults_caught += 1;
        println!("  Trap 4 (hex mismatch)  : {err:?} -> 0x{:02X}", err.trap_sentinel());
    }

    println!("\n[4] PAIRED .TAPE / .OMNI OBJECT ENVELOPE:");
    let (tape_lines, tape_has_s, tape_has_r) =
        check_five_block_envelope(&tape_raw).map_err(str::to_string)?;
    let (omni_lines, omni_has_s, omni_has_r) =
        check_five_block_envelope(&omni_raw).map_err(str::to_string)?;
    let omni_ok = tape_has_s && tape_has_r && omni_has_s && omni_has_r;
    println!(
        "  tablet_reader.tape : {tape_lines} lines | BLOCK 1..5 OK | refs sentinels+registers={}",
        tape_has_s && tape_has_r
    );
    println!(
        "  tablet_reader.omni : {omni_lines} lines | BLOCK 1..5 OK | refs sentinels+registers={}",
        omni_has_s && omni_has_r
    );

    println!("\n{}", format_playtest_card(sents_ok, regs_ok, faults_caught, omni_ok));
    if sents_ok && regs_ok && faults_caught == 4 && omni_ok {
        println!("TRACK0_PLAYTEST checked=6 parity=exact VERDICT: +1:PROCEED");
        Ok(())
    } else {
        Err("playtest invariant failure".to_string())
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Playtest Formatting Self-Audit & Four-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies status card geometry (`62` chars per line) and origin formatters.
///
/// # Errors
/// Returns a static diagnostic string if status card width drifts.
pub fn playtest_self_audit() -> Result<(), &'static str> {
    let card = format_playtest_card(true, true, 4, true);
    if !card.lines().all(|l| l.len() == 62) {
        return Err("playtest self-audit failed: card width != 62 cols");
    }
    let orig = SourceOrigin::tablet_row(
        omnicode_track0::scan::SourceZone::TabletInnerAndGutter,
        3,
        3,
        1,
        69,
    );
    if fmt_origin(&orig) != "B3/R3.1:L69 [inner+gutter]" {
        return Err("playtest self-audit failed: origin format drifted");
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use omnicode_track0::registers::RegError;
    use omnicode_track0::scan::ScanError;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Path Formatting)
    // -------------------------------------------------------------------------

    #[test]
    fn test_playtest_sec1_always_pass_formatters() {
        let toml_orig = SourceOrigin::toml_span(120, 129);
        assert_eq!(fmt_origin(&toml_orig), "L120..L129 [section]");
        assert_eq!(RegError::OutOfBounds(-14), RegError::OutOfBounds(-14));
        assert_eq!(ScanError::ParityMismatch.trap_sentinel(), 0xFB);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion on Bad Cards & Envelopes)
    // -------------------------------------------------------------------------

    #[test]
    fn test_playtest_sec2_never_fail_card_fault_and_bad_envelope() {
        let bad_card = format_playtest_card(false, true, 2, false);
        assert!(bad_card.contains("FAULT (-1:ROLLBACK)"));
        assert!(bad_card.lines().all(|l| l.len() == 62));
        assert!(check_five_block_envelope(b"incomplete").is_err());
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Uniform 60-Col Card Geometry)
    // -------------------------------------------------------------------------

    #[test]
    fn test_playtest_sec3_invariants_card_width_62() {
        let card = format_playtest_card(true, true, 4, true);
        assert!(card.is_ascii());
        assert!(card.contains("READY (+1:PROCEED)"));
        assert!(card.lines().all(|l| l.len() == 62));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_playtest_sec4_emergence_self_audit_and_readiness() {
        assert!(playtest_self_audit().is_ok());
        assert!(is_playtest_ready());
        assert_eq!(playtest_status(), "READY");
        assert_eq!(PLAYTEST_MODULE_ID, "omnicode.track0.verify.playtest_abi");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, CLI Dispatch & Exit Code Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the playtest binary passes [`playtest_self_audit`].
pub fn is_playtest_ready() -> bool {
    playtest_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 playtest status checks.
pub fn playtest_status() -> &'static str {
    if is_playtest_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Live Playtest Entrypoint
// -----------------------------------------------------------------------------

fn main() -> ExitCode {
    if !is_playtest_ready() {
        eprintln!("[ERR ] playtest preflight failed");
        return ExitCode::from(1);
    }
    let root = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    match run_live_playtest(&root) {
        Ok(()) => ExitCode::from(0),
        Err(msg) => {
            eprintln!("[ERR ] {msg}");
            ExitCode::from(1)
        }
    }
}
