// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Zero-Heap Fixed ASCII Types, Bounds Traps & Pure no_std Parsing Floor )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/scan.rs
// @id            omnicode.track0.bedrock.scan
// @layer         Track 0 Layer 1 - Silicon Bedrock Scanner & Fixed Text Primitives
// @archetype     bedrock | zero_heap_scanner_primitives
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon & Hardware Foundation
// @role          Provide Shared Zero-Heap Strings, Errors & .toml/.tablet Readers
// @maturity      Leg 0 Pass 1 Bedrock Core (no_std + ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 no_std pure core
// @scale         O(N) linear pass over fixed slices; O(1) memory per FixedStr
// @seams         in: data/*.{toml,tablet} | out: bedrock/{sentinels,registers}
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Strictly no_std (`core` only) with zero heap allocations.
//                3. Enforces 100-col Vault walls and col-77 solid central pillar.
//                4. Maps scanner faults directly onto Tryte5 trap sentinels.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Supplies the shared zero-heap building blocks needed for Track 0 bedrock
//   code to validate 7-bit ASCII inputs, enforce .tablet geometric vault
//   colliders, split key-value TOML/tablet lines, and report deterministic traps.
//
//   ### For Everyday Builders & Non-Programmers:
//   Turns raw text sheets (both .toml and visual .tablet vaults) into clean,
//   checked numbers and labels inside fixed-size slots -- never growing memory
//   unpredictably or guessing when a wall or number breaks.
//
//   ### For Systems Programmers & Engine Architects:
//   Eliminates duplicate TOML/tablet scanning loops across `sentinels` and
//   `registers` via [`FixedStr`], [`ScanError`], and shared pure `core` parsers
//   (`validate_tablet_line`, `split_pipes`, `parse_toml_kv`, radix decoders).
// =============================================================================

//! Shared zero-heap `no_std` scanner primitives and `.tablet`/`.toml` helpers.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports, Geometric Vault Constants, FixedStr & ScanError Taxonomy )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Core-Only Imports & Geometric Vault Constants
// -----------------------------------------------------------------------------

use core::fmt;
use core::str;

/// Canonical line byte width of Sovereign `.tablet` vault rows (`140` ASCII bytes).
pub const TABLET_VAULT_COLS: usize = 140;

/// Zero-based byte index (`119`, 1-based col `120`) of the Sovereign `||` pillar.
pub const TABLET_PILLAR_IDX: usize = 119;

/// Zero-based byte index (`3`, 1-based col `4`) of Sovereign inner room walls.
pub const TABLET_ROOM_LEFT_IDX: usize = 3;

/// Zero-based byte index (`117`, 1-based col `118`) of Sovereign room right walls.
pub const TABLET_ROOM_RIGHT_IDX: usize = 117;

/// Legacy compatibility `.tablet` vault line width (`100` ASCII bytes).
pub const TABLET_LEGACY_COLS: usize = 100;

/// Legacy 100-col `.tablet` central pillar index (`76`, 1-based col `77`).
pub const TABLET_LEGACY_PILLAR_IDX: usize = 76;

/// Legacy 100-col `.tablet` inner room left wall index (`2`).
pub const TABLET_LEGACY_ROOM_LEFT_IDX: usize = 2;

/// Legacy 100-col `.tablet` inner room right wall index (`74`).
pub const TABLET_LEGACY_ROOM_RIGHT_IDX: usize = 74;

/// Tryte5 `HALT` sentinel byte (`243` / `0xF3`) for unrecoverable W^X breaches.
const TRAP_SENTINEL_HALT: u8 = 0xF3;

/// Tryte5 `TRAP_BOUNDS` sentinel byte (`249` / `0xF9`) for wall/width faults.
const TRAP_SENTINEL_BOUNDS: u8 = 0xF9;

/// Tryte5 `TRAP_PARITY_CRC` sentinel byte (`251` / `0xFB`) for schema drift.
const TRAP_SENTINEL_PARITY: u8 = 0xFB;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Fixed-Capacity Stack String (`ALLOC_ZERO_HEAP`)
// -----------------------------------------------------------------------------

