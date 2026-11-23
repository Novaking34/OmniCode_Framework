// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Dual-Format Zero-Heap Sentinels Reader: .toml & .tablet Vault Parser )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/sentinels/reader.rs
// @id            omnicode.track0.bedrock.sentinels.reader
// @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Dual Reader)
// @archetype     bedrock | zero_heap_dual_reader
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Tryte5 Sentinel Control Plane
// @role          Parse Both sentinels.toml & sentinels.tablet Into SentinelTable
// @maturity      Leg 0 Pass 1 Dual Reader (no_std + ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 no_std pure core
// @scale         O(N) single-pass byte scan with zero dynamic allocations
// @seams         in: data/abi/sentinels.{toml,tablet} | out: SentinelTable
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 100-col vault walls, col-77 pillar, and W^X passivity.
//                3. Verifies exact field agreement (byte_dec == byte_hex, bands).
//                4. Zero heap allocations; identical output to compiled ABI.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the dual-format zero-heap parsers proving both traditional
//   `sentinels.toml` and geometric `sentinels.tablet` decode byte-for-byte into
//   the same [`SentinelTable`] as [`SentinelTable::canonical`].
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads either the plain key-value list (`.toml`) or the walled blueprint
//   sheet (`.tablet`) line by line without dynamic memory, proving neither
//   version drifted out of sync with what the OS compiles into silicon.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure `core` finite-state parsers returning [`ScanError`] mapped to Track 0
//   trap sentinels (`0xF3` W^X/Block fault, `0xF9` collider bounds, `0xFB` parity).
// =============================================================================

//! Dual-format `.toml` and `.tablet` zero-heap parsers for [`SentinelTable`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports, TOML Section State & Tablet Extraction Helpers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Core-Only Imports & Internal TOML State Enums
// -----------------------------------------------------------------------------

