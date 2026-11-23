// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Dual-Format Zero-Heap Registers Reader: .toml & .tablet Vault Parser )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/registers/reader.rs
// @id            omnicode.track0.bedrock.registers.reader
// @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Dual Reader)
// @archetype     bedrock | zero_heap_dual_reader
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon ABI (`RegBank` / `omnicode_regbank_t`)
// @role          Parse Both registers.toml & registers.tablet Into RegisterTable
// @maturity      Leg 0 Pass 1 Dual Reader (no_std + ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 no_std pure core
// @scale         O(N) single-pass byte scan with zero dynamic allocations
// @seams         in: data/abi/registers.{toml,tablet} | out: RegisterTable
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 100-col vault walls, col-77 pillar, and W^X passivity.
//                3. Verifies all 4 polarity planes and all 27 tribble slots.
//                4. Zero heap allocations; exact parity with compiled ABI.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the dual-format zero-heap parsers proving both traditional
//   `registers.toml` and geometric `registers.tablet` decode byte-for-byte into
//   the exact same [`RegisterTable`] as [`RegisterTable::canonical`].
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads both the key-value register list (`.toml`) and the architectural room
//   vault (`.tablet`), placing all 27 pronoun and hardware truth slots into one
//   checked `208`-byte contract so neither representation can drift silently.
//
//   ### For Systems Programmers & Engine Architects:
//   Pure `core` finite-state parsers routing all bounds/collider faults through
//   [`ScanError`] (`0xF3` W^X/Block halt, `0xF9` collider bounds, `0xFB` parity).
// =============================================================================

//! Dual-format `.toml` and `.tablet` zero-heap parsers for [`RegisterTable`].

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports & Incremental TOML State Structs )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Core Imports & TOML Incremental Accumulators
// -----------------------------------------------------------------------------