/// Fixed-capacity ASCII string stored inline with zero heap allocation.
///
/// ### For Everyday Builders & Non-Programmers
/// A tiny labeled postcard slot on the stack or inside a fixed table: it holds
/// up to `N` bytes cleanly without ever calling a dynamic memory allocator.
///
/// ### For Systems Programmers & Engine Architects
/// `#[repr(C)]` POD value safe for `no_std`, static `.rodata` tables, and
/// bitwise comparisons across `.toml`, `.tablet`, and compiled C ABI structs.
#[repr(C)]
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct FixedStr<const N: usize> {
    /// Raw ASCII byte storage padded with zeros beyond `len`.
    pub bytes: [u8; N],
    /// Active byte count (`0..=N` capped by `u8::MAX`).
    pub len: u8,
}

impl<const N: usize> FixedStr<N> {
    /// Creates an empty zero-filled fixed string at compile time.
    pub const fn empty() -> Self {
        Self {
            bytes: [0u8; N],
            len: 0,
        }
    }

    /// Constructs a [`FixedStr`] from a `&str`, truncating cleanly if longer
    /// than `N` or `255` bytes (used for canonical compile-time table constants).
    pub const fn from_str_trunc(s: &str) -> Self {
        let raw = s.as_bytes();
        let cap = if N < 255 { N } else { 255 };
        let limit = if raw.len() < cap { raw.len() } else { cap };
        let mut out = [0u8; N];
        let mut i = 0;
        while i < limit {
            out[i] = raw[i];
            i += 1;
        }
        Self {
            bytes: out,
            len: limit as u8,
        }
    }

    /// Parses a trimmed slice into a fixed string, rejecting empty or over-long
    /// inputs with [`ScanError::InvalidField`].
    ///
    /// # Errors
    /// Returns [`ScanError::InvalidField`] when `s` is empty or exceeds `N`.
    pub fn from_checked_str(s: &str, line: usize) -> Result<Self, ScanError> {
        let trimmed = trim_ascii(s);
        let raw = trimmed.as_bytes();
        if raw.is_empty() || raw.len() > N || raw.len() > u8::MAX as usize {
            return Err(ScanError::InvalidField(line));
        }
        Ok(Self::from_str_trunc(trimmed))
    }

    /// Returns the active byte slice (`&bytes[..len]`).
    pub fn as_bytes(&self) -> &[u8] {
        let n = (self.len as usize).min(N);
        &self.bytes[..n]
    }

    /// Returns the active ASCII `&str` view (falling back to `""` on corrupt bytes).
    pub fn as_str(&self) -> &str {
        str::from_utf8(self.as_bytes()).unwrap_or("")
    }
}

impl<const N: usize> Default for FixedStr<N> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<const N: usize> fmt::Debug for FixedStr<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Deterministic Scan Error Taxonomy & Trap Mapping
// -----------------------------------------------------------------------------

/// Deterministic scanner and structural validation errors mapped to Track 0 traps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanError {
    /// Non-ASCII or disallowed control byte found at 1-based line number.
    NonAscii(usize),
    /// Executable shebang `#!` or missing W^X passivity lock in `.tablet` data.
    ExecutableViolation(usize),
    /// Outer vault line length != `100` or missing left/right collider walls.
    WallFracture(usize),
    /// Solid central pillar at column `77` (`index 76`) missing or shifted.
    PillarFracture(usize),
    /// Malformed or out-of-range decimal integer at line number.
    InvalidNumber(usize),
    /// Malformed or out-of-range `0xNN` hexadecimal byte at line number.
    InvalidHex(usize),
    /// Invalid boolean token (`true`/`false`) at line number.
    InvalidBool(usize),
    /// Missing, empty, over-long, or unrecognized field value at line number.
    InvalidField(usize),
    /// Expected `BLOCK N` missing or non-monotonic in vault order.
    MissingBlock(u8),
    /// Parsed section record count differed from canonical ABI requirement.
    CountMismatch {
        /// Expected item count locked by ABI.
        expected: usize,
        /// Observed item count parsed from input.
        found: usize,
    },
    /// Structural invariant, contiguity, or `.toml`/`.tablet` parity breach.
    ParityMismatch,
}

