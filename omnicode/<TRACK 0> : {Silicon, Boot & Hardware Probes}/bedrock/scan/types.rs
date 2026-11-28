// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2B Leaf 0 Vault Bounds, PODs & Origins (Rust)           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/scan/types.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.scan.types                                                               | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 0 (Vault Geometry Constants, Traps, FixedStr, Origin & Identity) | || [M.2] LAYER     ||
// || | @archetype     operational | pure_types                                                                         | || [M.2] KIND      ||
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
// || | @role          Own 143/140/100 Geometry Constants, ScanError, FixedStr<N>, SourceOrigin & DataIdentity PODs     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 2B Leaf 0)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) stack-only repr(C) PODs mirroring bedrock/scan/types.h without parse.rs cycle               | || [M.5] SCALE     ||
// || | @seams         in: sentinels/codes.rs | out: scan/{parse,vault,mod}.rs, readers/, scan/types.h                  | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Zero dependency on scan/parse.rs (inlines ASCII trim inside FixedStr::from_checked_str).      | || [M.6] INVAR 2   ||
// || |                3. Every trap variant maps cleanly onto Tryte5 0xF3/0xF9/0xFB sentinels in O(1) const time.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Psalms 62:9                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Surely men of low degree are vanity, and men of high degree are a lie: to be laid in the balance, they"    : || [Z:-1] ANCHOR   ||
// ||   :   "are altogether lighter than vanity." [C61.13[--000]]                                                       : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Proverbs 1:3                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "to receive instruction in wise dealing, in righteousness, justice, and equity;" [C67.122[0000+]]           : || [Z:-1] LIGHT    ||
// ||   : @principle     True balance weights lock geometry bounds, buffer capacities, and provenance before parsing    : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f9304012fcb906d6210ab326:265a49aac01a8bc438caa5b4ae1284beb81af73fec324b0d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Holds ruler widths (143/140/100), fixed-size text pockets, error tags, and location  : || [Z:-1] HUMAN    ||
// ||   :     stamps that follow every parsed setting back to its exact line without hidden heap allocations.           : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 0 isolating vault constants, Tryte5 trap tags,   : || [Z:-1] ENGINE   ||
// ||   :     FixedStr<N>, TabletRow<'a>, SourceOrigin, and DataIdentity cleanly beneath scan/parse.rs and vault.rs.    : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Geometry Bounds, Traps & POD Types                 || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 Geometry & Traps | O.3 FixedStr POD | O.4 Faults & Origins | O.5 Model | O.6 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Imports | Z=0 MACHINE SURFACE ]---------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 2B Leaf 0 vault geometry, Tryte5 error tags, fixed strings, and identity PODs. */                          // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` Rust mirror of `include/bedrock/scan/types.h` with zero cyclic imports. */                           // | || [O.1] DOC_2     ||
use crate::sentinels::codes::SentinelCode;                                                                           // | || [O.1] USE_SENT  ||
use core::fmt;                                                                                                       // | || [O.1] USE_FMT   ||
use core::str;                                                                                                       // | || [O.1] USE_STR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Option A 143/140/100 Vault Geometry, Schema Caps & Traps | Z=0 BOUNDS ]--------------------------------+ || [O.2] Z=0 BOX   ||
/** Canonical line byte width of Option A `.tablet` vault rows (`143` + `1` LF = `144` B). */                        // | || [O.2] DOC_V143  ||
pub const TABLET_VAULT_COLS: usize = 143;                                                                            // | || [O.2] V143_COLS ||
/** Zero-based byte index (`122`, 1-based col `123`) of the Option A `||` pillar. */                                 // | || [O.2] DOC_P143  ||
pub const TABLET_PILLAR_IDX: usize = 122;                                                                            // | || [O.2] P143_IDX  ||
/** Zero-based byte index (`3`, 1-based col `4`) of Sovereign inner room walls. */                                   // | || [O.2] DOC_L143  ||
pub const TABLET_ROOM_LEFT_IDX: usize = 3;                                                                           // | || [O.2] L143_IDX  ||
/** Zero-based byte index (`120`, col `121` = `L(10)`) of Option A room right walls. */                              // | || [O.2] DOC_R143  ||
pub const TABLET_ROOM_RIGHT_IDX: usize = 120;                                                                        // | || [O.2] R143_IDX  ||
/** Transitional `.tablet` vault width (`140` ASCII bytes; `0:PASSED_OUTDATED`). */                                  // | || [O.2] DOC_V140  ||
pub const TABLET_TRANSITIONAL_COLS: usize = 140;                                                                     // | || [O.2] V140_COLS ||
/** Transitional 140-col `.tablet` central pillar index (`119`, cols `120..121`). */                                 // | || [O.2] DOC_P140  ||
pub const TABLET_TRANSITIONAL_PILLAR_IDX: usize = 119;                                                               // | || [O.2] P140_IDX  ||
/** Transitional 140-col `.tablet` inner room right wall index (`117`). */                                           // | || [O.2] DOC_R140  ||
pub const TABLET_TRANSITIONAL_ROOM_RIGHT_IDX: usize = 117;                                                           // | || [O.2] R140_IDX  ||
/** Legacy compatibility `.tablet` vault line width (`100` ASCII bytes). */                                          // | || [O.2] DOC_V100  ||
pub const TABLET_LEGACY_COLS: usize = 100;                                                                           // | || [O.2] V100_COLS ||
/** Legacy 100-col `.tablet` central pillar index (`76`, 1-based col `77`). */                                       // | || [O.2] DOC_P100  ||
pub const TABLET_LEGACY_PILLAR_IDX: usize = 76;                                                                      // | || [O.2] P100_IDX  ||
/** Legacy 100-col `.tablet` inner room left wall index (`2`). */                                                    // | || [O.2] DOC_L100  ||
pub const TABLET_LEGACY_ROOM_LEFT_IDX: usize = 2;                                                                    // | || [O.2] L100_IDX  ||
/** Legacy 100-col `.tablet` inner room right wall index (`74`). */                                                  // | || [O.2] DOC_R100  ||
pub const TABLET_LEGACY_ROOM_RIGHT_IDX: usize = 74;                                                                  // | || [O.2] R100_IDX  ||
/** Fixed capacity (`64` B) for `[schema]` id and name fields (`OMNI_SCHEMA_STR_CAP`). */                            // | || [O.2] DOC_SCAP  ||
pub const SCHEMA_STR_CAP: usize = 64;                                                                                // | || [O.2] SCAP      ||
/** Fixed capacity (`32` B) for `[schema]` layer fields (`OMNI_SCHEMA_LAYER_CAP`). */                                // | || [O.2] DOC_LCAP  ||
pub const SCHEMA_LAYER_CAP: usize = 32;                                                                              // | || [O.2] LCAP      ||
/** Fixed capacity (`24` B) for `[schema]` version strings (`OMNI_SCHEMA_VER_CAP`). */                               // | || [O.2] DOC_VCAP  ||
pub const SCHEMA_VER_CAP: usize = 24;                                                                                // | || [O.2] VCAP      ||
/** Sentinel rank value (`255`) indicating `[schema]` rank has not yet been decoded. */                              // | || [O.2] DOC_RKUN  ||
pub const SCHEMA_RANK_UNSET: u8 = 255;                                                                               // | || [O.2] RKUN      ||
/** Tryte5 `HALT` sentinel byte (`243` / `0xF3`) for unrecoverable W^X breaches. */                                  // | || [O.2] DOC_TH    ||
pub(crate) const TRAP_SENTINEL_HALT: u8 = SentinelCode::Halt.as_byte();                                              // | || [O.2] THALT     ||
/** Tryte5 `TRAP_BOUNDS` sentinel byte (`249` / `0xF9`) for wall/width faults. */                                    // | || [O.2] DOC_TB    ||
pub(crate) const TRAP_SENTINEL_BOUNDS: u8 = SentinelCode::TrapBounds.as_byte();                                      // | || [O.2] TBOUNDS   ||
/** Tryte5 `TRAP_PARITY_CRC` sentinel byte (`251` / `0xFB`) for schema drift. */                                     // | || [O.2] DOC_TP    ||
pub(crate) const TRAP_SENTINEL_PARITY: u8 = SentinelCode::TrapParityCrc.as_byte();                                   // | || [O.2] TPARITY   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Zero-Heap Fixed-Capacity ASCII String Buffer (`FixedStr<N>`) | Z=0 REPRESENTATION ]--------------------+ || [O.3] Z=0 BOX   ||
/** Fixed-capacity ASCII string stored inline with zero heap allocation (`#[repr(C)]`). */                           // | || [O.3] DOC_FS1   ||
/** */                                                                                                               // | || [O.3] DOC_FS2   ||
/** # Examples */                                                                                                    // | || [O.3] DOC_FSEX  ||
/** */                                                                                                               // | || [O.3] DOC_FS3   ||
/** ``` */                                                                                                           // | || [O.3] DOC_FS4   ||
/** use omnicode_track0::scan::FixedStr; */                                                                          // | || [O.3] DOC_FS5   ||
/** let tag = FixedStr::<8>::from_checked_str("  OMNI  ", 1).unwrap(); */                                            // | || [O.3] DOC_FS6   ||
/** assert_eq!((tag.as_str(), tag.len()), ("OMNI", 4)); */                                                           // | || [O.3] DOC_FS7   ||
/** ``` */                                                                                                           // | || [O.3] DOC_FS8   ||
#[repr(C)]                                                                                                           // | || [O.3] FS_REPR   ||
#[derive(Clone, Copy, Eq, PartialEq)]                                                                                // | || [O.3] FS_DER    ||
pub struct FixedStr<const N: usize> {                                                                                // | || [O.3] FS_DEF    ||
    /** Raw ASCII byte storage padded with trailing zero bytes beyond `len`. */                                      // | || [O.3] DOC_FSB   ||
    pub bytes: [u8; N],                                                                                              // | || [O.3] FS_BYTES  ||
    /** Active byte length (`0..=N`, bounded by `u8::MAX`). */                                                       // | || [O.3] DOC_FSL   ||
    pub len: u8,                                                                                                     // | || [O.3] FS_LEN    ||
}                                                                                                                    // | || [O.3] FS_END    ||
impl<const N: usize> FixedStr<N> {                                                                                   // | || [O.3] FS_IMPL   ||
    /** Creates an empty zero-filled fixed string usable in `const` contexts. */                                     // | || [O.3] DOC_EMP   ||
    #[inline]                                                                                                        // | || [O.3] FS_EMPI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_EMPM   ||
    pub const fn empty() -> Self { Self { bytes: [0u8; N], len: 0 } }                                                // | || [O.3] FS_EMP    ||
    /** Builds a `FixedStr` from `&str`, truncating cleanly at `N` (or `255`) bytes. */                              // | || [O.3] DOC_TRN   ||
    #[must_use]                                                                                                      // | || [O.3] FS_TRNM   ||
    pub const fn from_str_trunc(s: &str) -> Self {                                                                   // | || [O.3] FS_TRN    ||
        let raw = s.as_bytes();                                                                                      // | || [O.3] TRN_R     ||
        // Cap both N and u8::MAX so `limit as u8` never wraps silently.                                             // | || [O.3] TRN_CMT   ||
        let cap = if N < 255 { N } else { 255 };                                                                     // | || [O.3] TRN_C     ||
        let limit = if raw.len() < cap { raw.len() } else { cap };                                                   // | || [O.3] TRN_L     ||
        let mut out = [0u8; N];                                                                                      // | || [O.3] TRN_O     ||
        let mut i = 0;                                                                                               // | || [O.3] TRN_I     ||
        while i < limit { out[i] = raw[i]; i += 1; }                                                                 // | || [O.3] TRN_LP    ||
        Self { bytes: out, len: limit as u8 }                                                                        // | || [O.3] TRN_RET   ||
    }                                                                                                                // | || [O.3] TRN_END   ||
    /** Trims ASCII spaces/tabs/`\r` and validates non-empty length within `min(N, 255)` B. */                       // | || [O.3] DOC_CHK1  ||
    /** */                                                                                                           // | || [O.3] DOC_CHK2  ||
    /** # Errors */                                                                                                  // | || [O.3] DOC_CHKE  ||
    /** Returns [`ScanError::InvalidField`] at `line` when empty or exceeding `N`. */                                // | || [O.3] DOC_CHK3  ||
    pub fn from_checked_str(s: &str, line: usize) -> Result<Self, ScanError> {                                       // | || [O.3] FS_CHK    ||
        // Inline ASCII horizontal whitespace trim keeps types.rs independent of parse.rs.                           // | || [O.3] CHK_CMT   ||
        let b = s.as_bytes();                                                                                        // | || [O.3] CHK_B     ||
        let mut start = 0usize;                                                                                      // | || [O.3] CHK_S     ||
        let mut end = b.len();                                                                                       // | || [O.3] CHK_E     ||
        while start < end && matches!(b[start], b' ' | b'\t' | b'\r') { start += 1; }                                // | || [O.3] CHK_W1    ||
        while end > start && matches!(b[end - 1], b' ' | b'\t' | b'\r') { end -= 1; }                                // | || [O.3] CHK_W2    ||
        let trimmed = &s[start..end];                                                                                // | || [O.3] CHK_T     ||
        let raw = trimmed.as_bytes();                                                                                // | || [O.3] CHK_R     ||
        if raw.is_empty() || raw.len() > N || raw.len() > u8::MAX as usize {                                         // | || [O.3] CHK_BND   ||
            return Err(ScanError::InvalidField(line));                                                               // | || [O.3] CHK_ERR   ||
        }                                                                                                            // | || [O.3] CHK_EB    ||
        Ok(Self::from_str_trunc(trimmed))                                                                            // | || [O.3] CHK_OK    ||
    }                                                                                                                // | || [O.3] CHK_END   ||
    /** Returns active byte count clamped defensively against capacity `N`. */                                       // | || [O.3] DOC_LN    ||
    #[inline]                                                                                                        // | || [O.3] FS_LNI    ||
    #[must_use]                                                                                                      // | || [O.3] FS_LNM    ||
    pub const fn len(&self) -> usize {                                                                               // | || [O.3] FS_LNF    ||
        let n = self.len as usize;                                                                                   // | || [O.3] LNF_N     ||
        if n < N { n } else { N }                                                                                    // | || [O.3] LNF_C     ||
    }                                                                                                                // | || [O.3] LNF_E     ||
    /** Returns `true` when zero active bytes are stored. */                                                         // | || [O.3] DOC_ISM   ||
    #[inline]                                                                                                        // | || [O.3] FS_ISMI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_ISMM   ||
    pub const fn is_empty(&self) -> bool { self.len() == 0 }                                                         // | || [O.3] FS_ISM    ||
    /** Returns the active byte slice (`&bytes[..len]`). */                                                          // | || [O.3] DOC_ABS   ||
    #[inline]                                                                                                        // | || [O.3] FS_ABSI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_ABSM   ||
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len()] }                                                    // | || [O.3] FS_ABS    ||
    /** Returns the active UTF-8/ASCII `&str` view (falling back to `""` cleanly). */                                // | || [O.3] DOC_STR   ||
    #[inline]                                                                                                        // | || [O.3] FS_STRI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_STRM   ||
    pub fn as_str(&self) -> &str { str::from_utf8(self.as_bytes()).unwrap_or("") }                                   // | || [O.3] FS_STR    ||
}                                                                                                                    // | || [O.3] FS_IE     ||
impl<const N: usize> Default for FixedStr<N> {                                                                       // | || [O.3] FS_DEFD   ||
    fn default() -> Self { Self::empty() }                                                                           // | || [O.3] FS_DEFV   ||
}                                                                                                                    // | || [O.3] FS_DEFE   ||
impl<const N: usize> fmt::Debug for FixedStr<N> {                                                                    // | || [O.3] FS_DBGD   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", self.as_str()) }                    // | || [O.3] FS_DBGV   ||
}                                                                                                                    // | || [O.3] FS_DBGE   ||
impl<const N: usize> fmt::Display for FixedStr<N> {                                                                  // | || [O.3] FS_DSPD   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }                          // | || [O.3] FS_DSPV   ||
}                                                                                                                    // | || [O.3] FS_DSPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Scanner Trap Faults, TabletRow Slice & Provenance Metadata | Z=0 REPRESENTATION ]----------------------+ || [O.4] Z=0 BOX   ||
/** Deterministic scanner and structural validation errors mapped to Track 0 traps. */                               // | || [O.4] DOC_SE    ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SE_DER    ||
pub enum ScanError {                                                                                                 // | || [O.4] SE_DEF    ||
    /** Non-ASCII or disallowed control byte found at 1-based line number. */                                        // | || [O.4] SE_D1     ||
    NonAscii(usize),                                                                                                 // | || [O.4] SE_V1     ||
    /** Executable shebang `#!` or missing W^X passivity lock in `.tablet` data. */                                  // | || [O.4] SE_D2     ||
    ExecutableViolation(usize),                                                                                      // | || [O.4] SE_V2     ||
    /** Outer vault line length not in `{100, 140, 143}` or missing collider walls. */                               // | || [O.4] SE_D3     ||
    WallFracture(usize),                                                                                             // | || [O.4] SE_V3     ||
    /** Solid central pillar (`122` in 143-col, `119` in 140, or `76` in 100) shifted. */                            // | || [O.4] SE_D4     ||
    PillarFracture(usize),                                                                                           // | || [O.4] SE_V4     ||
    /** Malformed or out-of-range decimal integer at line number. */                                                 // | || [O.4] SE_D5     ||
    InvalidNumber(usize),                                                                                            // | || [O.4] SE_V5     ||
    /** Malformed or out-of-range `0xNN` hexadecimal integer at line number. */                                      // | || [O.4] SE_D6     ||
    InvalidHex(usize),                                                                                               // | || [O.4] SE_V6     ||
    /** Invalid boolean token (`true`/`false`) at line number. */                                                    // | || [O.4] SE_D7     ||
    InvalidBool(usize),                                                                                              // | || [O.4] SE_V7     ||
    /** Missing, empty, over-long, or unrecognized field value at line number. */                                    // | || [O.4] SE_D8     ||
    InvalidField(usize),                                                                                             // | || [O.4] SE_V8     ||
    /** Expected `BLOCK N` missing or non-monotonic in vault order. */                                               // | || [O.4] SE_D9     ||
    MissingBlock(u8),                                                                                                // | || [O.4] SE_V9     ||
    /** Parsed section record count differed from canonical ABI requirement. */                                      // | || [O.4] SE_D10    ||
    CountMismatch {                                                                                                  // | || [O.4] SE_V10    ||
        /** Expected item count locked by ABI. */                                                                    // | || [O.4] SE_D10A   ||
        expected: usize,                                                                                             // | || [O.4] SE_V10A   ||
        /** Observed item count parsed from input. */                                                                // | || [O.4] SE_D10B   ||
        found: usize,                                                                                                // | || [O.4] SE_V10B   ||
    },                                                                                                               // | || [O.4] SE_V10E   ||
    /** Structural invariant, contiguity, or `.toml`/`.tablet` parity breach. */                                     // | || [O.4] SE_D11    ||
    ParityMismatch,                                                                                                  // | || [O.4] SE_V11    ||
}                                                                                                                    // | || [O.4] SE_END    ||
/** Borrowed slice view of a single validated `.tablet` body line. */                                                // | || [O.4] DOC_TR    ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] TR_DER    ||
pub struct TabletRow<'a> {                                                                                           // | || [O.4] TR_DEF    ||
    /** 1-based source line number inside the `.tablet` file. */                                                     // | || [O.4] TR_D1     ||
    pub line_no: usize,                                                                                              // | || [O.4] TR_F1     ||
    /** Inner Court slice (120 B in 143-col, 117 B in 140-col, 75 B in 100-col). */                                  // | || [O.4] TR_D2     ||
    pub inner: &'a str,                                                                                              // | || [O.4] TR_F2     ||
    /** Outer Gutter slice (17 B in wide 143/140-col; 22 B in legacy 100-col). */                                    // | || [O.4] TR_D3     ||
    pub gutter: &'a str,                                                                                             // | || [O.4] TR_F3     ||
}                                                                                                                    // | || [O.4] TR_END    ||
/** Declarative format from which an ABI record or table was loaded. */                                              // | || [O.4] DOC_SF    ||
#[repr(u8)]                                                                                                          // | || [O.4] SF_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SF_DER    ||
pub enum SourceFormat {                                                                                              // | || [O.4] SF_DEF    ||
    /** Compile-time pinned constant structure inside Rust/C bedrock. */                                             // | || [O.4] SF_D0     ||
    Compiled = 0,                                                                                                    // | || [O.4] SF_V0     ||
    /** Standard flat key-value `.toml` interchange manifest. */                                                     // | || [O.4] SF_D1     ||
    Toml = 1,                                                                                                        // | || [O.4] SF_V1     ||
    /** Geometric Option A `143`-col, transitional `140`-col, or `100`-col vault. */                                 // | || [O.4] SF_D2     ||
    Tablet = 2,                                                                                                      // | || [O.4] SF_V2     ||
}                                                                                                                    // | || [O.4] SF_END    ||
/** Spatial region within a source artifact where a record originated. */                                            // | || [O.4] DOC_SZ    ||
#[repr(u8)]                                                                                                          // | || [O.4] SZ_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SZ_DER    ||
pub enum SourceZone {                                                                                                // | || [O.4] SZ_DEF    ||
    /** Whole-file span or compiled constant source. */                                                              // | || [O.4] SZ_D0     ||
    WholeFile = 0,                                                                                                   // | || [O.4] SZ_V0     ||
    /** TOML `[section]` or `[[array]]` table span. */                                                               // | || [O.4] SZ_D1     ||
    TomlSection = 1,                                                                                                 // | || [O.4] SZ_V1     ||
    /** `.tablet` Inner Court zone (`cols 3..119` Sovereign or `2..76` legacy). */                                   // | || [O.4] SZ_D2     ||
    TabletInner = 2,                                                                                                 // | || [O.4] SZ_V2     ||
    /** Combined `.tablet` Inner Court plus Outer Gutter zone. */                                                    // | || [O.4] SZ_D3     ||
    TabletInnerAndGutter = 3,                                                                                        // | || [O.4] SZ_V3     ||
}                                                                                                                    // | || [O.4] SZ_END    ||
/** Fixed zero-heap coordinate pinning *where* a decoded record came from. */                                        // | || [O.4] DOC_SO    ||
#[repr(C)]                                                                                                           // | || [O.4] SO_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SO_DER    ||
pub struct SourceOrigin {                                                                                            // | || [O.4] SO_DEF    ||
    /** Source file representation (`Compiled`, `Toml`, `Tablet`). */                                                // | || [O.4] SO_D1     ||
    pub format: SourceFormat,                                                                                        // | || [O.4] SO_F1     ||
    /** Spatial zone within that format (`TomlSection`, `TabletInner`, etc.). */                                     // | || [O.4] SO_D2     ||
    pub zone: SourceZone,                                                                                            // | || [O.4] SO_F2     ||
    /** `1..=5` structural block number inside `.tablet` vaults (`0` for TOML). */                                   // | || [O.4] SO_D3     ||
    pub block: u8,                                                                                                   // | || [O.4] SO_F3     ||
    /** Major chamber coordinate in `ROOM X.Y` (`0` for TOML). */                                                    // | || [O.4] SO_D4     ||
    pub room_major: u8,                                                                                              // | || [O.4] SO_F4     ||
    /** Minor chamber coordinate in `ROOM X.Y` (`0` for TOML). */                                                    // | || [O.4] SO_D5     ||
    pub room_minor: u8,                                                                                              // | || [O.4] SO_F5     ||
    /** First 1-based source line number (`0` when unset/compiled). */                                               // | || [O.4] SO_D6     ||
    pub line_start: u16,                                                                                             // | || [O.4] SO_F6     ||
    /** Last 1-based source line number (`0` when unset/compiled). */                                                // | || [O.4] SO_D7     ||
    pub line_end: u16,                                                                                               // | || [O.4] SO_F7     ||
}                                                                                                                    // | || [O.4] SO_END    ||
/** Unified `[schema]` identity extracted identically from TOML or Tablet twins. */                                  // | || [O.4] DOC_DI    ||
#[repr(C)]                                                                                                           // | || [O.4] DI_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] DI_DER    ||
pub struct DataIdentity {                                                                                            // | || [O.4] DI_DEF    ||
    /** Schema identifier string (e.g. `omnicode.track0.data.abi.sentinels`). */                                     // | || [O.4] DI_D1     ||
    pub id: FixedStr<SCHEMA_STR_CAP>,                                                                                // | || [O.4] DI_F1     ||
    /** Short symbolic contract name. */                                                                             // | || [O.4] DI_D2     ||
    pub name: FixedStr<SCHEMA_STR_CAP>,                                                                              // | || [O.4] DI_F2     ||
    /** Architectural layer tag. */                                                                                  // | || [O.4] DI_D3     ||
    pub layer: FixedStr<SCHEMA_LAYER_CAP>,                                                                           // | || [O.4] DI_F3     ||
    /** Contract version string (`0.1.3-dev`). */                                                                    // | || [O.4] DI_D4     ||
    pub version: FixedStr<SCHEMA_VER_CAP>,                                                                           // | || [O.4] DI_F4     ||
    /** Track data rank (`0` for passive Rank 0; `255` when unset). */                                               // | || [O.4] DI_D5     ||
    pub rank: u8,                                                                                                    // | || [O.4] DI_F5     ||
    /** Source provenance tracking where this identity was parsed. */                                                // | || [O.4] DI_D6     ||
    pub origin: SourceOrigin,                                                                                        // | || [O.4] DI_F6     ||
}                                                                                                                    // | || [O.4] DI_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Defines fixed ruler widths, label slots, and error tags cleanly before scanning text.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure repr(C) Leaf 0 PODs over sentinels/codes without parse cycle.      : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : Option A bounds, trap bytes & repr(C) PODs pinned cleanly; yielding to Block 3 constructors and traps.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Error Traps, Origin & Identity Ops        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] Trap & Origin Constructors | [B.2] DataIdentity Ops | WHY & @body_contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Leaf 0 Operational Cogs | Z=0 NAVIGATION MAP ]------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Trap & Origin Ops    : `ScanError::trap_sentinel`, `SourceOrigin` spans & `clamp_u16`.       | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   DataIdentity Ops     : `DataIdentity::empty`, `same_contract` & tag formatters.              | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Tryte5 Trap Map, Formatting, Clamp & SourceOrigin Ops | Z=0 COGS ]----------------------------+ || [B.1] Z=0 BOX   ||
impl ScanError {                                                                                                     // | || [B.1] SE_IMPL   ||
    /** Maps any scanner error deterministically onto Tryte5 trap codes `0xF3/F9/FB`. */                             // | || [B.1] DOC_TP    ||
    /** */                                                                                                           // | || [B.1] DOC_TPS   ||
    /** # Examples */                                                                                                // | || [B.1] DOC_TPE   ||
    /** ``` */                                                                                                       // | || [B.1] DOC_TP1   ||
    /** use omnicode_track0::scan::ScanError; */                                                                     // | || [B.1] DOC_TP2   ||
    /** assert_eq!(ScanError::ExecutableViolation(1).trap_sentinel(), 0xF3); */                                      // | || [B.1] DOC_TP3   ||
    /** assert_eq!(ScanError::WallFracture(2).trap_sentinel(), 0xF9); */                                             // | || [B.1] DOC_TP4   ||
    /** assert_eq!(ScanError::ParityMismatch.trap_sentinel(), 0xFB); */                                              // | || [B.1] DOC_TP5   ||
    /** ``` */                                                                                                       // | || [B.1] DOC_TP6   ||
    #[must_use]                                                                                                      // | || [B.1] SE_TPM    ||
    pub const fn trap_sentinel(self) -> u8 {                                                                         // | || [B.1] SE_TP     ||
        match self {                                                                                                 // | || [B.1] TP_M      ||
            Self::ExecutableViolation(_) | Self::MissingBlock(_) => TRAP_SENTINEL_HALT,                              // | || [B.1] TP_H      ||
            Self::WallFracture(_) | Self::PillarFracture(_) | Self::InvalidField(_) => {                             // | || [B.1] TP_B1     ||
                TRAP_SENTINEL_BOUNDS                                                                                 // | || [B.1] TP_B2     ||
            }                                                                                                        // | || [B.1] TP_B3     ||
            Self::NonAscii(_)                                                                                        // | || [B.1] TP_P1     ||
            | Self::InvalidNumber(_)                                                                                 // | || [B.1] TP_P2     ||
            | Self::InvalidHex(_)                                                                                    // | || [B.1] TP_P3     ||
            | Self::InvalidBool(_)                                                                                   // | || [B.1] TP_P4     ||
            | Self::CountMismatch { .. }                                                                             // | || [B.1] TP_P5     ||
            | Self::ParityMismatch => TRAP_SENTINEL_PARITY,                                                          // | || [B.1] TP_P6     ||
        }                                                                                                            // | || [B.1] TP_ME     ||
    }                                                                                                                // | || [B.1] SE_TPE    ||
}                                                                                                                    // | || [B.1] SE_IE     ||
impl fmt::Display for ScanError {                                                                                    // | || [B.1] SE_DSPI   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {                                                       // | || [B.1] SE_DSPF   ||
        match self {                                                                                                 // | || [B.1] DSP_M     ||
            Self::NonAscii(ln) => write!(f, "non-ascii byte at line {ln}"),                                          // | || [B.1] DSP_1     ||
            Self::ExecutableViolation(ln) => write!(f, "executable #! violation at line {ln}"),                      // | || [B.1] DSP_2     ||
            Self::WallFracture(ln) => write!(f, "vault wall fracture at line {ln}"),                                 // | || [B.1] DSP_3     ||
            Self::PillarFracture(ln) => write!(f, "central pillar fracture at line {ln}"),                           // | || [B.1] DSP_4     ||
            Self::InvalidNumber(ln) => write!(f, "invalid decimal integer at line {ln}"),                            // | || [B.1] DSP_5     ||
            Self::InvalidHex(ln) => write!(f, "invalid hex integer at line {ln}"),                                   // | || [B.1] DSP_6     ||
            Self::InvalidBool(ln) => write!(f, "invalid boolean token at line {ln}"),                                // | || [B.1] DSP_7     ||
            Self::InvalidField(ln) => write!(f, "invalid or oversized field at line {ln}"),                          // | || [B.1] DSP_8     ||
            Self::MissingBlock(b) => write!(f, "missing or out-of-order BLOCK {b}"),                                 // | || [B.1] DSP_9     ||
            Self::CountMismatch { expected, found } => {                                                             // | || [B.1] DSP_10A   ||
                write!(f, "record count mismatch: expected {expected}, found {found}")                               // | || [B.1] DSP_10B   ||
            }                                                                                                        // | || [B.1] DSP_10C   ||
            Self::ParityMismatch => f.write_str("cross-format ABI parity mismatch"),                                 // | || [B.1] DSP_11    ||
        }                                                                                                            // | || [B.1] DSP_ME    ||
    }                                                                                                                // | || [B.1] SE_DSPE   ||
}                                                                                                                    // | || [B.1] SE_DEND   ||
impl SourceFormat {                                                                                                  // | || [B.1] SF_IMPL   ||
    /** Returns a compact lowercase label (`"compiled"`, `"toml"`, `"tablet"`). */                                   // | || [B.1] SF_DOC    ||
    #[must_use]                                                                                                      // | || [B.1] SF_M      ||
    pub const fn as_tag(self) -> &'static str {                                                                      // | || [B.1] SF_AG     ||
        match self {                                                                                                 // | || [B.1] SF_MG     ||
            Self::Compiled => "compiled",                                                                            // | || [B.1] SF_M0     ||
            Self::Toml => "toml",                                                                                    // | || [B.1] SF_M1     ||
            Self::Tablet => "tablet",                                                                                // | || [B.1] SF_M2     ||
        }                                                                                                            // | || [B.1] SF_MGE    ||
    }                                                                                                                // | || [B.1] SF_AE     ||
}                                                                                                                    // | || [B.1] SF_IE     ||
impl SourceZone {                                                                                                    // | || [B.1] SZ_IMPL   ||
    /** Returns a compact ASCII descriptor for playtest and audit reports. */                                        // | || [B.1] SZ_DOC    ||
    #[must_use]                                                                                                      // | || [B.1] SZ_M      ||
    pub const fn as_tag(self) -> &'static str {                                                                      // | || [B.1] SZ_AG     ||
        match self {                                                                                                 // | || [B.1] SZ_MG     ||
            Self::WholeFile => "file",                                                                               // | || [B.1] SZ_M0     ||
            Self::TomlSection => "section",                                                                          // | || [B.1] SZ_M1     ||
            Self::TabletInner => "inner",                                                                            // | || [B.1] SZ_M2     ||
            Self::TabletInnerAndGutter => "inner+gutter",                                                            // | || [B.1] SZ_M3     ||
        }                                                                                                            // | || [B.1] SZ_MGE    ||
    }                                                                                                                // | || [B.1] SZ_AE     ||
}                                                                                                                    // | || [B.1] SZ_IE     ||
/** Saturating `usize -> u16` line counter helper (`no_std`-safe). */                                                // | || [B.1] DOC_CL    ||
#[inline]                                                                                                            // | || [B.1] CL_IN     ||
#[must_use]                                                                                                          // | || [B.1] CL_MU     ||
pub const fn clamp_u16(v: usize) -> u16 {                                                                            // | || [B.1] CLAMP     ||
    if v > u16::MAX as usize { u16::MAX } else { v as u16 }                                                          // | || [B.1] CLAMP_B   ||
}                                                                                                                    // | || [B.1] CLAMP_E   ||
impl SourceOrigin {                                                                                                  // | || [B.1] SO_IMPL   ||
    /** Constructs an empty zeroed origin stamped with `format`. */                                                  // | || [B.1] SO_DEM    ||
    #[must_use]                                                                                                      // | || [B.1] SO_EMM    ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [B.1] SO_EM     ||
        Self {                                                                                                       // | || [B.1] SO_E1     ||
            format,                                                                                                  // | || [B.1] SO_E2     ||
            zone: SourceZone::WholeFile,                                                                             // | || [B.1] SO_E3     ||
            block: 0,                                                                                                // | || [B.1] SO_E4     ||
            room_major: 0,                                                                                           // | || [B.1] SO_E5     ||
            room_minor: 0,                                                                                           // | || [B.1] SO_E6     ||
            line_start: 0,                                                                                           // | || [B.1] SO_E7     ||
            line_end: 0,                                                                                             // | || [B.1] SO_E8     ||
        }                                                                                                            // | || [B.1] SO_E9     ||
    }                                                                                                                // | || [B.1] SO_EE     ||
    /** Constructs a compile-time constant provenance tag. */                                                        // | || [B.1] SO_DC     ||
    #[must_use]                                                                                                      // | || [B.1] SO_CM     ||
    pub const fn compiled() -> Self { Self::empty(SourceFormat::Compiled) }                                          // | || [B.1] SO_C      ||
    /** Constructs a TOML section line span (`line_start..=line_end`). */                                            // | || [B.1] SO_DT     ||
    #[must_use]                                                                                                      // | || [B.1] SO_TSM    ||
    pub const fn toml_span(start: usize, end: usize) -> Self {                                                       // | || [B.1] SO_TS     ||
        Self {                                                                                                       // | || [B.1] SO_T1     ||
            format: SourceFormat::Toml,                                                                              // | || [B.1] SO_T2     ||
            zone: SourceZone::TomlSection,                                                                           // | || [B.1] SO_T3     ||
            block: 0,                                                                                                // | || [B.1] SO_T4     ||
            room_major: 0,                                                                                           // | || [B.1] SO_T5     ||
            room_minor: 0,                                                                                           // | || [B.1] SO_T6     ||
            line_start: clamp_u16(start),                                                                            // | || [B.1] SO_T7     ||
            line_end: clamp_u16(end),                                                                                // | || [B.1] SO_T8     ||
        }                                                                                                            // | || [B.1] SO_T9     ||
    }                                                                                                                // | || [B.1] SO_TSE    ||
    /** Constructs a `.tablet` chamber line provenance coordinate. */                                                // | || [B.1] SO_DR     ||
    #[must_use]                                                                                                      // | || [B.1] SO_TRM    ||
    pub const fn tablet_row(                                                                                         // | || [B.1] SO_TR     ||
        zone: SourceZone,                                                                                            // | || [B.1] SO_TR1    ||
        block: u8,                                                                                                   // | || [B.1] SO_TR2    ||
        room_major: u8,                                                                                              // | || [B.1] SO_TR3    ||
        room_minor: u8,                                                                                              // | || [B.1] SO_TR4    ||
        line_no: usize,                                                                                              // | || [B.1] SO_TR5    ||
    ) -> Self {                                                                                                      // | || [B.1] SO_TRB    ||
        let clamped = clamp_u16(line_no);                                                                            // | || [B.1] SO_TR6    ||
        Self {                                                                                                       // | || [B.1] SO_TR7    ||
            format: SourceFormat::Tablet,                                                                            // | || [B.1] SO_TR8    ||
            zone,                                                                                                    // | || [B.1] SO_TR9    ||
            block,                                                                                                   // | || [B.1] SO_TR10   ||
            room_major,                                                                                              // | || [B.1] SO_TR11   ||
            room_minor,                                                                                              // | || [B.1] SO_TR12   ||
            line_start: clamped,                                                                                     // | || [B.1] SO_TR13   ||
            line_end: clamped,                                                                                       // | || [B.1] SO_TR14   ||
        }                                                                                                            // | || [B.1] SO_TR15   ||
    }                                                                                                                // | || [B.1] SO_TRE    ||
    /** Widens `line_start..=line_end` monotonically as multi-line sections parse. */                                // | || [B.1] SO_DRL    ||
    pub fn record_line(&mut self, line_no: usize) {                                                                  // | || [B.1] SO_RL     ||
        let l = clamp_u16(line_no);                                                                                  // | || [B.1] SO_RL1    ||
        if self.line_start == 0 || l < self.line_start { self.line_start = l; }                                      // | || [B.1] SO_RL2    ||
        if l > self.line_end { self.line_end = l; }                                                                  // | || [B.1] SO_RL3    ||
    }                                                                                                                // | || [B.1] SO_RLE    ||
}                                                                                                                    // | || [B.1] SO_IE     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} DataIdentity Contract Constructors & Equality | Z=0 COGS ]------------------------------------+ || [B.2] Z=0 BOX   ||
impl DataIdentity {                                                                                                  // | || [B.2] DI_IMPL   ||
    /** Creates an unset identity (`rank = 255`, matching C zero initializer). */                                    // | || [B.2] DOC_DIEM  ||
    #[must_use]                                                                                                      // | || [B.2] DI_EMM    ||
    pub const fn empty() -> Self {                                                                                   // | || [B.2] DI_EM     ||
        Self {                                                                                                       // | || [B.2] DI_E1     ||
            id: FixedStr::empty(),                                                                                   // | || [B.2] DI_E2     ||
            name: FixedStr::empty(),                                                                                 // | || [B.2] DI_E3     ||
            layer: FixedStr::empty(),                                                                                // | || [B.2] DI_E4     ||
            version: FixedStr::empty(),                                                                              // | || [B.2] DI_E5     ||
            rank: SCHEMA_RANK_UNSET,                                                                                 // | || [B.2] DI_E6     ||
            origin: SourceOrigin::compiled(),                                                                        // | || [B.2] DI_E7     ||
        }                                                                                                            // | || [B.2] DI_E8     ||
    }                                                                                                                // | || [B.2] DI_EME    ||
    /** Returns true when two identities agree on id, name, layer, version & rank. */                                // | || [B.2] DOC_DIEQ  ||
    #[must_use]                                                                                                      // | || [B.2] DI_EQM    ||
    pub fn same_contract(&self, other: &Self) -> bool {                                                              // | || [B.2] DI_EQ     ||
        self.rank == other.rank                                                                                      // | || [B.2] DI_Q1     ||
            && self.id == other.id                                                                                   // | || [B.2] DI_Q2     ||
            && self.name == other.name                                                                               // | || [B.2] DI_Q3     ||
            && self.layer == other.layer                                                                             // | || [B.2] DI_Q4     ||
            && self.version == other.version                                                                         // | || [B.2] DI_Q5     ||
    }                                                                                                                // | || [B.2] DI_EQE    ||
}                                                                                                                    // | || [B.2] DI_IE     ||
impl Default for DataIdentity {                                                                                      // | || [B.2] DI_DEFD   ||
    fn default() -> Self { Self::empty() }                                                                           // | || [B.2] DI_DEFV   ||
}                                                                                                                    // | || [B.2] DI_DEFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms error badges, width rulers, and origin cards stay clean and allocation-free.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Leaf 0 exports POD types cleanly to parse.rs & vault.rs without cycles. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 6 Static Bounds Pins, Self-Audit & 4-Section Unit Suite         | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 6 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// ||   + - [ DUAL-AUDIENCE RATIONALE, SIGNAL TRIAD & @audit_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - -+ || [Z:-1] SANCTUARY||
// ||   : WHY Everyday: Checks ruler geometry, trap tags, and location cards pass cleanly before parsing text.          : || [A.0] HUMAN     ||
// ||   : WHY Systems: Verification locks 6 compile-time pins; Validation checks scan_types_self_audit & 4 DAR tests.   : || [A.0] ENGINE    ||
// ||   : Signal Triad: Catch=FixedStr/Origin | Throw=ScanError | Tripwire=0xF3/0xF9/0xFB (+1/0/-1/NULL T4)             : || [A.0] TRIAD     ||
// ||   : T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (ScanError) | NULL:HALT (static assert panic).               : || [A.0] T4_GATE   ||
// ||   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                : || [A.0] CONTRACT  ||
// ||   : @audit_contract+ static_asserts=6|self_audit=true|unit_tests=4|four_sections=true                             : || [A.0] CONTRACT+ ||
// ||   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                : || [A.0] CONTRACT2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Vault Geometry, Capacity & Tryte5 Trap Pins | Z=0 PINS ]-------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TABLET_VAULT_COLS == 143 && TABLET_TRANSITIONAL_COLS == 140);                                  // | || [A.1] PIN_COLS  ||
const _: () = assert!(TABLET_PILLAR_IDX == 122 && TABLET_ROOM_RIGHT_IDX < TABLET_PILLAR_IDX);                        // | || [A.1] PIN_PIL   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_L100A ||
    TABLET_LEGACY_COLS == 100 && TABLET_LEGACY_ROOM_RIGHT_IDX < TABLET_LEGACY_PILLAR_IDX                             // | || [A.1] PIN_L100B ||
);                                                                                                                   // | || [A.1] PIN_L100C ||
const _: () = assert!(SCHEMA_STR_CAP >= 64 && core::mem::size_of::<SourceOrigin>() <= 12);                           // | || [A.1] PIN_CAP   ||
const _: () = assert!(TRAP_SENTINEL_HALT == 0xF3 && TRAP_SENTINEL_BOUNDS == 0xF9);                                   // | || [A.1] PIN_TR1   ||
const _: () = assert!(TRAP_SENTINEL_PARITY == 0xFB && SCHEMA_RANK_UNSET == 255);                                     // | || [A.1] PIN_TR2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure Core Non-Destructive Scan Types Self-Audit Probe | Z=0 AUDIT ]-------------------------+ || [A.2] Z=0 BOX   ||
/** Executes fast `O(1)` pure `core` sanity checks on FixedStr, origins, traps, and contracts. */                    // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SAS   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns a static diagnostic string if PODs, clamping, or trap mappings drift. */                                 // | || [A.2] DOC_SA2   ||
pub fn scan_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    let fs = FixedStr::<8>::from_checked_str(" \tOMNI ", 1)                                                          // | || [A.2] SA_FS1    ||
        .map_err(|_| "scan types self-audit failed: FixedStr trim rejected")?;                                       // | || [A.2] SA_FS2    ||
    if fs.as_str() != "OMNI" || fs.len() != 4 {                                                                      // | || [A.2] SA_FS3    ||
        return Err("scan types self-audit failed: FixedStr len drifted");                                            // | || [A.2] SA_FSE    ||
    }                                                                                                                // | || [A.2] SA_E1     ||
    if clamp_u16(99_999) != u16::MAX || clamp_u16(42) != 42 {                                                        // | || [A.2] SA_CLM    ||
        return Err("scan types self-audit failed: clamp_u16 overflow or wrap");                                      // | || [A.2] SA_CLME   ||
    }                                                                                                                // | || [A.2] SA_E2     ||
    if ScanError::WallFracture(1).trap_sentinel() != TRAP_SENTINEL_BOUNDS                                            // | || [A.2] SA_TRP1   ||
        || ScanError::ExecutableViolation(1).trap_sentinel() != TRAP_SENTINEL_HALT                                   // | || [A.2] SA_TRP2   ||
        || ScanError::ParityMismatch.trap_sentinel() != TRAP_SENTINEL_PARITY                                         // | || [A.2] SA_TRP3   ||
    {                                                                                                                // | || [A.2] SA_TRP4   ||
        return Err("scan types self-audit failed: trap sentinel mapping drifted");                                   // | || [A.2] SA_TRPE   ||
    }                                                                                                                // | || [A.2] SA_E3     ||
    let mut orig = SourceOrigin::toml_span(10, 10);                                                                  // | || [A.2] SA_OR1    ||
    orig.record_line(25);                                                                                            // | || [A.2] SA_OR2    ||
    let mut id = DataIdentity::empty();                                                                              // | || [A.2] SA_ID1    ||
    id.id = FixedStr::from_str_trunc("omnicode.t0");                                                                 // | || [A.2] SA_ID2    ||
    if orig.line_start != 10 || orig.line_end != 25 || !id.same_contract(&id) {                                      // | || [A.2] SA_ID3    ||
        return Err("scan types self-audit failed: SourceOrigin or DataIdentity drifted");                            // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_E4     ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 0 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (POD Constructors & Formatting)                                                        // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_scan_types_sec1_always_pass_pods_and_tags() {                                                            // | || [A.3] T1_FN     ||
        let tag = FixedStr::<8>::from_checked_str(" \tOMNI\r ", 1).unwrap();                                         // | || [A.3] T1_A1     ||
        assert_eq!((tag.as_str(), tag.len(), tag.is_empty()), ("OMNI", 4, false));                                   // | || [A.3] T1_A2     ||
        assert_eq!(SourceFormat::Tablet.as_tag(), "tablet");                                                         // | || [A.3] T1_A3     ||
        assert_eq!(SourceZone::TabletInnerAndGutter.as_tag(), "inner+gutter");                                       // | || [A.3] T1_A4     ||
        let id = DataIdentity::default();                                                                            // | || [A.3] T1_A5     ||
        assert_eq!(id.rank, SCHEMA_RANK_UNSET);                                                                      // | || [A.3] T1_A6     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Empty / Oversized Field & Trap Rejections)                                             // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_scan_types_sec2_never_fail_bounds_and_traps() {                                                          // | || [A.3] T2_FN     ||
        assert_eq!(FixedStr::<4>::from_checked_str("", 3), Err(ScanError::InvalidField(3)));                         // | || [A.3] T2_A1     ||
        assert_eq!(FixedStr::<4>::from_checked_str("abcde", 4), Err(ScanError::InvalidField(4)));                    // | || [A.3] T2_A2     ||
        assert_eq!(ScanError::ExecutableViolation(1).trap_sentinel(), 0xF3);                                         // | || [A.3] T2_A3     ||
        assert_eq!(ScanError::MissingBlock(2).trap_sentinel(), 0xF3);                                                // | || [A.3] T2_A4     ||
        assert_eq!(ScanError::PillarFracture(5).trap_sentinel(), 0xF9);                                              // | || [A.3] T2_A5     ||
        assert_eq!(ScanError::NonAscii(6).trap_sentinel(), 0xFB);                                                    // | || [A.3] T2_A6     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Clamping, Provenance Range & Contract Equality)                                        // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_scan_types_sec3_invariants_clamping_and_origin() {                                                       // | || [A.3] T3_FN     ||
        assert_eq!(clamp_u16(usize::MAX), u16::MAX);                                                                 // | || [A.3] T3_A1     ||
        let mut orig = SourceOrigin::tablet_row(SourceZone::TabletInner, 2, 2, 1, 50);                               // | || [A.3] T3_A2     ||
        orig.record_line(40);                                                                                        // | || [A.3] T3_A3     ||
        orig.record_line(90);                                                                                        // | || [A.3] T3_A4     ||
        assert_eq!((orig.line_start, orig.line_end), (40, 90));                                                      // | || [A.3] T3_A5     ||
        let mut a = DataIdentity::empty();                                                                           // | || [A.3] T3_A6     ||
        let mut b = DataIdentity::empty();                                                                           // | || [A.3] T3_A7     ||
        a.id = FixedStr::from_str_trunc("x");                                                                        // | || [A.3] T3_A8     ||
        b.id = FixedStr::from_str_trunc("x");                                                                        // | || [A.3] T3_A9     ||
        b.rank = 1;                                                                                                  // | || [A.3] T3_A10    ||
        assert!(!a.same_contract(&b));                                                                               // | || [A.3] T3_A11    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 0 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_scan_types_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(scan_types_self_audit().is_ok());                                                                    // | || [A.3] T4_A1     ||
        assert!(is_scan_types_ready());                                                                              // | || [A.3] T4_A2     ||
        assert_eq!(scan_types_status(), "READY");                                                                    // | || [A.3] T4_A3     ||
        assert_eq!(SCAN_TYPES_MODULE_ID, "omnicode.track0.bedrock.scan.types");                                      // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 0 Readiness, T4 Switch Positions & Proverbs 1:3 Seal              | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms fixed strings, vault rulers, and trap badges are sealed before text scanning starts.     | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_scan_types_ready(), scan_types_status(), SCAN_TYPES_MODULE_ID & T4 switches cleanly.    | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 6 static pins and scan_types_self_audit() in Block 4.                      | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 0 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 2B Leaf 0 (`scan::types`) passes [`scan_types_self_audit`]. */                         // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::scan::types::is_scan_types_ready()); */                                                 // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_scan_types_ready() -> bool { scan_types_self_audit().is_ok() }                                             // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 2B Leaf 0 diagnostics. */                                 // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn scan_types_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_scan_types_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 6 static pins + scan_types_self_audit green; POD types exported cleanly to parse.rs & vault.rs.  | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> POD constants and empty identity constructors awaiting parsed TOML or .tablet input spans.       | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Oversized FixedStr or corrupt line field triggers ScanError::InvalidField cleanly.               | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> MissingBlock/ExecutableViolation trap parity failure locks pipeline before execution.            | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 2B Leaf 0 Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 2B Leaf 0 (`scan::types`). */                                       // | || [C.3] DOC_ID    ||
pub const SCAN_TYPES_MODULE_ID: &str = "omnicode.track0.bedrock.scan.types";                                         // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS (FROM M.7 PSALMS 62:9 + PROVERBS 1:3) | Z=-1 SANCTUARY ]-----------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | WEIGHTS & BALANCES LOCKED ] --------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key 2 Kings 18:31 (open:WEB) [C41.93[0-00-]]                                                 : || [Z:-1] 3RD REF  ||
// ||   :   "Don't listen to Hezekiah: for thus says the king of Assyria, Make your peace with me, and come out to me;" : || [Z:-1] 3RD TXT1 ||
// ||   :   "and eat you everyone of his vine, and everyone of his fig tree, and everyone drink the waters of his own"  : || [Z:-1] 3RD TXT2 ||
// ||   :   "cistern;"                                                                                                  : || [Z:-1] 3RD TXT3 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