use crate::registers::{
    PLANE_COUNT, PlaneSpec, REGISTER_SLOTS_TOTAL, RegisterPlane, RegisterSpec, RegisterTable,
    RegisterTrace, canonical_slot, parse_tribble,
};
use crate::scan::{
    FixedStr, ScanError, SourceFormat, SourceOrigin, SourceZone, clamp_u16, extract_gutter_bracket,
    parse_block_marker, parse_i16_dec, parse_i8_dec, parse_room_marker, parse_toml_kv,
    parse_u16_dec, parse_u8_dec, split_pipes, strip_cr, strip_toml_comment, trim_ascii,
    unquote_toml_str, validate_ascii, validate_tablet_line,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TomlSection {
    Other,
    Layout,
    Planes,
    Registers,
}

#[derive(Clone, Copy)]
struct PendingPlane {
    plane: Option<RegisterPlane>,
    polarity: Option<i8>,
    index_min: Option<i8>,
    index_max: Option<i8>,
    origin: SourceOrigin,
}

impl PendingPlane {
    const fn empty() -> Self {
        Self {
            plane: None,
            polarity: None,
            index_min: None,
            index_max: None,
            origin: SourceOrigin::empty(SourceFormat::Toml),
        }
    }

    fn flush_into(
        &mut self,
        table: &mut RegisterTable,
        trace: &mut RegisterTrace,
        seen: &mut [bool; PLANE_COUNT],
    ) -> Result<(), ScanError> {
        let plane = self.plane.ok_or(ScanError::InvalidField(0))?;
        let polarity = self.polarity.ok_or(ScanError::InvalidField(0))?;
        let index_min = self.index_min.ok_or(ScanError::InvalidField(0))?;
        let index_max = self.index_max.ok_or(ScanError::InvalidField(0))?;
        let idx = plane as usize;
        if seen[idx] {
            return Err(ScanError::ParityMismatch);
        }
        seen[idx] = true;
        table.planes[idx] = PlaneSpec {
            plane,
            polarity,
            index_min,
            index_max,
        };
        trace.plane_origins[idx] = self.origin;
        *self = Self::empty();
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct PendingRegister {
    index: Option<i8>,
    tribble: Option<[u8; 3]>,
    code: Option<FixedStr<8>>,
    name: Option<FixedStr<16>>,
    plane: Option<RegisterPlane>,
    group: Option<FixedStr<16>>,
    storage_offset_bytes: Option<i16>,
    x86_64: Option<FixedStr<16>>,
    arm64: Option<FixedStr<16>>,
    riscv64: Option<FixedStr<16>>,
    origin: SourceOrigin,
}

impl PendingRegister {
    const fn empty() -> Self {
        Self {
            index: None,
            tribble: None,
            code: None,
            name: None,
            plane: None,
            group: None,
            storage_offset_bytes: None,
            x86_64: None,
            arm64: None,
            riscv64: None,
            origin: SourceOrigin::empty(SourceFormat::Toml),
        }
    }

    fn flush_into(
        &mut self,
        table: &mut RegisterTable,
        trace: &mut RegisterTrace,
        seen: &mut [bool; REGISTER_SLOTS_TOTAL],
    ) -> Result<(), ScanError> {
        let index = self.index.ok_or(ScanError::InvalidField(0))?;
        let slot = canonical_slot(index).ok_or(ScanError::InvalidNumber(0))?;
        if seen[slot] {
            return Err(ScanError::ParityMismatch);
        }
        seen[slot] = true;
        table.entries[slot] = RegisterSpec {
            index,
            tribble: self.tribble.ok_or(ScanError::InvalidField(0))?,
            code: self.code.ok_or(ScanError::InvalidField(0))?,
            name: self.name.ok_or(ScanError::InvalidField(0))?,
            plane: self.plane.ok_or(ScanError::InvalidField(0))?,
            group: self.group.ok_or(ScanError::InvalidField(0))?,
            storage_offset_bytes: self.storage_offset_bytes.ok_or(ScanError::InvalidField(0))?,
            x86_64: self.x86_64.ok_or(ScanError::InvalidField(0))?,
            arm64: self.arm64.ok_or(ScanError::InvalidField(0))?,
            riscv64: self.riscv64.ok_or(ScanError::InvalidField(0))?,
        };
        trace.entry_origins[slot] = self.origin;
        *self = Self::empty();
        Ok(())
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Dual-Format .toml and .tablet Register Table Parsers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Traditional `.toml` Registers Reader
// -----------------------------------------------------------------------------

/// Parses `data/abi/registers.toml` into `(RegisterTable, RegisterTrace)` with
/// zero heap allocations, preserving exact 1-based line spans per entry.
///
/// # Errors
/// Returns [`ScanError`] if ASCII, TOML values, plane/register counts (`4` /
/// `27`), offsets, or tribble negation symmetry fail.
pub fn parse_registers_toml_with_trace(
    raw: &[u8],
) -> Result<(RegisterTable, RegisterTrace), ScanError> {
    let text = validate_ascii(raw)?;
    let mut table = RegisterTable::empty_zeroed();
    let mut trace = RegisterTrace::empty(SourceFormat::Toml);
    trace.header_origin.zone = SourceZone::TomlSection;
    let mut section = TomlSection::Other;
    let mut cur_plane = PendingPlane::empty();
    let mut cur_reg = PendingRegister::empty();
    let mut plane_open = false;
    let mut reg_open = false;
    let mut planes_seen = [false; PLANE_COUNT];
    let mut regs_seen = [false; REGISTER_SLOTS_TOTAL];

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        trace.lines_scanned = clamp_u16(line_no);
        let line = trim_ascii(strip_toml_comment(strip_cr(raw_line)));
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if plane_open {
                cur_plane.flush_into(&mut table, &mut trace, &mut planes_seen)?;
                plane_open = false;
            }
            if reg_open {
                cur_reg.flush_into(&mut table, &mut trace, &mut regs_seen)?;
                reg_open = false;
            }
            section = match line {
                "[layout]" => {
                    trace.header_origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Layout
                }
                "[[planes]]" => {
                    plane_open = true;
                    cur_plane.origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Planes
                }
                "[[registers]]" => {
                    reg_open = true;
                    cur_reg.origin = SourceOrigin::toml_span(line_no, line_no);
                    TomlSection::Registers
                }
                _ => TomlSection::Other,
            };
            continue;
        }
        let Some((k, v)) = parse_toml_kv(line) else {
            continue;
        };
        match section {
            TomlSection::Layout => {
                trace.header_origin.record_line(line_no);
                match k {
                    "register_address_min" => table.address_min = parse_i8_dec(v, line_no)?,
                    "register_address_max" => table.address_max = parse_i8_dec(v, line_no)?,
                    "register_slots_total" => table.slots_total = parse_u8_dec(v, line_no)?,
                    "stored_slots" => table.stored_slots = parse_u8_dec(v, line_no)?,
                    "word_bytes" => table.word_bytes = parse_u8_dec(v, line_no)?,
                    "regbank_size_bytes" => table.regbank_size_bytes = parse_u16_dec(v, line_no)?,
                    _ => {}
                }
            }
            TomlSection::Planes => {
                cur_plane.origin.record_line(line_no);
                match k {
                    "id" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let plane =
                            RegisterPlane::from_id(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_plane.plane = Some(plane);
                    }
                    "polarity" => cur_plane.polarity = Some(parse_i8_dec(v, line_no)?),
                    "index_min" => cur_plane.index_min = Some(parse_i8_dec(v, line_no)?),
                    "index_max" => cur_plane.index_max = Some(parse_i8_dec(v, line_no)?),
                    _ => {}
                }
            }
            TomlSection::Registers => {
                cur_reg.origin.record_line(line_no);
                match k {
                    "index" => cur_reg.index = Some(parse_i8_dec(v, line_no)?),
                    "tribble" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let tri = parse_tribble(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.tribble = Some(tri);
                    }
                    "code" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.code = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "name" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.name = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "plane" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        let plane =
                            RegisterPlane::from_id(s).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.plane = Some(plane);
                    }
                    "group" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.group = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "storage_offset_bytes" => {
                        cur_reg.storage_offset_bytes = Some(parse_i16_dec(v, line_no)?);
                    }
                    "x86_64" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.x86_64 = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "arm64" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.arm64 = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    "riscv64" => {
                        let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(line_no))?;
                        cur_reg.riscv64 = Some(FixedStr::from_checked_str(s, line_no)?);
                    }
                    _ => {}
                }
            }
            TomlSection::Other => {}
        }
    }

    if plane_open {
        cur_plane.flush_into(&mut table, &mut trace, &mut planes_seen)?;
    }
    if reg_open {
        cur_reg.flush_into(&mut table, &mut trace, &mut regs_seen)?;
    }

    let found_planes = planes_seen.iter().filter(|&&b| b).count();
    if found_planes != PLANE_COUNT {
        return Err(ScanError::CountMismatch {
            expected: PLANE_COUNT,
            found: found_planes,
        });
    }
    let found_regs = regs_seen.iter().filter(|&&b| b).count();
    if found_regs != REGISTER_SLOTS_TOTAL {
        return Err(ScanError::CountMismatch {
            expected: REGISTER_SLOTS_TOTAL,
            found: found_regs,
        });
    }
    table.validate_invariants()?;
    Ok((table, trace))
}

/// Parses `data/abi/registers.toml` into [`RegisterTable`] without allocating.
///
/// # Errors
/// Returns [`ScanError`] if ASCII, TOML values, plane/register counts (`4` /
/// `27`), offsets, or tribble negation symmetry fail.
pub fn parse_registers_toml(raw: &[u8]) -> Result<RegisterTable, ScanError> {
    parse_registers_toml_with_trace(raw).map(|(table, _)| table)
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Geometric `.tablet` Registers Vault Reader
// -----------------------------------------------------------------------------

fn leading_ascii_token(s: &str) -> &str {
    let t = trim_ascii(s);
    match t.find([' ', '(']) {
        Some(idx) => trim_ascii(&t[..idx]),
        None => t,
    }
}

fn parse_i8_range(s: &str, line_no: usize) -> Result<(i8, i8), ScanError> {
    let t = trim_ascii(s);
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line_no))?;
    Ok((parse_i8_dec(left, line_no)?, parse_i8_dec(right, line_no)?))
}