impl ScanError {
    /// Maps each scanner error deterministically onto its Track 0 Tryte5 trap byte.
    pub const fn trap_sentinel(self) -> u8 {
        match self {
            Self::ExecutableViolation(_) | Self::MissingBlock(_) => TRAP_SENTINEL_HALT,
            Self::WallFracture(_) | Self::PillarFracture(_) | Self::InvalidField(_) => {
                TRAP_SENTINEL_BOUNDS
            }
            Self::NonAscii(_)
            | Self::InvalidNumber(_)
            | Self::InvalidHex(_)
            | Self::InvalidBool(_)
            | Self::CountMismatch { .. }
            | Self::ParityMismatch => TRAP_SENTINEL_PARITY,
        }
    }
}

/// Borrowed slice view of a single validated `.tablet` body line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabletRow<'a> {
    /// 1-based source line number inside the `.tablet` file.
    pub line_no: usize,
    /// Inner Court slice covering 1-based columns `2..=76` (`75` bytes).
    pub inner: &'a str,
    /// Outer Gutter slice covering 1-based columns `78..=99` (`22` bytes).
    pub gutter: &'a str,
}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.4: Zero-Heap Read Provenance & Location Witness Types
// -----------------------------------------------------------------------------

/// Declarative format from which an ABI record or table was loaded.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceFormat {
    /// Compile-time pinned constant structure inside Rust/C bedrock.
    Compiled = 0,
    /// Standard flat key-value `.toml` interchange manifest.
    Toml = 1,
    /// Geometric `100`-column `.tablet` vault.
    Tablet = 2,
}

impl SourceFormat {
    /// Returns a compact lowercase label (`"compiled"`, `"toml"`, `"tablet"`).
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::Compiled => "compiled",
            Self::Toml => "toml",
            Self::Tablet => "tablet",
        }
    }
}

/// Spatial region within a source artifact where a record originated.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceZone {
    /// Whole-file span or compiled constant source.
    WholeFile = 0,
    /// TOML `[section]` or `[[array]]` table span.
    TomlSection = 1,
    /// `.tablet` Inner Court columns `2..=76` only.
    TabletInner = 2,
    /// Combined `.tablet` Inner Court (`2..=76`) plus Outer Gutter (`78..=99`).
    TabletInnerAndGutter = 3,
}

impl SourceZone {
    /// Returns a compact ASCII descriptor for playtest and audit reports.
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::WholeFile => "file",
            Self::TomlSection => "section",
            Self::TabletInner => "inner",
            Self::TabletInnerAndGutter => "inner+gutter",
        }
    }
}

/// Fixed zero-heap coordinate pinning *where* a decoded record came from.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceOrigin {
    /// Source file representation (`Compiled`, `Toml`, `Tablet`).
    pub format: SourceFormat,
    /// Spatial zone within that format (`TomlSection`, `TabletInner`, etc.).
    pub zone: SourceZone,
    /// `1..=5` structural block number inside `.tablet` vaults (`0` for TOML).
    pub block: u8,
    /// Major chamber coordinate in `ROOM X.Y` (`0` for TOML).
    pub room_major: u8,
    /// Minor chamber coordinate in `ROOM X.Y` (`0` for TOML).
    pub room_minor: u8,
    /// First 1-based source line number (`0` when unset/compiled).
    pub line_start: u16,
    /// Last 1-based source line number (`0` when unset/compiled).
    pub line_end: u16,
}

impl SourceOrigin {
    /// Constructs an empty zeroed origin stamped with `format`.
    pub const fn empty(format: SourceFormat) -> Self {
        Self {
            format,
            zone: SourceZone::WholeFile,
            block: 0,
            room_major: 0,
            room_minor: 0,
            line_start: 0,
            line_end: 0,
        }
    }

    /// Constructs a compile-time constant provenance tag.
    pub const fn compiled() -> Self {
        Self::empty(SourceFormat::Compiled)
    }

