// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Leaf 1 ASCII, Line & Bounded Radix Decoders (Rust)   | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/scan/parse.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.scan.parse                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 1 (ASCII Span, Line Cursor & Overflow-Checked Radix Decoders)    | || [M.2] LAYER     ||
// || | @archetype     operational | freestanding_decoders                                                              | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Own ASCII Validation, Trim, Leading Token, Radix Decoders, Bool & Range Parsers                  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 2B Leaf 1)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(N) non-allocating ASCII scans & checked decimal/hex/bool/range decoders                        | || [M.5] SCALE     ||
// || | @seams         in: scan/types.rs | out: scan/{vault,mod}.rs, readers/{sent,reg}.rs, scan/parse.h                | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly 7-bit ASCII (0x20..=0x7E plus CR/LF/TAB); binary bytes fail fast with line number.   | || [M.6] INVAR 2   ||
// || |                3. Checked arithmetic & explicit hex nibble caps reject wrap-around and oversized 0x00FF tokens. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 11:3                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And shall make him of quick understanding in the fear of the LORD: and he shall not judge after the"       : || [Z:-1] ANCHOR   ||
// ||   :   "sight of his eyes, neither reprove after the hearing of his ears:" [C73.148[0+000]]                        : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Proverbs 11:5                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The righteousness of the blameless will direct his way, but the wicked shall fall by his own wickedness."  : || [Z:-1] LIGHT    ||
// ||   :   [C68.169[+--+0]]                                                                                            : || [Z:-1] LIGHT+   ||
// ||   : @principle     Validate 7-bit ASCII bytes, signed bounds, and nibble widths before decoding any token         : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:09a2f30eb0ac0b2e42a6a667:dbae6734e30ae1decfb4e041de0f25324327301abeb2d7c7      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Cleans raw text lines and turns plain digits, hex bytes, and true/false flags into   : || [Z:-1] HUMAN    ||
// ||   :     checked values without guessing or overflowing.                                                           : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 1 owning validate_ascii, strip_cr, trim_ascii,   : || [Z:-1] ENGINE   ||
// ||   :     leading_token, hex_nibble & 11 checked decimal/hex/bool/range decoders atop scan/types.rs.                : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | ASCII Limits & Leaf 0 Intake                       || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 ASCII Bounds | O.3 Parse Result | O.4 OMIT | O.5 Model | O.6 Intake Posture        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Leaf 0 Imports | Z=0 MACHINE SURFACE ]------------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2B Leaf 1 pure `core` ASCII validator, trim helpers, and checked radix decoders. */                        // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Mirrors `include/bedrock/scan/parse.h` cleanly atop [`crate::scan::types::ScanError`]. */                        // | || [O.1] DOC_2     ||
use crate::scan::types::ScanError;                                                                                   // | || [O.1] USE_ERR   ||
use core::str;                                                                                                       // | || [O.1] USE_STR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Printable 7-Bit ASCII & Unsigned Cap Constants | Z=0 BOUNDS ]------------------------------------------+ || [O.2] Z=0 BOX   ||
/** Lowest printable 7-bit ASCII byte outside CR/LF/TAB (`0x20`). */                                                 // | || [O.2] DOC_AMIN  ||
pub const SCAN_ASCII_MIN: u8 = 0x20;                                                                                 // | || [O.2] ASCII_MN  ||
/** Highest printable 7-bit ASCII byte (`0x7E`, excluding DEL `0x7F`). */                                            // | || [O.2] DOC_AMAX  ||
pub const SCAN_ASCII_MAX: u8 = 0x7E;                                                                                 // | || [O.2] ASCII_MX  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Leaf 1 Checked Decode Result Alias Over `ScanError` | Z=0 STRUCTURES ]---------------------------------+ || [O.3] Z=0 BOX   ||
/** Checked pure-`core` result alias returned by Leaf 1 ASCII and radix token decoders. */                           // | || [O.3] DOC_RES   ||
pub type ScanParseResult<T> = Result<T, ScanError>;                                                                  // | || [O.3] TYP_RES   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Trap Enums, Origin & DataIdentity Owned by Leaf 0 | Z=0 OMITTED ]----------------------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: ScanError, SourceOrigin & DataIdentity live cleanly in scan/types.rs without Leaf 1 duplication.          | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms every character check and number converter rejects junk before decoding.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 1 above scan/types.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : ASCII bounds pinned cleanly over ScanError; yielding to Block 3 slice & radix decoders.                       : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | ASCII, Line & Bounded Radix Decoders     | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] ASCII & Line Helpers | [B.2] Radix/Bool/Range Decoders | WHY & @body_contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Leaf 1 Operational Cogs | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   ASCII & Slice Primitives : `validate_ascii`, `strip_cr`, `trim_ascii`, `leading_token`.      | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Radix, Bool & Ranges     : `hex_nibble`, `u8..u64`, `i8..i16`, `hex`, `parse_bool/range`.    | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] 7-Bit ASCII Validation, CRLF Strip & Slice Trimming | Z=0 COGS ]------------------------------+ || [B.1] Z=0 BOX   ||
/** Validates that `raw` contains strictly 7-bit printable ASCII plus `\n`, `\r`, `\t`. */                           // | || [B.1] DOC_VA1   ||
/** */                                                                                                               // | || [B.1] DOC_VA2   ||
/** # Errors */                                                                                                      // | || [B.1] DOC_VAE   ||
/** Returns [`ScanError::NonAscii`] carrying the 1-based line number of the first bad byte. */                       // | || [B.1] DOC_VA3   ||
/** */                                                                                                               // | || [B.1] DOC_VA4   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_VAEX  ||
/** ``` */                                                                                                           // | || [B.1] DOC_VA5   ||
/** use omnicode_track0::scan::{ScanError, validate_ascii}; */                                                       // | || [B.1] DOC_VA6   ||
/** assert_eq!(validate_ascii(b"line1\nline2"), Ok("line1\nline2")); */                                              // | || [B.1] DOC_VA7   ||
/** assert_eq!(validate_ascii(b"ok\n\xFF"), Err(ScanError::NonAscii(2))); */                                         // | || [B.1] DOC_VA8   ||
/** ``` */                                                                                                           // | || [B.1] DOC_VA9   ||
pub fn validate_ascii(raw: &[u8]) -> Result<&str, ScanError> {                                                       // | || [B.1] FN_VA     ||
    let mut line = 1usize;                                                                                           // | || [B.1] VA_LN     ||
    for &b in raw {                                                                                                  // | || [B.1] VA_LP     ||
        if b == b'\n' { line += 1; continue; }                                                                       // | || [B.1] VA_NL     ||
        if b != b'\r' && b != b'\t' && !(SCAN_ASCII_MIN..=SCAN_ASCII_MAX).contains(&b) {                             // | || [B.1] VA_CHK    ||
            return Err(ScanError::NonAscii(line));                                                                   // | || [B.1] VA_ERR    ||
        }                                                                                                            // | || [B.1] VA_ECHK   ||
    }                                                                                                                // | || [B.1] VA_ELP    ||
    // Every byte is already 7-bit ASCII; safe `from_utf8` preserves `zero_unsafe=true` at O(N).                     // | || [B.1] VA_CMT    ||
    str::from_utf8(raw).map_err(|_| ScanError::NonAscii(1))                                                          // | || [B.1] VA_RET    ||
}                                                                                                                    // | || [B.1] VA_END    ||
/** Strips a single trailing `\r` from CRLF line endings without allocating. */                                      // | || [B.1] DOC_CR1   ||
/** */                                                                                                               // | || [B.1] DOC_CR2   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_CR3   ||
/** ``` */                                                                                                           // | || [B.1] DOC_CR4   ||
/** assert_eq!(omnicode_track0::scan::strip_cr("hello\r"), "hello"); */                                              // | || [B.1] DOC_CR5   ||
/** ``` */                                                                                                           // | || [B.1] DOC_CR6   ||
#[inline]                                                                                                            // | || [B.1] CR_IN     ||
#[must_use]                                                                                                          // | || [B.1] CR_MU     ||
pub fn strip_cr(line: &str) -> &str { line.strip_suffix('\r').unwrap_or(line) }                                      // | || [B.1] FN_CR     ||
/** Trims leading and trailing ASCII spaces, tabs, and `\r` in pure `core` byte indexing. */                         // | || [B.1] DOC_TRM1  ||
/** */                                                                                                               // | || [B.1] DOC_TRM2  ||
/** # Examples */                                                                                                    // | || [B.1] DOC_TRM3  ||
/** ``` */                                                                                                           // | || [B.1] DOC_TRM4  ||
/** assert_eq!(omnicode_track0::scan::trim_ascii(" \tOMNI\r "), "OMNI"); */                                          // | || [B.1] DOC_TRM5  ||
/** ``` */                                                                                                           // | || [B.1] DOC_TRM6  ||
#[inline]                                                                                                            // | || [B.1] TRM_IN    ||
#[must_use]                                                                                                          // | || [B.1] TRM_MU    ||
pub fn trim_ascii(s: &str) -> &str {                                                                                 // | || [B.1] FN_TRM    ||
    // Skipping strictly < 0x80 whitespace keeps `start..end` on UTF-8 char bounds.                                  // | || [B.1] TRM_CMT   ||
    let b = s.as_bytes();                                                                                            // | || [B.1] TRM_B     ||
    let mut start = 0usize;                                                                                          // | || [B.1] TRM_S     ||
    let mut end = b.len();                                                                                           // | || [B.1] TRM_E     ||
    while start < end && matches!(b[start], b' ' | b'\t' | b'\r') { start += 1; }                                    // | || [B.1] TRM_L1    ||
    while end > start && matches!(b[end - 1], b' ' | b'\t' | b'\r') { end -= 1; }                                    // | || [B.1] TRM_L2    ||
    &s[start..end]                                                                                                   // | || [B.1] TRM_RET   ||
}                                                                                                                    // | || [B.1] TRM_END   ||
/** Extracts the first non-whitespace token before any space, tab, `'('`, or `'|'`. */                               // | || [B.1] DOC_LT1   ||
/** */                                                                                                               // | || [B.1] DOC_LT2   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_LT3   ||
/** ``` */                                                                                                           // | || [B.1] DOC_LT4   ||
/** assert_eq!(omnicode_track0::scan::leading_token("  0 (passive) "), "0"); */                                      // | || [B.1] DOC_LT5   ||
/** ``` */                                                                                                           // | || [B.1] DOC_LT6   ||
#[inline]                                                                                                            // | || [B.1] LT_IN     ||
#[must_use]                                                                                                          // | || [B.1] LT_MU     ||
pub fn leading_token(s: &str) -> &str {                                                                              // | || [B.1] FN_LT     ||
    let t = trim_ascii(s);                                                                                           // | || [B.1] LT_T      ||
    match t.find([' ', '\t', '(', '|']) {                                                                            // | || [B.1] LT_F      ||
        Some(i) => trim_ascii(&t[..i]),                                                                              // | || [B.1] LT_S      ||
        None => t,                                                                                                   // | || [B.1] LT_N      ||
    }                                                                                                                // | || [B.1] LT_M      ||
}                                                                                                                    // | || [B.1] LT_END    ||
/** Splits `s` into exactly two ASCII-whitespace tokens, rejecting missing or extra tokens. */                       // | || [B.1] DOC_ST1   ||
/** */                                                                                                               // | || [B.1] DOC_ST2   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_ST3   ||
/** ``` */                                                                                                           // | || [B.1] DOC_ST4   ||
/** assert_eq!(omnicode_track0::scan::split_two_tokens("X+4 value"), Some(("X+4", "value"))); */                     // | || [B.1] DOC_ST5   ||
/** assert_eq!(omnicode_track0::scan::split_two_tokens("X+4"), None); */                                             // | || [B.1] DOC_ST6   ||
/** ``` */                                                                                                           // | || [B.1] DOC_ST7   ||
#[must_use]                                                                                                          // | || [B.1] ST_MU     ||
pub fn split_two_tokens(s: &str) -> Option<(&str, &str)> {                                                           // | || [B.1] FN_ST     ||
    let mut parts = trim_ascii(s).split_ascii_whitespace();                                                          // | || [B.1] ST_P      ||
    let first = parts.next()?;                                                                                       // | || [B.1] ST_F      ||
    let second = parts.next()?;                                                                                      // | || [B.1] ST_S      ||
    if parts.next().is_some() { return None; }                                                                       // | || [B.1] ST_EX     ||
    Some((first, second))                                                                                            // | || [B.1] ST_OK     ||
}                                                                                                                    // | || [B.1] ST_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} Overflow-Checked Decimal, Hex, Bool & Range Decoders | Z=0 COGS ]-----------------------------+ || [B.2] Z=0 BOX   ||
/** Decodes one ASCII hexadecimal nibble (`0..9`, `a..f`, `A..F`) into `0..=15`. */                                  // | || [B.2] DOC_HN1   ||
/** */                                                                                                               // | || [B.2] DOC_HN2   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_HN3   ||
/** ``` */                                                                                                           // | || [B.2] DOC_HN4   ||
/** use omnicode_track0::scan::hex_nibble; */                                                                        // | || [B.2] DOC_HN5   ||
/** assert_eq!((hex_nibble(b'f'), hex_nibble(b'G')), (Some(15), None)); */                                           // | || [B.2] DOC_HN6   ||
/** ``` */                                                                                                           // | || [B.2] DOC_HN7   ||
#[inline]                                                                                                            // | || [B.2] HN_IN     ||
#[must_use]                                                                                                          // | || [B.2] HN_MU     ||
pub const fn hex_nibble(b: u8) -> Option<u8> {                                                                       // | || [B.2] FN_HN     ||
    match b {                                                                                                        // | || [B.2] HN_M      ||
        b'0'..=b'9' => Some(b - b'0'),                                                                               // | || [B.2] HN_0      ||
        b'a'..=b'f' => Some(b - b'a' + 10),                                                                          // | || [B.2] HN_A      ||
        b'A'..=b'F' => Some(b - b'A' + 10),                                                                          // | || [B.2] HN_U      ||
        _ => None,                                                                                                   // | || [B.2] HN_N      ||
    }                                                                                                                // | || [B.2] HN_E      ||
}                                                                                                                    // | || [B.2] HN_END    ||
// Shared raw digit accumulator: avoids trimming so signed callers still reject `"- 5"`.                             // | || [B.2] PD_CMT    ||
fn parse_digits_u64(digits: &str, line: usize) -> Result<u64, ScanError> {                                           // | || [B.2] FN_PD     ||
    if digits.is_empty() { return Err(ScanError::InvalidNumber(line)); }                                             // | || [B.2] PD_EMP    ||
    let mut acc: u64 = 0;                                                                                            // | || [B.2] PD_ACC    ||
    for &b in digits.as_bytes() {                                                                                    // | || [B.2] PD_LP     ||
        if !b.is_ascii_digit() { return Err(ScanError::InvalidNumber(line)); }                                       // | || [B.2] PD_DIG    ||
        acc = acc                                                                                                    // | || [B.2] PD_MUL1   ||
            .checked_mul(10)                                                                                         // | || [B.2] PD_MUL2   ||
            .and_then(|v| v.checked_add(u64::from(b - b'0')))                                                        // | || [B.2] PD_ADD    ||
            .ok_or(ScanError::InvalidNumber(line))?;                                                                 // | || [B.2] PD_OVF    ||
    }                                                                                                                // | || [B.2] PD_ELP    ||
    Ok(acc)                                                                                                          // | || [B.2] PD_OK     ||
}                                                                                                                    // | || [B.2] PD_END    ||
/** Parses an overflow-checked unsigned 64-bit decimal integer after trimming whitespace. */                         // | || [B.2] DOC_U64A  ||
/** */                                                                                                               // | || [B.2] DOC_U64B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U64E  ||
/** Returns [`ScanError::InvalidNumber`] when empty, non-digit, or overflowing `u64::MAX`. */                        // | || [B.2] DOC_U64C  ||
/** */                                                                                                               // | || [B.2] DOC_U64D  ||
/** # Examples */                                                                                                    // | || [B.2] DOC_U64EX ||
/** ``` */                                                                                                           // | || [B.2] DOC_U64F  ||
/** assert_eq!(omnicode_track0::scan::parse_u64_dec(" 192000 ", 1), Ok(192_000)); */                                 // | || [B.2] DOC_U64G  ||
/** ``` */                                                                                                           // | || [B.2] DOC_U64H  ||
pub fn parse_u64_dec(s: &str, line: usize) -> Result<u64, ScanError> {                                               // | || [B.2] FN_U64    ||
    parse_digits_u64(trim_ascii(s), line)                                                                            // | || [B.2] U64_B     ||
}                                                                                                                    // | || [B.2] U64_END   ||
/** Parses an unsigned decimal `u32` (`0..=4294967295`). */                                                          // | || [B.2] DOC_U32A  ||
/** */                                                                                                               // | || [B.2] DOC_U32B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U32E  ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `u32::MAX`. */                                  // | || [B.2] DOC_U32C  ||
pub fn parse_u32_dec(s: &str, line: usize) -> Result<u32, ScanError> {                                               // | || [B.2] FN_U32    ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U32_V     ||
    u32::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                     // | || [B.2] U32_C     ||
}                                                                                                                    // | || [B.2] U32_END   ||
/** Parses an unsigned decimal `u16` (`0..=65535`). */                                                               // | || [B.2] DOC_U16A  ||
/** */                                                                                                               // | || [B.2] DOC_U16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U16E  ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `u16::MAX`. */                                  // | || [B.2] DOC_U16C  ||
pub fn parse_u16_dec(s: &str, line: usize) -> Result<u16, ScanError> {                                               // | || [B.2] FN_U16    ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U16_V     ||
    u16::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                     // | || [B.2] U16_C     ||
}                                                                                                                    // | || [B.2] U16_END   ||
/** Parses an unsigned decimal `u8` (`0..=255`). */                                                                  // | || [B.2] DOC_U8A   ||
/** */                                                                                                               // | || [B.2] DOC_U8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U8E   ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `u8::MAX`. */                                   // | || [B.2] DOC_U8C   ||
pub fn parse_u8_dec(s: &str, line: usize) -> Result<u8, ScanError> {                                                 // | || [B.2] FN_U8     ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U8_V      ||
    u8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                      // | || [B.2] U8_C      ||
}                                                                                                                    // | || [B.2] U8_END    ||
/** Parses a signed decimal `i16` (`-32768..=32767`) accepting optional `+` or `-`. */                               // | || [B.2] DOC_I16A  ||
/** */                                                                                                               // | || [B.2] DOC_I16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_I16E  ||
/** Returns [`ScanError::InvalidNumber`] when malformed or outside `i16`. */                                         // | || [B.2] DOC_I16C  ||
pub fn parse_i16_dec(s: &str, line: usize) -> Result<i16, ScanError> {                                               // | || [B.2] FN_I16    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] I16_T     ||
    let (neg, digits) = if let Some(rest) = t.strip_prefix('-') {                                                    // | || [B.2] I16_NEG   ||
        (true, rest)                                                                                                 // | || [B.2] I16_N1    ||
    } else if let Some(rest) = t.strip_prefix('+') {                                                                 // | || [B.2] I16_POS   ||
        (false, rest)                                                                                                // | || [B.2] I16_P1    ||
    } else {                                                                                                         // | || [B.2] I16_EL    ||
        (false, t)                                                                                                   // | || [B.2] I16_DF    ||
    };                                                                                                               // | || [B.2] I16_EM    ||
    let mag = parse_digits_u64(digits, line)?;                                                                       // | || [B.2] I16_MG    ||
    // Widen to i32 before negation so `i16::MIN` (`32768`) succeeds without overflow.                               // | || [B.2] I16_CMT   ||
    let limit = if neg { 32_768 } else { i16::MAX as u64 };                                                          // | || [B.2] I16_LM    ||
    if mag > limit { return Err(ScanError::InvalidNumber(line)); }                                                   // | || [B.2] I16_OVF   ||
    let signed = if neg { -(mag as i32) } else { mag as i32 };                                                       // | || [B.2] I16_SGN   ||
    i16::try_from(signed).map_err(|_| ScanError::InvalidNumber(line))                                                // | || [B.2] I16_RET   ||
}                                                                                                                    // | || [B.2] I16_END   ||
/** Parses a signed decimal `i8` (`-128..=127`) accepting optional `+` or `-`. */                                    // | || [B.2] DOC_I8A   ||
/** */                                                                                                               // | || [B.2] DOC_I8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_I8E   ||
/** Returns [`ScanError::InvalidNumber`] when malformed or outside `i8`. */                                          // | || [B.2] DOC_I8C   ||
pub fn parse_i8_dec(s: &str, line: usize) -> Result<i8, ScanError> {                                                 // | || [B.2] FN_I8     ||
    let v = parse_i16_dec(s, line)?;                                                                                 // | || [B.2] I8_V      ||
    i8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                      // | || [B.2] I8_C      ||
}                                                                                                                    // | || [B.2] I8_END    ||
// Enforces explicit nibble cap (`1..=max_nibbles`) to reject `0x00FF` for u8 cleanly.                               // | || [B.2] HX_CMT    ||
fn parse_hex_bounded(s: &str, max_nibbles: usize, line: usize) -> Result<u64, ScanError> {                           // | || [B.2] FN_HXB    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] HXB_T     ||
    let body = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X"))                                                 // | || [B.2] HXB_P1    ||
        .ok_or(ScanError::InvalidHex(line))?;                                                                        // | || [B.2] HXB_P2    ||
    if body.is_empty() || body.len() > max_nibbles { return Err(ScanError::InvalidHex(line)); }                      // | || [B.2] HXB_BND   ||
    let mut val: u64 = 0;                                                                                            // | || [B.2] HXB_VAL   ||
    for &b in body.as_bytes() {                                                                                      // | || [B.2] HXB_LP    ||
        let nib = hex_nibble(b).ok_or(ScanError::InvalidHex(line))?;                                                 // | || [B.2] HXB_NIB   ||
        val = (val << 4) | u64::from(nib);                                                                           // | || [B.2] HXB_ACC   ||
    }                                                                                                                // | || [B.2] HXB_ELP   ||
    Ok(val)                                                                                                          // | || [B.2] HXB_OK    ||
}                                                                                                                    // | || [B.2] HXB_END   ||
/** Parses a `0x`/`0X`-prefixed 64-bit hexadecimal integer (`1..=16` nibbles). */                                    // | || [B.2] DOC_H64A  ||
/** */                                                                                                               // | || [B.2] DOC_H64B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H64E  ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>16` digits. */                             // | || [B.2] DOC_H64C  ||
pub fn parse_u64_hex(s: &str, line: usize) -> Result<u64, ScanError> {                                               // | || [B.2] FN_H64    ||
    parse_hex_bounded(s, 16, line)                                                                                   // | || [B.2] H64_B     ||
}                                                                                                                    // | || [B.2] H64_END   ||
/** Parses a `0x`/`0X`-prefixed 16-bit hexadecimal word (`1..=4` nibbles). */                                        // | || [B.2] DOC_H16A  ||
/** */                                                                                                               // | || [B.2] DOC_H16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H16E  ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>4` digits. */                              // | || [B.2] DOC_H16C  ||
pub fn parse_u16_hex(s: &str, line: usize) -> Result<u16, ScanError> {                                               // | || [B.2] FN_H16    ||
    let v = parse_hex_bounded(s, 4, line)?;                                                                          // | || [B.2] H16_V     ||
    u16::try_from(v).map_err(|_| ScanError::InvalidHex(line))                                                        // | || [B.2] H16_C     ||
}                                                                                                                    // | || [B.2] H16_END   ||
/** Parses a `0x`/`0X`-prefixed 8-bit hexadecimal byte (`1..=2` nibbles, e.g. `0xF3`). */                            // | || [B.2] DOC_H8A   ||
/** */                                                                                                               // | || [B.2] DOC_H8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H8E   ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>2` digits. */                              // | || [B.2] DOC_H8C   ||
pub fn parse_u8_hex(s: &str, line: usize) -> Result<u8, ScanError> {                                                 // | || [B.2] FN_H8     ||
    let v = parse_hex_bounded(s, 2, line)?;                                                                          // | || [B.2] H8_V      ||
    u8::try_from(v).map_err(|_| ScanError::InvalidHex(line))                                                         // | || [B.2] H8_C      ||
}                                                                                                                    // | || [B.2] H8_END    ||
/** Parses strict lowercase ASCII boolean literals `"true"` or `"false"`. */                                         // | || [B.2] DOC_BLA   ||
/** */                                                                                                               // | || [B.2] DOC_BLB   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_BLE   ||
/** Returns [`ScanError::InvalidBool`] for any token other than `"true"` or `"false"`. */                            // | || [B.2] DOC_BLC   ||
pub fn parse_bool_ascii(s: &str, line: usize) -> Result<bool, ScanError> {                                           // | || [B.2] FN_BL     ||
    match trim_ascii(s) {                                                                                            // | || [B.2] BL_M      ||
        "true" => Ok(true),                                                                                          // | || [B.2] BL_T      ||
        "false" => Ok(false),                                                                                        // | || [B.2] BL_F      ||
        _ => Err(ScanError::InvalidBool(line)),                                                                      // | || [B.2] BL_E      ||
    }                                                                                                                // | || [B.2] BL_ME     ||
}                                                                                                                    // | || [B.2] BL_END    ||
/** Parses an inclusive `u8` band formatted as `A..B` (for example `243..255`). */                                   // | || [B.2] DOC_RNGA  ||
/** */                                                                                                               // | || [B.2] DOC_RNGB  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_RNGE  ||
/** Returns [`ScanError::InvalidField`] without `..`, or `InvalidNumber` on bad bounds. */                           // | || [B.2] DOC_RNGC  ||
pub fn parse_u8_range(s: &str, line: usize) -> Result<(u8, u8), ScanError> {                                         // | || [B.2] FN_RNG    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] RNG_T     ||
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line))?;                                    // | || [B.2] RNG_SP    ||
    Ok((parse_u8_dec(left, line)?, parse_u8_dec(right, line)?))                                                      // | || [B.2] RNG_RET   ||
}                                                                                                                    // | || [B.2] RNG_END   ||
/** Parses an inclusive signed `i8` range formatted as `A..B` (for example `-13..+13`). */                           // | || [B.2] DOC_I8RA  ||
/** */                                                                                                               // | || [B.2] DOC_I8RB  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_I8RE  ||
/** Returns [`ScanError::InvalidField`] without `..`, or `InvalidNumber` on bad bounds. */                           // | || [B.2] DOC_I8RC  ||
pub fn parse_i8_range(s: &str, line: usize) -> Result<(i8, i8), ScanError> {                                         // | || [B.2] FN_I8R    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] I8R_T     ||
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line))?;                                    // | || [B.2] I8R_SP    ||
    Ok((parse_i8_dec(left, line)?, parse_i8_dec(right, line)?))                                                      // | || [B.2] I8R_RET   ||
}                                                                                                                    // | || [B.2] I8R_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Turns plain ASCII spans into checked integers and flags with exact error line numbers. : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap, zero libc, checked arithmetic & explicit nibble width caps.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Static ASCII Pins, Self-Audit & 4-Section Unit Suite          | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] ASCII Ceiling Pins | [A.2] [VALIDATE] scan_parse_self_audit | [A.3] 4 DAR Unit Tests     :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Proves clean ASCII spans pass while DEL, negative sign spaces & wide hex fail safely.     :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Verification locks 2 ASCII pins; Validation checks scan_parse_self_audit & 4 DAR tests.   :    | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=checked Ok(T) | Throw=ScanError | Tripwire=ASCII/OVF/Nibble (+1/0/-1/NULL T4)       :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Printable 7-Bit ASCII Ceiling Pins | Z=0 PINS ]----------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(SCAN_ASCII_MIN == 0x20 && SCAN_ASCII_MAX == 0x7E);                                             // | || [A.1] PIN_ASC   ||
const _: () = assert!(SCAN_ASCII_MIN < SCAN_ASCII_MAX);                                                              // | || [A.1] PIN_ORD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure Core Non-Destructive Parse Self-Audit Probe | Z=0 AUDIT ]------------------------------+ || [A.2] Z=0 BOX   ||
/** Executes fast `O(1)` pure `core` sanity checks on ASCII, radix, bool, and range decoders. */                     // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SAS   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns a static diagnostic string if ASCII rejection, overflow, or hex decoding drifts. */                      // | || [A.2] DOC_SA2   ||
pub fn scan_parse_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if validate_ascii(b"ok\n\x7F") != Err(ScanError::NonAscii(2)) {                                                  // | || [A.2] SA_ASC    ||
        return Err("scan parse self-audit failed: DEL 0x7F escaped ASCII check");                                    // | || [A.2] SA_ASCE   ||
    }                                                                                                                // | || [A.2] SA_E1     ||
    if parse_u32_dec("192000", 1) != Ok(192_000) || parse_u64_hex("0x8000", 1) != Ok(0x8000) {                       // | || [A.2] SA_NUM    ||
        return Err("scan parse self-audit failed: u32 or u64 hex decoder drifted");                                  // | || [A.2] SA_NUME   ||
    }                                                                                                                // | || [A.2] SA_E2     ||
    if parse_i8_dec("-13", 1) != Ok(-13) || parse_i16_dec("-32768", 1) != Ok(i16::MIN) {                             // | || [A.2] SA_SGN    ||
        return Err("scan parse self-audit failed: signed tribble decoder drifted");                                  // | || [A.2] SA_SGNE   ||
    }                                                                                                                // | || [A.2] SA_E3     ||
    if parse_u8_hex("0x00FF", 2) != Err(ScanError::InvalidHex(2))                                                    // | || [A.2] SA_HX     ||
        || parse_bool_ascii("false", 1) != Ok(false)                                                                 // | || [A.2] SA_BL     ||
        || parse_u8_range("243..255", 1) != Ok((243, 255))                                                           // | || [A.2] SA_RNG    ||
        || parse_i8_range("-13..+13", 1) != Ok((-13, 13))                                                            // | || [A.2] SA_IRG    ||
        || split_two_tokens("X+4 exec_gp") != Some(("X+4", "exec_gp"))                                               // | || [A.2] SA_S2O    ||
        || split_two_tokens("X+4 exec_gp extra").is_some()                                                           // | || [A.2] SA_S2B    ||
    {                                                                                                                // | || [A.2] SA_CHK    ||
        return Err("scan parse self-audit failed: hex nibble cap, bool, or range drifted");                          // | || [A.2] SA_CHKE   ||
    }                                                                                                                // | || [A.2] SA_E4     ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 1 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Golden ASCII, Radix, Bool & Range Decoding)                                           // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_scan_parse_sec1_always_pass_decoders() {                                                                 // | || [A.3] T1_FN     ||
        assert_eq!(validate_ascii(b"a\tb\r\nc"), Ok("a\tb\r\nc"));                                                   // | || [A.3] T1_A1     ||
        assert_eq!(strip_cr("abc\r"), "abc");                                                                        // | || [A.3] T1_A2     ||
        assert_eq!(leading_token("  head (info) | x"), "head");                                                      // | || [A.3] T1_A3     ||
        assert_eq!(parse_u8_dec("255", 1), Ok(255));                                                                 // | || [A.3] T1_A4     ||
        assert_eq!(parse_u16_dec("65535", 1), Ok(65535));                                                            // | || [A.3] T1_A5     ||
        assert_eq!(parse_u16_hex("0xABCD", 1), Ok(0xABCD));                                                          // | || [A.3] T1_A6     ||
        assert_eq!(parse_bool_ascii(" true ", 1), Ok(true));                                                         // | || [A.3] T1_A7     ||
        assert_eq!(parse_u8_range("0..242", 1), Ok((0, 242)));                                                       // | || [A.3] T1_A8     ||
        assert_eq!(parse_i8_range("-13..+13", 1), Ok((-13, 13)));                                                    // | || [A.3] T1_A9     ||
        assert_eq!(split_two_tokens("  X+4  \t value "), Some(("X+4", "value")));                                    // | || [A.3] T1_A10    ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Non-ASCII, Sign Gap, Overflow & Oversized Hex)                                         // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_scan_parse_sec2_never_fail_rejections() {                                                                // | || [A.3] T2_FN     ||
        assert_eq!(validate_ascii(b"ok\n\x00"), Err(ScanError::NonAscii(2)));                                        // | || [A.3] T2_A1     ||
        assert_eq!(validate_ascii(b"ok\x80"), Err(ScanError::NonAscii(1)));                                          // | || [A.3] T2_A2     ||
        assert_eq!(parse_u8_dec("256", 3), Err(ScanError::InvalidNumber(3)));                                        // | || [A.3] T2_A3     ||
        assert_eq!(parse_i8_dec("128", 4), Err(ScanError::InvalidNumber(4)));                                        // | || [A.3] T2_A4     ||
        assert_eq!(parse_i16_dec("- 5", 5), Err(ScanError::InvalidNumber(5)));                                       // | || [A.3] T2_A5     ||
        assert_eq!(parse_i16_dec("-32769", 6), Err(ScanError::InvalidNumber(6)));                                    // | || [A.3] T2_A6     ||
        assert_eq!(parse_u8_hex("0x00FF", 7), Err(ScanError::InvalidHex(7)));                                        // | || [A.3] T2_A7     ||
        assert_eq!(parse_bool_ascii("TRUE", 8), Err(ScanError::InvalidBool(8)));                                     // | || [A.3] T2_A8     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Hex Nibble Plane, Trim Symmetry & Unsigned Bounds)                                     // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_scan_parse_sec3_invariants_nibbles_and_bounds() {                                                        // | || [A.3] T3_FN     ||
        assert_eq!(hex_nibble(b'A'), Some(10));                                                                      // | || [A.3] T3_A1     ||
        assert_eq!(hex_nibble(b'G'), None);                                                                          // | || [A.3] T3_A2     ||
        assert_eq!(trim_ascii(" \t\r "), "");                                                                        // | || [A.3] T3_A3     ||
        assert_eq!(parse_u64_hex("0XFFFFFFFFFFFFFFFF", 1), Ok(u64::MAX));                                            // | || [A.3] T3_A4     ||
        assert_eq!(parse_u8_range("1..2", 1), Ok((1, 2)));                                                           // | || [A.3] T3_A5     ||
        assert_eq!(parse_u8_range("no_dots", 9), Err(ScanError::InvalidField(9)));                                   // | || [A.3] T3_A6     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 1 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_scan_parse_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(scan_parse_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
        assert!(is_scan_parse_ready());                                                                              // | || [A.3] T4_A2     ||
        assert_eq!(scan_parse_status(), "READY");                                                                    // | || [A.3] T4_A3     ||
        assert_eq!(SCAN_PARSE_MODULE_ID, "omnicode.track0.bedrock.scan.parse");                                      // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 1 Readiness, T4 Switch Positions & Proverbs 11:5 Seal             | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms ASCII and radix converters handle normal numbers cleanly and stop junk values cold.      | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_scan_parse_ready(), scan_parse_status(), SCAN_PARSE_MODULE_ID & T4 switches cleanly.    | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 ASCII pins and scan_parse_self_audit() in Block 4.                       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 1 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 2B Leaf 1 (`scan::parse`) passes [`scan_parse_self_audit`]. */                         // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::scan::parse::is_scan_parse_ready()); */                                                 // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_scan_parse_ready() -> bool { scan_parse_self_audit().is_ok() }                                             // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 2B Leaf 1 diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn scan_parse_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_scan_parse_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> ASCII limits & scan_parse_self_audit green; slice/radix decoders ready for scan::vault & readers.| || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Pure Leaf 1 functions idling between line scans cleanly.                                         | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Bad decimal/hex/bool/range token returns ScanError::Invalid* with exact source line number.      | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Control/high-bit byte trips ScanError::NonAscii (0xFB) prior to vault collider entry.            | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 2B Leaf 1 Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 2B Leaf 1 (`scan::parse`). */                                       // | || [C.3] DOC_ID    ||
pub const SCAN_PARSE_MODULE_ID: &str = "omnicode.track0.bedrock.scan.parse";                                         // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS (FROM M.7 ISAIAH 11:3 + PROVERBS 11:5) | Z=-1 SANCTUARY ]----------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | CLEAN MEASURE BEFORE DECODE ] ------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Mark 8:38 (open:WEB) [C101.3[---0-]]                                                     : || [Z:-1] 3RD REF  ||
// ||   :   "For whoever will be ashamed of me and of my words in this adulterous and sinful generation, the Son"       : || [Z:-1] 3RD TXT1 ||
// ||   :   "of Man also will be ashamed of him, when he comes in the glory of his Father with the holy angels."        : || [Z:-1] 3RD TXT2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