fn parse_reg_room22_pair(
    pair: &str,
    gutter: &str,
    line_no: usize,
    table: &mut RegisterTable,
) -> Result<(), ScanError> {
    if let Some((_, gval)) = gutter.split_once("size:") {
        table.regbank_size_bytes = parse_u16_dec(leading_ascii_token(gval), line_no)?;
    }
    let Some((k, v)) = pair.split_once(':') else {
        return Ok(());
    };
    let key = trim_ascii(k);
    let val = trim_ascii(v);
    match key {
        "register_address" => {
            let (lo, hi) = parse_i8_range(val, line_no)?;
            table.address_min = lo;
            table.address_max = hi;
        }
        "total_slots" => table.slots_total = parse_u8_dec(leading_ascii_token(val), line_no)?,
        "stored_slots" => table.stored_slots = parse_u8_dec(leading_ascii_token(val), line_no)?,
        "word_width" => {
            if let Some(open) = val.find('(') {
                let inner = &val[open + 1..];
                if let Some(b_pos) = inner.find('B') {
                    table.word_bytes = parse_u8_dec(&inner[..b_pos], line_no)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn split_code_and_group(
    tag: &str,
    line_no: usize,
) -> Result<(FixedStr<8>, FixedStr<16>), ScanError> {
    let t = trim_ascii(tag);
    let mut parts = t.split_ascii_whitespace();
    let code = parts.next().ok_or(ScanError::InvalidField(line_no))?;
    let group = parts.next().ok_or(ScanError::InvalidField(line_no))?;
    if parts.next().is_some() {
        return Err(ScanError::InvalidField(line_no));
    }
    Ok((
        FixedStr::from_checked_str(code, line_no)?,
        FixedStr::from_checked_str(group, line_no)?,
    ))
}

/// Parses geometric `data/abi/registers.tablet` into `(RegisterTable, RegisterTrace)`
/// while verifying `100`-col walls, col-`77` pillar, W^X, and 5-Block order.
///
/// # Errors
/// Returns [`ScanError`] on collider fracture, missing block, or symmetry drift.
pub fn parse_registers_tablet_with_trace(
    raw: &[u8],
) -> Result<(RegisterTable, RegisterTrace), ScanError> {
    let text = validate_ascii(raw)?;
    let mut table = RegisterTable::empty_zeroed();
    let mut trace = RegisterTrace::empty(SourceFormat::Tablet);
    let mut expected_block = 1u8;
    let mut active_block = 0u8;
    let mut active_room: (u8, u8) = (0, 0);
    let mut wx_safe = false;
    let mut planes_seen = [false; PLANE_COUNT];
    let mut regs_seen = [false; REGISTER_SLOTS_TOTAL];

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
                parse_reg_room22_pair(left, row.gutter, line_no, &mut table)?;
                parse_reg_room22_pair(right, row.gutter, line_no, &mut table)?;
                if trace.header_origin.line_start == 0 {
                    trace.header_origin = SourceOrigin::tablet_row(
                        SourceZone::TabletInnerAndGutter,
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
            if let Some([plane_str, pol_str, idx_str, _off, _role]) = split_pipes::<5>(row.inner) {
                if plane_str == "PLANE" {
                    continue;
                }
                let plane =
                    RegisterPlane::from_id(plane_str).ok_or(ScanError::InvalidField(line_no))?;
                let polarity = parse_i8_dec(pol_str, line_no)?;
                let (index_min, index_max) = parse_i8_range(idx_str, line_no)?;
                let pidx = plane as usize;
                if planes_seen[pidx] {
                    return Err(ScanError::ParityMismatch);
                }
                planes_seen[pidx] = true;
                table.planes[pidx] = PlaneSpec {
                    plane,
                    polarity,
                    index_min,
                    index_max,
                };
                trace.plane_origins[pidx] = SourceOrigin::tablet_row(
                    SourceZone::TabletInner,
                    active_block,
                    active_room.0,
                    active_room.1,
                    line_no,
                );
            }
        } else if active_block == 3 && active_room.0 == 3 {
            let Some(plane) = RegisterPlane::from_body_room(active_room.1) else {
                continue;
            };
            let row7 = if let Some(c8) = split_pipes::<8>(row.inner) {
                Some([c8[0], c8[1], c8[2], c8[3], c8[4], c8[5], c8[6]])
            } else {
                split_pipes::<7>(row.inner)
            };
            if let Some([idx_str, tri_str, name_str, off_str, x86_str, arm_str, rv_str]) = row7 {
                if idx_str == "IDX" {
                    continue;
                }
                let reg_idx = parse_i8_dec(idx_str, line_no)?;
                let tribble = parse_tribble(tri_str).ok_or(ScanError::InvalidField(line_no))?;
                let offset = parse_i16_dec(off_str, line_no)?;
                let gutter_tag = extract_gutter_bracket(row.gutter)
                    .ok_or(ScanError::InvalidField(line_no))?;
                let (code, group) = split_code_and_group(gutter_tag, line_no)?;
                let slot = canonical_slot(reg_idx).ok_or(ScanError::InvalidNumber(line_no))?;
                if regs_seen[slot] {
                    return Err(ScanError::ParityMismatch);
                }
                regs_seen[slot] = true;
                table.entries[slot] = RegisterSpec {
                    index: reg_idx,
                    tribble,
                    code,
                    name: FixedStr::from_checked_str(name_str, line_no)?,
                    plane,
                    group,
                    storage_offset_bytes: offset,
                    x86_64: FixedStr::from_checked_str(x86_str, line_no)?,
                    arm64: FixedStr::from_checked_str(arm_str, line_no)?,
                    riscv64: FixedStr::from_checked_str(rv_str, line_no)?,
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
    let found_planes = planes_seen.iter().filter(|&&b| b).count();
    if found_planes != PLANE_COUNT {
        return Err(ScanError::CountMismatch {
            expected: PLANE_COUNT,
            found: found_planes,
        });
    }
    let found_regs = regs_seen.iter().filter(|&&b| b).count();
    if found_regs != REGISTER_SLOTS_TOTAL {
        return Err(ScanError::CountMismatch {
            expected: REGISTER_SLOTS_TOTAL,
            found: found_regs,
        });
    }
    table.validate_invariants()?;
    Ok((table, trace))
}

/// Parses geometric `data/abi/registers.tablet` directly into [`RegisterTable`]
/// while verifying `100`-col walls, col-`77` pillar, W^X, and 5-Block order.
///
/// # Errors
/// Returns [`ScanError`] on collider fracture, missing block, or symmetry drift.
pub fn parse_registers_tablet(raw: &[u8]) -> Result<RegisterTable, ScanError> {
    parse_registers_tablet_with_trace(raw).map(|(table, _)| table)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies empty and W^X-violating inputs fail cleanly without allocation.
///
/// # Errors
/// Returns a static diagnostic string if empty or `#!` inputs succeed.
pub fn register_reader_self_audit() -> Result<(), &'static str> {
    if parse_registers_toml(b"").is_ok() || parse_registers_tablet(b"").is_ok() {
        return Err("register reader self-audit failed: empty input accepted");
    }
    if parse_registers_tablet(b"#!/usr/bin/env\n") != Err(ScanError::ExecutableViolation(1)) {
        return Err("register reader self-audit failed: W^X shebang bypassed");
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
    fn test_reg_reader_sec1_always_pass_pair_and_gutter_split() {
        let mut t = RegisterTable::empty_zeroed();
        assert!(
            parse_reg_room22_pair("register_address : -13..+13", "size:   208 bytes    ", 1, &mut t)
                .is_ok()
        );
        assert!(parse_reg_room22_pair("word_width : 64-bit (8B)", "", 2, &mut t).is_ok());
        assert_eq!(t.address_min, -13);
        assert_eq!(t.address_max, 13);
        assert_eq!(t.regbank_size_bytes, 208);
        assert_eq!(t.word_bytes, 8);
        let (code, grp) = split_code_and_group("X+4   value", 3).unwrap();
        assert_eq!(code.as_str(), "X+4");
        assert_eq!(grp.as_str(), "value");
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_reg_reader_sec2_never_fail_rejects_short_inputs() {
        assert_eq!(
            parse_registers_toml(b"[layout]\nword_bytes = 8\n"),
            Err(ScanError::CountMismatch {
                expected: 4,
                found: 0
            })
        );
        assert_eq!(
            parse_registers_tablet(b"| bad_width |\n"),
            Err(ScanError::WallFracture(1))
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Canonical Slot Mapping & Room Taxonomy)
    // -------------------------------------------------------------------------

    #[test]
    fn test_reg_reader_sec3_invariants_room_and_slot_bounds() {
        assert_eq!(RegisterPlane::from_body_room(1), Some(RegisterPlane::CenterEquilibrium));
        assert_eq!(RegisterPlane::from_body_room(2), Some(RegisterPlane::ExecPositive));
        assert_eq!(RegisterPlane::from_body_room(3), Some(RegisterPlane::CsrNegative));
        assert_eq!(RegisterPlane::from_body_room(4), Some(RegisterPlane::ExtReserved));
        assert_eq!(canonical_slot(0), Some(0));
        assert_eq!(canonical_slot(13), Some(13));
        assert_eq!(canonical_slot(-1), Some(14));
        assert_eq!(canonical_slot(-13), Some(26));
        assert_eq!(canonical_slot(-14), None);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_reg_reader_sec4_emergence_self_audit_and_readiness() {
        assert!(register_reader_self_audit().is_ok());
        assert!(is_register_reader_ready());
        assert_eq!(register_reader_status(), "READY");
        assert_eq!(
            REGISTER_READER_MODULE_ID,
            "omnicode.track0.bedrock.registers.reader"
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

/// Returns `true` when the dual register reader passes [`register_reader_self_audit`].
pub fn is_register_reader_ready() -> bool {
    register_reader_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 register status telemetry.
pub fn register_reader_status() -> &'static str {
    if is_register_reader_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Register Reader Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 dual `.toml`/`.tablet` register reader.
pub const REGISTER_READER_MODULE_ID: &str = "omnicode.track0.bedrock.registers.reader";