    /// Constructs a TOML section line span (`line_start..=line_end`).
    pub const fn toml_span(start: usize, end: usize) -> Self {
        Self {
            format: SourceFormat::Toml,
            zone: SourceZone::TomlSection,
            block: 0,
            room_major: 0,
            room_minor: 0,
            line_start: clamp_u16(start),
            line_end: clamp_u16(end),
        }
    }

    /// Constructs a `.tablet` chamber line provenance coordinate.
    pub const fn tablet_row(
        zone: SourceZone,
        block: u8,
        room_major: u8,
        room_minor: u8,
        line_no: usize,
    ) -> Self {
        let clamped = clamp_u16(line_no);
        Self {
            format: SourceFormat::Tablet,
            zone,
            block,
            room_major,
            room_minor,
            line_start: clamped,
            line_end: clamped,
        }
    }

    /// Widens `line_start..=line_end` incrementally as grouped rows are parsed.
    pub fn record_line(&mut self, line_no: usize) {
        let l = clamp_u16(line_no);
        if self.line_start == 0 || l < self.line_start {
            self.line_start = l;
        }
        if l > self.line_end {
            self.line_end = l;
        }
    }
}

/// Saturating `usize -> u16` line counter helper (`no_std`-safe).
pub const fn clamp_u16(v: usize) -> u16 {
    if v > u16::MAX as usize {
        u16::MAX
    } else {
        v as u16
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pure no_std ASCII Validation, Radix Parsers, TOML & Tablet Collider Helpers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: 7-Bit Printable ASCII & Whitespace Primitives
// -----------------------------------------------------------------------------

/// Validates that raw bytes contain only 7-bit printable ASCII, `\n`, `\r`, `\t`.
///
/// # Errors
/// Returns [`ScanError::NonAscii`] carrying the 1-based line of the first fault.
pub fn validate_ascii(raw: &[u8]) -> Result<&str, ScanError> {
    let mut line = 1usize;
    for &b in raw {
        if b == b'\n' {
            line += 1;
            continue;
        }
        if b != b'\r' && b != b'\t' && !(0x20..=0x7E).contains(&b) {
            return Err(ScanError::NonAscii(line));
        }
    }
    str::from_utf8(raw).map_err(|_| ScanError::NonAscii(1))
}

/// Strips a single trailing `\r` from CRLF line endings without allocating.
pub fn strip_cr(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}

/// Trims leading and trailing ASCII spaces and tabs cleanly in `core`.
pub fn trim_ascii(s: &str) -> &str {
    s.trim_matches(|c: char| c == ' ' || c == '\t' || c == '\r')
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Deterministic Radix & Boolean Parsers (`core`-Only)
// -----------------------------------------------------------------------------

/// Parses an unsigned decimal `u8` (`0..=255`).
///
/// # Errors
/// Returns [`ScanError::InvalidNumber`] when empty, non-digit, or overflowing.
pub fn parse_u8_dec(s: &str, line: usize) -> Result<u8, ScanError> {
    let v = parse_u16_dec(s, line)?;
    u8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))
}

/// Parses an unsigned decimal `u16`.
///
/// # Errors
/// Returns [`ScanError::InvalidNumber`] when empty, non-digit, or overflowing.
pub fn parse_u16_dec(s: &str, line: usize) -> Result<u16, ScanError> {
    let t = trim_ascii(s);
    if t.is_empty() {
        return Err(ScanError::InvalidNumber(line));
    }
    let mut acc: u32 = 0;
    for &b in t.as_bytes() {
        if !b.is_ascii_digit() {
            return Err(ScanError::InvalidNumber(line));
        }
        acc = acc
            .checked_mul(10)
            .and_then(|v| v.checked_add(u32::from(b - b'0')))
            .ok_or(ScanError::InvalidNumber(line))?;
        if acc > u32::from(u16::MAX) {
            return Err(ScanError::InvalidNumber(line));
        }
    }
    Ok(acc as u16)
}

/// Parses a signed decimal `i16` accepting optional leading `+` or `-`.
///
/// # Errors
/// Returns [`ScanError::InvalidNumber`] when empty, malformed, or out of range.
pub fn parse_i16_dec(s: &str, line: usize) -> Result<i16, ScanError> {
    let t = trim_ascii(s);
    if t.is_empty() {
        return Err(ScanError::InvalidNumber(line));
    }
    let (neg, digits) = if let Some(rest) = t.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = t.strip_prefix('+') {
        (false, rest)
    } else {
        (false, t)
    };
    if digits.is_empty() {
        return Err(ScanError::InvalidNumber(line));
    }
    let mut acc: i32 = 0;
    for &b in digits.as_bytes() {
        if !b.is_ascii_digit() {
            return Err(ScanError::InvalidNumber(line));
        }
        acc = acc
            .checked_mul(10)
            .and_then(|v| v.checked_add(i32::from(b - b'0')))
            .ok_or(ScanError::InvalidNumber(line))?;
        if acc > 32_768 {
            return Err(ScanError::InvalidNumber(line));
        }
    }
    let signed = if neg { -acc } else { acc };
    i16::try_from(signed).map_err(|_| ScanError::InvalidNumber(line))
}

/// Parses a signed decimal `i8` accepting optional leading `+` or `-`.
///
/// # Errors
/// Returns [`ScanError::InvalidNumber`] when malformed or outside `i8`.
pub fn parse_i8_dec(s: &str, line: usize) -> Result<i8, ScanError> {
    let v = parse_i16_dec(s, line)?;
    i8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))
}