use crate::scan::{
    FixedStr, ScanError, SourceFormat, SourceOrigin, SourceZone, clamp_u16, extract_gutter_bracket,
    parse_block_marker, parse_bool_ascii, parse_room_marker, parse_toml_kv, parse_u16_dec,
    parse_u8_dec, parse_u8_hex, parse_u8_range, split_pipes, strip_cr, strip_toml_comment,
    trim_ascii, unquote_toml_str, validate_ascii, validate_tablet_line,
};
use crate::sentinels::{
    BAND_COUNT, BandSpec, SENTINEL_BYTE_MIN, SENTINEL_COUNT, SentinelBand, SentinelSpec,
    SentinelTable, SentinelTrace, T4State,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TomlSection {
    Other,
    Tryte5,
    Bands,
    Sentinels,
}

#[derive(Clone, Copy)]
struct PendingBand {
    band: Option<SentinelBand>,
    byte_min: Option<u8>,
    byte_max: Option<u8>,
    slot_count: Option<u8>,
    origin: SourceOrigin,
}

impl PendingBand {
    const fn empty() -> Self {
        Self {
            band: None,
            byte_min: None,
            byte_max: None,
            slot_count: None,
            origin: SourceOrigin::empty(SourceFormat::Toml),
        }
    }

    fn flush_into(
        &mut self,
        table: &mut SentinelTable,
        trace: &mut SentinelTrace,
        seen: &mut [bool; BAND_COUNT],
    ) -> Result<(), ScanError> {
        let band = self.band.ok_or(ScanError::InvalidField(0))?;
        let byte_min = self.byte_min.ok_or(ScanError::InvalidField(0))?;
        let byte_max = self.byte_max.ok_or(ScanError::InvalidField(0))?;
        let slot_count = self.slot_count.ok_or(ScanError::InvalidField(0))?;
        let idx = band as usize;
        if seen[idx] {
            return Err(ScanError::ParityMismatch);
        }
        seen[idx] = true;
        table.bands[idx] = BandSpec {
            band,
            byte_min,
            byte_max,
            slot_count,
        };
        trace.band_origins[idx] = self.origin;
        *self = Self::empty();
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct PendingSentinel {
    byte_dec: Option<u8>,
    byte_hex: Option<u8>,
    band: Option<SentinelBand>,
    symbol: Option<FixedStr<24>>,
    c_macro: Option<FixedStr<32>>,
    t4_state: Option<T4State>,
    recoverable: Option<bool>,
    origin: SourceOrigin,
}

impl PendingSentinel {
    const fn empty() -> Self {
        Self {
            byte_dec: None,
            byte_hex: None,
            band: None,
            symbol: None,
            c_macro: None,
            t4_state: None,
            recoverable: None,
            origin: SourceOrigin::empty(SourceFormat::Toml),
        }
    }

    fn flush_into(
        &mut self,
        table: &mut SentinelTable,
        trace: &mut SentinelTrace,
        seen: &mut [bool; SENTINEL_COUNT],
    ) -> Result<(), ScanError> {
        let dec = self.byte_dec.ok_or(ScanError::InvalidField(0))?;
        let hex = self.byte_hex.ok_or(ScanError::InvalidField(0))?;
        if dec != hex || dec < SENTINEL_BYTE_MIN {
            return Err(ScanError::ParityMismatch);
        }
        let slot = usize::from(dec - SENTINEL_BYTE_MIN);
        if seen[slot] {
            return Err(ScanError::ParityMismatch);
        }
        seen[slot] = true;
        table.entries[slot] = SentinelSpec {
            byte_dec: dec,
            band: self.band.ok_or(ScanError::InvalidField(0))?,
            symbol: self.symbol.ok_or(ScanError::InvalidField(0))?,
            c_macro: self.c_macro.ok_or(ScanError::InvalidField(0))?,
            t4_state: self.t4_state.ok_or(ScanError::InvalidField(0))?,
            recoverable: self.recoverable.ok_or(ScanError::InvalidField(0))?,
        };
        trace.entry_origins[slot] = self.origin;
        *self = Self::empty();
        Ok(())
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Dual-Format .toml and .tablet Vault Sentinel Readers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Traditional `.toml` Sentinels Reader
// -----------------------------------------------------------------------------

/// Parses `data/abi/sentinels.toml` into `(SentinelTable, SentinelTrace)` with
/// zero heap allocations, preserving exact 1-based line spans per record.
///
/// # Errors
/// Returns [`ScanError`] if ASCII, TOML key values, counts (`4` bands / `13`
/// sentinels), or `Tryte5` invariants fail.
pub fn parse_sentinels_toml_with_trace(
    raw: &[u8],
) -> Result<(SentinelTable, SentinelTrace), ScanError> {
    let text = validate_ascii(raw)?;
    let mut table = SentinelTable::empty_zeroed();
    let mut trace = SentinelTrace::empty(SourceFormat::Toml);
    trace.header_origin.zone = SourceZone::TomlSection;
    let mut section = TomlSection::Other;
    let mut cur_band = PendingBand::empty();
    let mut cur_sent = PendingSentinel::empty();
    let mut band_open = false;
    let mut sent_open = false;
    let mut bands_seen = [false; BAND_COUNT];
    let mut sents_seen = [false; SENTINEL_COUNT];

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        trace.lines_scanned = clamp_u16(line_no);
        let line = trim_ascii(strip_toml_comment(strip_cr(raw_line)));
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if band_open {
                cur_band.flush_into(&mut table, &mut trace, &mut bands_seen)?;
                band_open = false;
            }
            if sent_open {
                cur_sent.flush_into(&mut table, &mut trace, &mut sents_seen)?;
                sent_open = false;
            }
            section = match line {
                "[tryte5]" => {
                    trace.header_origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Tryte5
                }
                "[[bands]]" => {
                    band_open = true;
                    cur_band.origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Bands
                }
                "[[sentinels]]" => {
                    sent_open = true;
                    cur_sent.origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Sentinels
                }
                _ => TomlSection::Other,
            };
            continue;
        }
        let Some((k, v)) = parse_toml_kv(line) else {
            continue;
        };
        match section {
            TomlSection::Tryte5 => {
                trace.header_origin.record_line(line_no);
                match k {
                    "trits_per_tryte" => table.trits_per_tryte = parse_u8_dec(v, line_no)?,
                    "radix_states" => table.radix_states = parse_u16_dec(v, line_no)?,
                    "data_byte_min" => table.data_byte_min = parse_u8_dec(v, line_no)?,
                    "data_byte_max" => table.data_byte_max = parse_u8_dec(v, line_no)?,
                    "sentinel_byte_min" => table.sentinel_byte_min = parse_u8_dec(v, line_no)?,
                    "sentinel_byte_max" => table.sentinel_byte_max = parse_u8_dec(v, line_no)?,
                    "binary_bridge_trits_per_byte" => {
                        table.binary_bridge_trits = parse_u8_dec(v, line_no)?;
                    }
                    "binary_bridge_states" => {
                        table.binary_bridge_states = parse_u16_dec(v, line_no)?;
                    }
                    _ => {}
                }
            }
            TomlSection::Bands => {
                cur_band.origin.record_line(line_no);
                match k {
                    "id" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let band =
                            SentinelBand::from_id(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_band.band = Some(band);
                    }
                    "byte_min" => cur_band.byte_min = Some(parse_u8_dec(v, line_no)?),
                    "byte_max" => cur_band.byte_max = Some(parse_u8_dec(v, line_no)?),
                    "slot_count" => cur_band.slot_count = Some(parse_u8_dec(v, line_no)?),
                    _ => {}
                }
            }
            TomlSection::Sentinels => {
                cur_sent.origin.record_line(line_no);
                match k {
                    "byte_dec" => cur_sent.byte_dec = Some(parse_u8_dec(v, line_no)?),
                    "byte_hex" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidHex(line_no))?;
                        cur_sent.byte_hex = Some(parse_u8_hex(s, line_no)?);
                    }
                    "band" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let band =
                            SentinelBand::from_id(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_sent.band = Some(band);
                    }
                    "symbol" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_sent.symbol = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "c_macro" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_sent.c_macro = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "t4_state" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let state = T4State::from_token(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_sent.t4_state = Some(state);
                    }
                    "recoverable" => cur_sent.recoverable = Some(parse_bool_ascii(v, line_no)?),
                    _ => {}
                }
            }
            TomlSection::Other => {}
        }
    }

    if band_open {
        cur_band.flush_into(&mut table, &mut trace, &mut bands_seen)?;
    }
    if sent_open {
        cur_sent.flush_into(&mut table, &mut trace, &mut sents_seen)?;
    }

    let found_bands = bands_seen.iter().filter(|&&b| b).count();
    if found_bands != BAND_COUNT {
        return Err(ScanError::CountMismatch {
            expected: BAND_COUNT,
            found: found_bands,
        });
    }
    let found_sents = sents_seen.iter().filter(|&&s| s).count();
    if found_sents != SENTINEL_COUNT {
        return Err(ScanError::CountMismatch {
            expected: SENTINEL_COUNT,
            found: found_sents,
        });
    }
    table.validate_invariants()?;
    Ok((table, trace))
}

/// Parses `data/abi/sentinels.toml` into [`SentinelTable`] without allocating.
///
/// # Errors
/// Returns [`ScanError`] if ASCII, TOML key values, counts (`4` bands / `13`
/// sentinels), or `Tryte5` invariants fail.
pub fn parse_sentinels_toml(raw: &[u8]) -> Result<SentinelTable, ScanError> {
    parse_sentinels_toml_with_trace(raw).map(|(table, _)| table)
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Geometric `.tablet` Sentinels Vault Reader
// -----------------------------------------------------------------------------

fn parse_room22_pair(
    pair: &str,
    line_no: usize,
    table: &mut SentinelTable,
) -> Result<(), ScanError> {
    let Some((k, v)) = pair.split_once(':') else {
        return Ok(());
    };
    let key = trim_ascii(k);
    let val = trim_ascii(v);
    match key {
        "trits_per_tryte" => table.trits_per_tryte = parse_u8_dec(val, line_no)?,
        "radix_states" => table.radix_states = parse_u16_dec(val, line_no)?,
        "binary_bridge_trits" => table.binary_bridge_trits = parse_u8_dec(val, line_no)?,
        "binary_bridge_states" => table.binary_bridge_states = parse_u16_dec(val, line_no)?,
        "data_byte_range" => {
            let (lo, hi) = parse_u8_range(val, line_no)?;
            table.data_byte_min = lo;
            table.data_byte_max = hi;
        }
        "sentinel_byte_range" => {
            let (lo, hi) = parse_u8_range(val, line_no)?;
            table.sentinel_byte_min = lo;
            table.sentinel_byte_max = hi;
        }
        _ => {}
    }
    Ok(())
}

/// Parses geometric `data/abi/sentinels.tablet` into `(SentinelTable, SentinelTrace)`
/// while enforcing `100`-col vault walls, col-`77` pillar, W^X, and 5-Block order.
///
/// # Errors
/// Returns [`ScanError`] on collider fracture, W^X fault, missing block, or ABI drift.
pub fn parse_sentinels_tablet_with_trace(
    raw: &[u8],
) -> Result<(SentinelTable, SentinelTrace), ScanError> {
    let text = validate_ascii(raw)?;
    let mut table = SentinelTable::empty_zeroed();
    let mut trace = SentinelTrace::empty(SourceFormat::Tablet);
    let mut expected_block = 1u8;
    let mut active_block = 0u8;
    let mut active_room: (u8, u8) = (0, 0);
    let mut wx_safe = false;
    let mut bands_seen = [false; BAND_COUNT];
    let mut sents_seen = [false; SENTINEL_COUNT];

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        trace.lines_scanned = clamp_u16(line_no);
        let line = strip_cr(raw_line);
        let Some(row) = validate_tablet_line(line, line_no)? else {
            continue;
        };

        if let Some(b) = parse_block_marker(row.inner) {
            if b != expected_block {
                return Err(ScanError::MissingBlock(expected_block));
            }
            active_block = b;
            expected_block += 1;
            active_room = (0, 0);
            continue;
        }
        let is_wx_marker = row.gutter.contains("wx_safe")
            || row.gutter.contains("pure_data")
            || row.inner.contains("wx_safe");
        if active_block == 1 && is_wx_marker {
            wx_safe = true;
        }
        if let Some(room) = parse_room_marker(row.inner) {
            active_room = room;
            continue;
        }

        if active_block == 2 && active_room == (2, 2) {
            if let Some([left, right]) = split_pipes::<2>(row.inner) {
                parse_room22_pair(left, line_no, &mut table)?;
                parse_room22_pair(right, line_no, &mut table)?;
                if trace.header_origin.line_start == 0 {
                    trace.header_origin = SourceOrigin::tablet_row(
                        SourceZone::TabletInner,
                        active_block,
                        active_room.0,
                        active_room.1,
                        line_no,
                    );
                } else {
                    trace.header_origin.record_line(line_no);
                }
            }
        } else if active_block == 2 && active_room == (2, 3) {
            if let Some([band_str, bytes_str, slots_str, _role]) = split_pipes::<4>(row.inner) {
                if band_str == "BAND" {
                    continue;
                }
                let band =
                    SentinelBand::from_id(band_str).ok_or(ScanError::InvalidField(line_no))?;
                let (byte_min, byte_max) = parse_u8_range(bytes_str, line_no)?;
                let slot_count = parse_u8_dec(slots_str, line_no)?;
                let idx = band as usize;
                if bands_seen[idx] {
                    return Err(ScanError::ParityMismatch);
                }
                bands_seen[idx] = true;
                table.bands[idx] = BandSpec {
                    band,
                    byte_min,
                    byte_max,
                    slot_count,
                };
                trace.band_origins[idx] = SourceOrigin::tablet_row(
                    SourceZone::TabletInner,
                    active_block,
                    active_room.0,
                    active_room.1,
                    line_no,
                );
            }
        } else if active_block == 3 && active_room.0 == 3 {
            let Some(band) = SentinelBand::from_body_room(active_room.1) else {
                continue;
            };
            let row5 = if let Some(c6) = split_pipes::<6>(row.inner) {
                Some([c6[0], c6[1], c6[2], c6[3], c6[4]])
            } else {
                split_pipes::<5>(row.inner)
            };
            if let Some([dec_str, hex_str, sym_str, mac_str, rec_str]) = row5 {
                if dec_str == "DEC" {
                    continue;
                }
                let dec = parse_u8_dec(dec_str, line_no)?;
                let hex = parse_u8_hex(hex_str, line_no)?;
                if dec != hex || dec < SENTINEL_BYTE_MIN {
                    return Err(ScanError::ParityMismatch);
                }
                let t4_tok = extract_gutter_bracket(row.gutter)
                    .ok_or(ScanError::InvalidField(line_no))?;
                let t4_state =
                    T4State::from_token(t4_tok).ok_or(ScanError::InvalidField(line_no))?;
                let slot = usize::from(dec - SENTINEL_BYTE_MIN);
                if sents_seen[slot] {
                    return Err(ScanError::ParityMismatch);
                }
                sents_seen[slot] = true;
                table.entries[slot] = SentinelSpec {
                    byte_dec: dec,
                    band,
                    symbol: FixedStr::from_checked_str(sym_str, line_no)?,
                    c_macro: FixedStr::from_checked_str(mac_str, line_no)?,
                    t4_state,
                    recoverable: parse_bool_ascii(rec_str, line_no)?,
                };
                trace.entry_origins[slot] = SourceOrigin::tablet_row(
                    SourceZone::TabletInnerAndGutter,
                    active_block,
                    active_room.0,
                    active_room.1,
                    line_no,
                );
            }
        }
    }

    if expected_block <= 5 {
        return Err(ScanError::MissingBlock(expected_block));
    }
    if !wx_safe {
        return Err(ScanError::ExecutableViolation(1));
    }
    let found_bands = bands_seen.iter().filter(|&&b| b).count();
    if found_bands != BAND_COUNT {
        return Err(ScanError::CountMismatch {
            expected: BAND_COUNT,
            found: found_bands,
        });
    }
    let found_sents = sents_seen.iter().filter(|&&s| s).count();
    if found_sents != SENTINEL_COUNT {
        return Err(ScanError::CountMismatch {
            expected: SENTINEL_COUNT,
            found: found_sents,
        });
    }
    table.validate_invariants()?;
    Ok((table, trace))
}

/// Parses geometric `data/abi/sentinels.tablet` directly into [`SentinelTable`]
/// while enforcing `100`-col vault walls, col-`77` pillar, W^X, and 5-Block order.
///
/// # Errors
/// Returns [`ScanError`] on collider fracture, W^X fault, missing block, or ABI drift.
pub fn parse_sentinels_tablet(raw: &[u8]) -> Result<SentinelTable, ScanError> {
    parse_sentinels_tablet_with_trace(raw).map(|(table, _)| table)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies minimal TOML/tablet parsing rejects truncated inputs cleanly in memory.
///
/// # Errors
/// Returns a static diagnostic string if empty inputs succeed unexpectedly.
pub fn sentinel_reader_self_audit() -> Result<(), &'static str> {
    if parse_sentinels_toml(b"").is_ok() || parse_sentinels_tablet(b"").is_ok() {
        return Err("sentinel reader self-audit failed: empty input accepted");
    }
    let bad = b"#!/bin/sh\n";
    if parse_sentinels_tablet(bad) != Err(ScanError::ExecutableViolation(1)) {
        return Err("sentinel reader self-audit failed: W^X shebang bypassed");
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

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Path Helpers)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinel_reader_sec1_always_pass_room22_pair() {
        let mut t = SentinelTable::empty_zeroed();
        assert!(parse_room22_pair("trits_per_tryte : 5", 1, &mut t).is_ok());
        assert!(parse_room22_pair("data_byte_range : 0..242", 2, &mut t).is_ok());
        assert_eq!(t.trits_per_tryte, 5);
        assert_eq!(t.data_byte_max, 242);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinel_reader_sec2_never_fail_rejects_broken_toml_and_tablet() {
        assert_eq!(
            parse_sentinels_toml(b"[tryte5]\ntrits_per_tryte = 5\n"),
            Err(ScanError::CountMismatch {
                expected: 4,
                found: 0
            })
        );
        assert_eq!(
            parse_sentinels_tablet(b"+===short\n"),
            Err(ScanError::WallFracture(1))
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Room-to-Band & Duplicate Rejection Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinel_reader_sec3_invariants_room_mapping() {
        assert_eq!(SentinelBand::from_body_room(1), Some(SentinelBand::T4Verdicts));
        assert_eq!(SentinelBand::from_body_room(2), Some(SentinelBand::DomainEscape));
        assert_eq!(SentinelBand::from_body_room(3), Some(SentinelBand::HardwareTraps));
        assert_eq!(SentinelBand::from_body_room(4), Some(SentinelBand::NullAnchor));
        assert_eq!(SentinelBand::from_body_room(5), None);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_sentinel_reader_sec4_emergence_self_audit_and_readiness() {
        assert!(sentinel_reader_self_audit().is_ok());
        assert!(is_sentinel_reader_ready());
        assert_eq!(sentinel_reader_status(), "READY");
        assert_eq!(
            SENTINEL_READER_MODULE_ID,
            "omnicode.track0.bedrock.sentinels.reader"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Dual Reader Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the dual sentinel reader passes [`sentinel_reader_self_audit`].
pub fn is_sentinel_reader_ready() -> bool {
    sentinel_reader_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock status queries.
pub fn sentinel_reader_status() -> &'static str {
    if is_sentinel_reader_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Sentinel Reader Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 dual `.toml`/`.tablet` sentinel reader.
pub const SENTINEL_READER_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels.reader";