/// Parses a `0xNN` / `0XNN` two-digit (or one-digit) hexadecimal byte (`u8`).
///
/// # Errors
/// Returns [`ScanError::InvalidHex`] on missing prefix, bad hex digit, or >2 digits.
pub fn parse_u8_hex(s: &str, line: usize) -> Result<u8, ScanError> {
    let t = trim_ascii(s);
    let body = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .ok_or(ScanError::InvalidHex(line))?;
    if body.is_empty() || body.len() > 2 {
        return Err(ScanError::InvalidHex(line));
    }
    let mut val: u8 = 0;
    for &b in body.as_bytes() {
        let nib = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return Err(ScanError::InvalidHex(line)),
        };
        val = (val << 4) | nib;
    }
    Ok(val)
}

/// Parses strict lowercase ASCII boolean literals `"true"` or `"false"`.
///
/// # Errors
/// Returns [`ScanError::InvalidBool`] for any other token.
pub fn parse_bool_ascii(s: &str, line: usize) -> Result<bool, ScanError> {
    match trim_ascii(s) {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ScanError::InvalidBool(line)),
    }
}

/// Parses an integer pair formatted as `A..B` (for example `243..255` or `0..242`).
///
/// # Errors
/// Returns [`ScanError::InvalidField`] or [`ScanError::InvalidNumber`] if malformed.
pub fn parse_u8_range(s: &str, line: usize) -> Result<(u8, u8), ScanError> {
    let t = trim_ascii(s);
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line))?;
    Ok((parse_u8_dec(left, line)?, parse_u8_dec(right, line)?))
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Lightweight Quote-Aware TOML Line Helpers
// -----------------------------------------------------------------------------

/// Removes trailing `#` comments while ignoring `#` inside double quotes.
pub fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if b == b'\\' && in_quotes {
            escaped = true;
            continue;
        }
        if b == b'"' {
            in_quotes = !in_quotes;
            continue;
        }
        if b == b'#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

/// Splits a trimmed TOML assignment `key = value` into `(key, value)`.
pub fn parse_toml_kv(line: &str) -> Option<(&str, &str)> {
    let clean = trim_ascii(strip_toml_comment(line));
    if clean.is_empty() || clean.starts_with('[') {
        return None;
    }
    let (k, v) = clean.split_once('=')?;
    let key = trim_ascii(k);
    let val = trim_ascii(v);
    if key.is_empty() {
        return None;
    }
    Some((key, val))
}

/// Unquotes a single-line double-quoted TOML string value (`"..."`).
pub fn unquote_toml_str(v: &str) -> Option<&str> {
    let t = trim_ascii(v);
    t.strip_prefix('"')?.strip_suffix('"')
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Geometric `.tablet` Line Collider & Row Extractors
// -----------------------------------------------------------------------------

/// Validates a `140`-col Sovereign or `100`-col legacy `.tablet` vault line.
///
/// Outer cap rows (`+===...===+`) and block divider rows (`+===...+===+`) return
/// `Ok(None)`. Body rows return `Ok(Some(TabletRow))` slicing Inner Court and
/// Outer Gutter cleanly.
///
/// # Errors
/// Returns `ExecutableViolation` for `#!` on line 1, `WallFracture` if byte
/// width or outer walls break, or `PillarFracture` if the central pillar shifts.
pub fn validate_tablet_line(
    line: &str,
    line_no: usize,
) -> Result<Option<TabletRow<'_>>, ScanError> {
    let b = line.as_bytes();
    if line_no == 1 && b.starts_with(b"#!") {
        return Err(ScanError::ExecutableViolation(line_no));
    }
    if b.len() == TABLET_VAULT_COLS {
        if b[0] == b'+' && b[TABLET_VAULT_COLS - 1] == b'+' {
            let p = TABLET_PILLAR_IDX;
            let is_cap = b[1..TABLET_VAULT_COLS - 1].iter().all(|&c| c == b'=');
            let is_div = b[p] == b'+'
                && b[1..p].iter().all(|&c| c == b'=')
                && b[p + 1..TABLET_VAULT_COLS - 1].iter().all(|&c| c == b'=');
            if !is_cap && !is_div {
                return Err(ScanError::PillarFracture(line_no));
            }
            return Ok(None);
        }
        if b[0] != b'|'
            || b[1] != b'|'
            || b[TABLET_VAULT_COLS - 2] != b'|'
            || b[TABLET_VAULT_COLS - 1] != b'|'
        {
            return Err(ScanError::WallFracture(line_no));
        }
        if b[TABLET_PILLAR_IDX] != b'|' || b[TABLET_PILLAR_IDX + 1] != b'|' {
            return Err(ScanError::PillarFracture(line_no));
        }
        return Ok(Some(TabletRow {
            line_no,
            inner: &line[2..TABLET_PILLAR_IDX],
            gutter: &line[TABLET_PILLAR_IDX + 2..TABLET_VAULT_COLS - 2],
        }));
    }
    if b.len() == TABLET_LEGACY_COLS {
        let p = TABLET_LEGACY_PILLAR_IDX;
        if b[0] == b'+' && b[TABLET_LEGACY_COLS - 1] == b'+' {
            let is_cap = b[1..TABLET_LEGACY_COLS - 1].iter().all(|&c| c == b'=');
            let is_div = b[p] == b'+'
                && b[1..p].iter().all(|&c| c == b'=')
                && b[p + 1..TABLET_LEGACY_COLS - 1].iter().all(|&c| c == b'=');
            if !is_cap && !is_div {
                return Err(ScanError::PillarFracture(line_no));
            }
            return Ok(None);
        }
        if b[0] != b'|' || b[TABLET_LEGACY_COLS - 1] != b'|' {
            return Err(ScanError::WallFracture(line_no));
        }
        if b[p] != b'|' {
            return Err(ScanError::PillarFracture(line_no));
        }
        return Ok(Some(TabletRow {
            line_no,
            inner: &line[1..p],
            gutter: &line[p + 1..TABLET_LEGACY_COLS - 1],
        }));
    }
    Err(ScanError::WallFracture(line_no))
}

/// Splits a framed `.tablet` Inner Court table row into exactly `K` trimmed cells.
///
/// Expects `inner` (cols `2..=76`) trimmed to begin and end with `'|'` (the room
/// walls at col `3` and col `75`) and contain exactly `K` non-empty pipe cells.
pub fn split_pipes<const K: usize>(inner: &str) -> Option<[&str; K]> {
    let trimmed = trim_ascii(inner);
    let body = trimmed.strip_prefix('|')?.strip_suffix('|')?;
    let mut cells = [""; K];
    let mut idx = 0usize;
    for part in body.split('|') {
        if idx >= K {
            return None;
        }
        cells[idx] = trim_ascii(part);
        idx += 1;
    }
    if idx != K {
        return None;
    }
    Some(cells)
}

/// Extracts the inner text inside the first `[ ... ]` tag of the Outer Gutter.
pub fn extract_gutter_bracket(gutter: &str) -> Option<&str> {
    let start = gutter.find('[')?;
    let rest = &gutter[start + 1..];
    let end = rest.find(']')?;
    Some(trim_ascii(&rest[..end]))
}

/// Parses `BLOCK N:` monotonic block index (`1..=5`) from a block header row.
pub fn parse_block_marker(inner: &str) -> Option<u8> {
    let t = trim_ascii(inner);
    let rest = t.strip_prefix("BLOCK ")?;
    let digit = *rest.as_bytes().first()?;
    if !digit.is_ascii_digit() {
        return None;
    }
    let num = digit - b'0';
    if rest.as_bytes().get(1) == Some(&b':') && (1..=5).contains(&num) {
        Some(num)
    } else {
        None
    }
}

/// Parses `ROOM X.Y:` chamber coordinate `(major, minor)` from Sovereign or legacy headers.
pub fn parse_room_marker(inner: &str) -> Option<(u8, u8)> {
    let t = trim_ascii(inner);
    let after_prefix = t
        .strip_prefix('|')
        .or_else(|| t.strip_prefix("+---["))
        .or_else(|| t.strip_prefix("+ - ["))?;
    let body = trim_ascii(after_prefix);
    let rest = body.strip_prefix("ROOM ")?;
    let b = rest.as_bytes();
    if b.len() >= 4
        && b[0].is_ascii_digit()
        && b[1] == b'.'
        && b[2].is_ascii_digit()
        && b[3] == b':'
    {
        Some((b[0] - b'0', b[2] - b'0'))
    } else {
        None
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes fast `O(1)` pure `core` sanity checks on radix, fixed strings, and walls.
///
/// # Errors
/// Returns a static diagnostic string if fixed string truncation, radix decoding,
/// or 140/100-col vault collider enforcement drifts.
pub fn scan_self_audit() -> Result<(), &'static str> {
    let fs = FixedStr::<8>::from_str_trunc("OMNI_OK");
    if fs.as_str() != "OMNI_OK" || parse_u8_hex("0xFF", 1) != Ok(255) {
        return Err("scan self-audit failed: FixedStr or hex parser drifted");
    }
    if parse_i8_dec("-13", 1) != Ok(-13) || parse_i8_dec("+13", 1) != Ok(13) {
        return Err("scan self-audit failed: signed tribble parser drifted");
    }
    let mut cap140 = [b'='; 140];
    cap140[0] = b'+';
    cap140[139] = b'+';
    let s140 = core::str::from_utf8(&cap140).unwrap_or("");
    if validate_tablet_line(s140, 1) != Ok(None) {
        return Err("scan self-audit failed: valid 140-col cap rejected");
    }
    let mut cap100 = [b'='; 100];
    cap100[0] = b'+';
    cap100[99] = b'+';
    let s100 = core::str::from_utf8(&cap100).unwrap_or("");
    if validate_tablet_line(s100, 1) != Ok(None) {
        return Err("scan self-audit failed: valid 100-col legacy cap rejected");
    }
    if validate_tablet_line(&s100[..99], 1) != Err(ScanError::WallFracture(1)) {
        return Err("scan self-audit failed: 99-col wall fracture escaped");
    }
    if ScanError::WallFracture(1).trap_sentinel() != TRAP_SENTINEL_BOUNDS
        || ScanError::ExecutableViolation(1).trap_sentinel() != TRAP_SENTINEL_HALT
    {
        return Err("scan self-audit failed: trap sentinel mapping drifted");
    }
    let origin = SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 3, 3, 1, 69);
    if origin.format != SourceFormat::Tablet || origin.block != 3 || origin.line_start != 69 {
        return Err("scan self-audit failed: SourceOrigin coordinate mismatch");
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
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scan_sec1_always_pass_nominal_parsers_and_tablet_row() {
        assert_eq!(parse_u8_dec("243", 1), Ok(243));
        assert_eq!(parse_u8_hex("0xF3", 1), Ok(243));
        assert_eq!(parse_i8_dec("+4", 1), Ok(4));
        assert_eq!(parse_i8_dec("-8", 1), Ok(-8));
        assert_eq!(parse_bool_ascii("true", 1), Ok(true));
        assert_eq!(parse_u8_range("243..255", 1), Ok((243, 255)));

        let inner = " | 243 | 0xF3 | HALT               | OMNI_SENTINEL_HALT          | false | ";
        let gutter = " [NULL:HALT]          ";
        let mut buf = [b' '; 100];
        buf[0] = b'|';
        buf[1..76].copy_from_slice(inner.as_bytes());
        buf[76] = b'|';
        buf[77..99].copy_from_slice(gutter.as_bytes());
        buf[99] = b'|';
        let line = core::str::from_utf8(&buf).unwrap();
        let row = validate_tablet_line(line, 10).unwrap().unwrap();
        let cells: [&str; 5] = split_pipes(row.inner).unwrap();
        assert_eq!(cells, ["243", "0xF3", "HALT", "OMNI_SENTINEL_HALT", "false"]);
        assert_eq!(extract_gutter_bracket(row.gutter), Some("NULL:HALT"));
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scan_sec2_never_fail_rejects_non_ascii_shebang_and_pillar_shift() {
        assert_eq!(
            validate_ascii(b"ok\n\xFFbad\n"),
            Err(ScanError::NonAscii(2))
        );
        let mut shebang = [b' '; 100];
        shebang[0] = b'#';
        shebang[1] = b'!';
        assert_eq!(
            validate_tablet_line(core::str::from_utf8(&shebang).unwrap(), 1),
            Err(ScanError::ExecutableViolation(1))
        );

        let mut bad_pillar = [b' '; 100];
        bad_pillar[0] = b'|';
        bad_pillar[75] = b'|';
        bad_pillar[99] = b'|';
        assert_eq!(
            validate_tablet_line(core::str::from_utf8(&bad_pillar).unwrap(), 5),
            Err(ScanError::PillarFracture(5))
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Boundaries & TOML Comment Preservation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scan_sec3_invariants_quote_aware_toml_and_bounds() {
        assert_eq!(
            parse_toml_kv("label = \"keep # hash\" # drop trailing"),
            Some(("label", "\"keep # hash\""))
        );
        assert_eq!(
            unquote_toml_str("\"keep # hash\""),
            Some("keep # hash")
        );
        assert_eq!(parse_u8_dec("256", 3), Err(ScanError::InvalidNumber(3)));
        assert_eq!(parse_i8_dec("128", 4), Err(ScanError::InvalidNumber(4)));
        assert_eq!(
            FixedStr::<4>::from_checked_str("too_long", 7),
            Err(ScanError::InvalidField(7))
        );
        assert_eq!(SourceFormat::Toml.as_tag(), "toml");
        assert_eq!(SourceZone::TabletInnerAndGutter.as_tag(), "inner+gutter");
        let mut span = SourceOrigin::toml_span(120, 120);
        span.record_line(129);
        assert_eq!(span.line_start, 120);
        assert_eq!(span.line_end, 129);
        assert!(core::mem::size_of::<SourceOrigin>() <= 12);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Module Self-Audit & Readiness Probe)
    // -------------------------------------------------------------------------

    #[test]
    fn test_scan_sec4_emergence_self_audit_and_readiness() {
        assert!(scan_self_audit().is_ok());
        assert!(is_scan_ready());
        assert_eq!(scan_status(), "READY");
        assert_eq!(SCAN_MODULE_ID, "omnicode.track0.bedrock.scan");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Scanner Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the bedrock scanner passes [`scan_self_audit`].
pub fn is_scan_ready() -> bool {
    scan_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock preflight telemetry.
pub fn scan_status() -> &'static str {
    if is_scan_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Bedrock Scanner Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 bedrock zero-heap scanner module.
pub const SCAN_MODULE_ID: &str = "omnicode.track0.bedrock.scan";
