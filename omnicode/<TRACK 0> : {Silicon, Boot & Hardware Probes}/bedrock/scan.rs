// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Zero-Heap Scanner, Collider & Schema Identity                 | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/scan.rs                                    | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.scan                                                                     | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Silicon Bedrock Scanner & Fixed Text Primitives                                | || [M.2] LAYER     ||
// || | @archetype     bedrock | zero_heap_scanner_primitives                                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Zero-Heap ASCII Strings, Radix Decoders, 143/140/100 Collider & Identity                         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Core)                                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std pure core | C include/bedrock/scan.h ABI parity                     | || [M.5] CHASSIS   ||
// || | @scale         O(N) linear scan over caller byte slices; O(1) FixedStr & DataIdentity                           | || [M.5] SCALE     ||
// || | @seams         peers: include/bedrock/scan.h, bedrock/omni/scan.{omni,tape} | out: readers, lib.rs              | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Pure core module: zero std, zero alloc, zero unsafe, zero heap.                               | || [M.6] INVAR 2   ||
// || |                3. Enforces Option A 143 [3,120], 140 [3,117] & legacy 100 [2,74] walls.                         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Deuteronomy 25:15                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "But thou shalt have a perfect and just weight, a perfect and just measure shalt                            : || [Z:-1] ANCHOR   ||
// ||   :    thou have: that thy days may be lengthened in the land which the LORD thy God giveth thee."                : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Proverbs 2:6                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "For Yahweh gives wisdom. Out of his mouth comes knowledge and understanding."                              : || [Z:-1] LIGHT    ||
// ||   : @principle     Zero-heap fixed ASCII scanner validates every wall, span, and radix bound before decoding      : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a6a9f8f969ee9d259ebae1a3:869e891c87348cb02974f8d91f1c7e5cc6f90929878f2b57      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns raw plain-text .toml and walled .tablet blueprints into                        : || [M.8] HUMAN     ||
// ||   :     checked numbers and labels inside fixed postcard-size slots without hidden memory.                        : || [M.8] HUMAN2    ||
// ||   :   For Systems Programmers & Architects: Pure core Rust mirror of include/bedrock/scan.h                       : || [M.8] ENGINE    ||
// ||   :     providing FixedStr<N>, ScanError traps, 143/140/100 colliders, u8..u64 decoders.                          : || [M.8] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bounds, Traps & POD Contracts                      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 Geometry & Traps | O.3 FixedStr | O.4 Errors & Identity | O.5..O.6                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Module Docs & Pure Core Imports | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Shared zero-heap `no_std` scanner primitives and `.tablet`/`.toml` helpers. */                                   // | || [O.1] MOD_DOC1  ||
/*! */                                                                                                               // | || [O.1] MOD_DOC2  ||
/*! ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.1] MOD_DOC3  ||
/*! Checks raw `.toml` and `.tablet` blueprint text line by line -- making sure */                                   // | || [O.1] MOD_DOC4  ||
/*! outer borders line up and numbers fit their boxes before higher software reads them. */                          // | || [O.1] MOD_DOC5  ||
/*! */                                                                                                               // | || [O.1] MOD_DOC6  ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] MOD_DOC7  ||
/*! Pure `core` Rust twin of `include/bedrock/scan.h`. Supplies [`FixedStr`], [`ScanError`], */                      // | || [O.1] MOD_DOC8  ||
/*! [`SourceOrigin`], [`DataIdentity`], bounded radix decoders, and the 143/140/100 view. */                         // | || [O.1] MOD_DOC9  ||
/*! */                                                                                                               // | || [O.1] MOD_DOC10 ||
/*! # Examples */                                                                                                    // | || [O.1] MOD_DOC11 ||
/*! */                                                                                                               // | || [O.1] MOD_DOC12 ||
/*! ``` */                                                                                                           // | || [O.1] MOD_DOC13 ||
/*! use omnicode_track0::scan::{FixedStr, parse_u8_hex, validate_ascii}; */                                          // | || [O.1] MOD_DOC14 ||
/*! let text = validate_ascii(b"0xF3").unwrap(); */                                                                  // | || [O.1] MOD_DOC15 ||
/*! assert_eq!(parse_u8_hex(text, 1), Ok(0xF3)); */                                                                  // | || [O.1] MOD_DOC16 ||
/*! assert_eq!(FixedStr::<8>::from_str_trunc("OK").as_str(), "OK"); */                                               // | || [O.1] MOD_DOC17 ||
/*! ``` */                                                                                                           // | || [O.1] MOD_DOC18 ||
use core::fmt;                                                                                                       // | || [O.1] CORE_FMT  ||
use core::str;                                                                                                       // | || [O.1] CORE_STR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Option A 143-Col, Transitional 140 & Legacy 100 Bounds, Caps & Traps | Z=0 FIREWALL ]------------------+ || [O.2] Z=0 BOX   ||
/** Canonical line byte width of Option A `.tablet` vault rows (`143` + `1` LF = `144` B). */                        // | || [O.2] DOC_V143  ||
pub const TABLET_VAULT_COLS: usize = 143;                                                                            // | || [O.2] V143_COLS ||
/** Zero-based byte index (`122`, 1-based col `123`) of the Option A `||` pillar. */                                 // | || [O.2] DOC_P143  ||
pub const TABLET_PILLAR_IDX: usize = 122;                                                                            // | || [O.2] P143_IDX  ||
/** Zero-based byte index (`3`, 1-based col `4`) of Sovereign inner room walls. */                                   // | || [O.2] DOC_L143  ||
pub const TABLET_ROOM_LEFT_IDX: usize = 3;                                                                           // | || [O.2] L143_IDX  ||
/** Zero-based byte index (`120`, 1-based col `121` = `L(10)`) of Option A room right walls. */                      // | || [O.2] DOC_R143  ||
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
// Pin traps locally so `scan` stays acyclic below `sentinels`; Block 4 locks parity.                                // | || [O.2] TRAP_WHY  ||
/** Tryte5 `HALT` sentinel byte (`243` / `0xF3`) for unrecoverable W^X breaches. */                                  // | || [O.2] DOC_HALT  ||
const TRAP_SENTINEL_HALT: u8 = 0xF3;                                                                                 // | || [O.2] TRP_HALT  ||
/** Tryte5 `TRAP_BOUNDS` sentinel byte (`249` / `0xF9`) for wall/width faults. */                                    // | || [O.2] DOC_BNDS  ||
const TRAP_SENTINEL_BOUNDS: u8 = 0xF9;                                                                               // | || [O.2] TRP_BNDS  ||
/** Tryte5 `TRAP_PARITY_CRC` sentinel byte (`251` / `0xFB`) for schema drift. */                                     // | || [O.2] DOC_PAR   ||
const TRAP_SENTINEL_PARITY: u8 = 0xFB;                                                                               // | || [O.2] TRP_PAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Fixed-Capacity Stack String (FixedStr<N> / ALLOC_ZERO_HEAP) | Z=0 BOUNDS ]-----------------------------+ || [O.3] Z=0 BOX   ||
/** Fixed-capacity ASCII string stored inline with zero heap allocation (`#[repr(C)]`). */                           // | || [O.3] DOC_FS1   ||
/** */                                                                                                               // | || [O.3] DOC_FS2   ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.3] DOC_FS3   ||
/** Holds a short text label (like `"HALT"` or `"head"`) inside a pre-sized `N`-byte pocket */                       // | || [O.3] DOC_FS4   ||
/** on the stack so Track 0 never requests hidden heap memory at runtime. */                                         // | || [O.3] DOC_FS5   ||
/** */                                                                                                               // | || [O.3] DOC_FS6   ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [O.3] DOC_FS7   ||
/** Guarantees a `#[repr(C)]` POD value safe for `no_std`, `.rodata` tables, and bitwise */                          // | || [O.3] DOC_FS8   ||
/** parity against C fixed char arrays (`OMNI_SCHEMA_STR_CAP` etc.). */                                              // | || [O.3] DOC_FS9   ||
/** */                                                                                                               // | || [O.3] DOC_FS10  ||
/** # Examples */                                                                                                    // | || [O.3] DOC_FS11  ||
/** */                                                                                                               // | || [O.3] DOC_FS12  ||
/** ``` */                                                                                                           // | || [O.3] DOC_FS13  ||
/** use omnicode_track0::scan::FixedStr; */                                                                          // | || [O.3] DOC_FS14  ||
/** let tag = FixedStr::<8>::from_checked_str("  OMNI  ", 1).unwrap(); */                                            // | || [O.3] DOC_FS15  ||
/** assert_eq!(tag.as_str(), "OMNI"); */                                                                             // | || [O.3] DOC_FS16  ||
/** assert_eq!(tag.len(), 4); */                                                                                     // | || [O.3] DOC_FS17  ||
/** assert!(!tag.is_empty()); */                                                                                     // | || [O.3] DOC_FS18  ||
/** assert!(FixedStr::<4>::from_checked_str("too_long", 2).is_err()); */                                             // | || [O.3] DOC_FS19  ||
/** ``` */                                                                                                           // | || [O.3] DOC_FS20  ||
#[repr(C)]                                                                                                           // | || [O.3] FS_REPR   ||
#[derive(Clone, Copy, Eq, PartialEq)]                                                                                // | || [O.3] FS_DRV    ||
pub struct FixedStr<const N: usize> {                                                                                // | || [O.3] FS_DEF    ||
    /** Raw ASCII byte storage padded with trailing zero bytes beyond `len`. */                                      // | || [O.3] FS_BYTESD ||
    pub bytes: [u8; N],                                                                                              // | || [O.3] FS_BYTES  ||
    /** Active byte length (`0..=N`, bounded by `u8::MAX`). */                                                       // | || [O.3] FS_LEND   ||
    pub len: u8,                                                                                                     // | || [O.3] FS_LEN    ||
}                                                                                                                    // | || [O.3] FS_END    ||
impl<const N: usize> FixedStr<N> {                                                                                   // | || [O.3] FS_IMPL   ||
    /** Creates an empty zero-filled fixed string usable in `const` contexts. */                                     // | || [O.3] FS_EMPD   ||
    #[inline]                                                                                                        // | || [O.3] FS_EMPI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_EMPM   ||
    pub const fn empty() -> Self { Self { bytes: [0u8; N], len: 0 } }                                                // | || [O.3] FS_EMP    ||
    /** Builds a `FixedStr` from `&str`, truncating cleanly at `N` (or `255`) bytes. */                              // | || [O.3] FS_TRND   ||
    #[must_use]                                                                                                      // | || [O.3] FS_TRNM   ||
    pub const fn from_str_trunc(s: &str) -> Self {                                                                   // | || [O.3] FS_TRN    ||
        let raw = s.as_bytes();                                                                                      // | || [O.3] FS_RAW    ||
        // Cap both N and u8::MAX so `limit as u8` never wraps silently.                                             // | || [O.3] FS_WHY1   ||
        let cap = if N < 255 { N } else { 255 };                                                                     // | || [O.3] FS_CAP    ||
        let limit = if raw.len() < cap { raw.len() } else { cap };                                                   // | || [O.3] FS_LIM    ||
        let mut out = [0u8; N];                                                                                      // | || [O.3] FS_OUT    ||
        let mut i = 0;                                                                                               // | || [O.3] FS_I      ||
        while i < limit { out[i] = raw[i]; i += 1; }                                                                 // | || [O.3] FS_LP     ||
        Self { bytes: out, len: limit as u8 }                                                                        // | || [O.3] FS_RET    ||
    }                                                                                                                // | || [O.3] FS_TRNE   ||
    /** Trims `s` and validates non-empty length within `min(N, 255)` bytes. */                                      // | || [O.3] FS_CHKD1  ||
    /** */                                                                                                           // | || [O.3] DOC_CHK2  ||
    /** # Errors */                                                                                                  // | || [O.3] FS_CHKD2  ||
    /** Returns [`ScanError::InvalidField`] at `line` when empty or exceeding `N`. */                                // | || [O.3] FS_CHKD3  ||
    pub fn from_checked_str(s: &str, line: usize) -> Result<Self, ScanError> {                                       // | || [O.3] FS_CHK    ||
        let trimmed = trim_ascii(s);                                                                                 // | || [O.3] FS_TRIM   ||
        let raw = trimmed.as_bytes();                                                                                // | || [O.3] FS_CRAW   ||
        if raw.is_empty() || raw.len() > N || raw.len() > u8::MAX as usize {                                         // | || [O.3] FS_BND    ||
            return Err(ScanError::InvalidField(line));                                                               // | || [O.3] FS_ERR    ||
        }                                                                                                            // | || [O.3] FS_EB     ||
        Ok(Self::from_str_trunc(trimmed))                                                                            // | || [O.3] FS_OK     ||
    }                                                                                                                // | || [O.3] FS_CHKE   ||
    /** Returns active byte count clamped defensively against capacity `N`. */                                       // | || [O.3] FS_LND    ||
    #[inline]                                                                                                        // | || [O.3] FS_LNI    ||
    #[must_use]                                                                                                      // | || [O.3] FS_LNM    ||
    pub const fn len(&self) -> usize {                                                                               // | || [O.3] FS_LNF    ||
        let n = self.len as usize;                                                                                   // | || [O.3] FS_LNV    ||
        if n < N { n } else { N }                                                                                    // | || [O.3] FS_LNC    ||
    }                                                                                                                // | || [O.3] FS_LNE    ||
    /** Returns `true` when zero active bytes are stored. */                                                         // | || [O.3] FS_ISMD   ||
    #[inline]                                                                                                        // | || [O.3] FS_ISMI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_ISMM   ||
    pub const fn is_empty(&self) -> bool { self.len() == 0 }                                                         // | || [O.3] FS_ISM    ||
    /** Returns the active byte slice (`&bytes[..len]`). */                                                          // | || [O.3] FS_ABSD   ||
    #[inline]                                                                                                        // | || [O.3] FS_ABSI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_ABSM   ||
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len()] }                                                    // | || [O.3] FS_ABS    ||
    /** Returns the active UTF-8/ASCII `&str` view (falling back to `""` on corrupt bytes). */                       // | || [O.3] FS_STRD   ||
    #[inline]                                                                                                        // | || [O.3] FS_STRI   ||
    #[must_use]                                                                                                      // | || [O.3] FS_STRM   ||
    pub fn as_str(&self) -> &str { str::from_utf8(self.as_bytes()).unwrap_or("") }                                   // | || [O.3] FS_STR    ||
}                                                                                                                    // | || [O.3] FS_IMPLE  ||
impl<const N: usize> Default for FixedStr<N> {                                                                       // | || [O.3] FS_DEFD   ||
    fn default() -> Self { Self::empty() }                                                                           // | || [O.3] FS_DEF    ||
}                                                                                                                    // | || [O.3] FS_DEFE   ||
impl<const N: usize> fmt::Debug for FixedStr<N> {                                                                    // | || [O.3] FS_DBGD   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", self.as_str()) }                    // | || [O.3] FS_DBG    ||
}                                                                                                                    // | || [O.3] FS_DBGE   ||
impl<const N: usize> fmt::Display for FixedStr<N> {                                                                  // | || [O.3] FS_DSPD   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }                          // | || [O.3] FS_DSP    ||
}                                                                                                                    // | || [O.3] FS_DSPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: ScanError, TabletRow, Provenance Types & DataIdentity | Z=0 SURFACE ]----------------------------------+ || [O.4] Z=0 BOX   ||
/** Deterministic scanner and structural validation errors mapped to Track 0 traps. */                               // | || [O.4] DOC_SE1   ||
/** */                                                                                                               // | || [O.4] DOC_SE2   ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.4] DOC_SE3   ||
/** Pinpoints the exact line and reason a blueprint sheet failed validation instead */                               // | || [O.4] DOC_SE4   ||
/** of crashing or silently guessing past broken columns. */                                                         // | || [O.4] DOC_SE5   ||
/** */                                                                                                               // | || [O.4] DOC_SE6   ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [O.4] DOC_SE7   ||
/** Maps every parser failure deterministically onto Tryte5 trap sentinels (`0xF3` HALT, */                          // | || [O.4] DOC_SE8   ||
/** `0xF9` TRAP_BOUNDS, `0xFB` TRAP_PARITY_CRC) via [`ScanError::trap_sentinel`]. */                                 // | || [O.4] DOC_SE9   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SE_DRV    ||
pub enum ScanError {                                                                                                 // | || [O.4] SE_DEF    ||
    /** Non-ASCII or disallowed control byte found at 1-based line number. */                                        // | || [O.4] SE_NA_D   ||
    NonAscii(usize),                                                                                                 // | || [O.4] SE_NA     ||
    /** Executable shebang `#!` or missing W^X passivity lock in `.tablet` data. */                                  // | || [O.4] SE_WX_D   ||
    ExecutableViolation(usize),                                                                                      // | || [O.4] SE_WX     ||
    /** Outer vault line length not in `{100, 140, 143}` or missing collider walls. */                               // | || [O.4] SE_WF_D   ||
    WallFracture(usize),                                                                                             // | || [O.4] SE_WF     ||
    /** Solid central pillar (`122` in 143-col, `119` in 140, or `76` in 100) shifted. */                            // | || [O.4] SE_PF_D   ||
    PillarFracture(usize),                                                                                           // | || [O.4] SE_PF     ||
    /** Malformed or out-of-range decimal integer at line number. */                                                 // | || [O.4] SE_IN_D   ||
    InvalidNumber(usize),                                                                                            // | || [O.4] SE_IN     ||
    /** Malformed or out-of-range `0xNN` hexadecimal integer at line number. */                                      // | || [O.4] SE_IH_D   ||
    InvalidHex(usize),                                                                                               // | || [O.4] SE_IH     ||
    /** Invalid boolean token (`true`/`false`) at line number. */                                                    // | || [O.4] SE_IB_D   ||
    InvalidBool(usize),                                                                                              // | || [O.4] SE_IB     ||
    /** Missing, empty, over-long, or unrecognized field value at line number. */                                    // | || [O.4] SE_IF_D   ||
    InvalidField(usize),                                                                                             // | || [O.4] SE_IF     ||
    /** Expected `BLOCK N` missing or non-monotonic in vault order. */                                               // | || [O.4] SE_MB_D   ||
    MissingBlock(u8),                                                                                                // | || [O.4] SE_MB     ||
    /** Parsed section record count differed from canonical ABI requirement. */                                      // | || [O.4] SE_CM_D   ||
    CountMismatch {                                                                                                  // | || [O.4] SE_CM     ||
        /** Expected item count locked by ABI. */                                                                    // | || [O.4] SE_EXPD   ||
        expected: usize,                                                                                             // | || [O.4] SE_EXP    ||
        /** Observed item count parsed from input. */                                                                // | || [O.4] SE_FNDD   ||
        found: usize,                                                                                                // | || [O.4] SE_FND    ||
    },                                                                                                               // | || [O.4] SE_CME    ||
    /** Structural invariant, contiguity, or `.toml`/`.tablet` parity breach. */                                     // | || [O.4] SE_PM_D   ||
    ParityMismatch,                                                                                                  // | || [O.4] SE_PM     ||
}                                                                                                                    // | || [O.4] SE_END    ||
impl ScanError {                                                                                                     // | || [O.4] SE_IMPL   ||
    /** Maps each scanner error deterministically onto its Track 0 Tryte5 trap byte. */                              // | || [O.4] SE_TPD1   ||
    /** */                                                                                                           // | || [O.4] SE_TPD2   ||
    /** # Examples */                                                                                                // | || [O.4] SE_TPD3   ||
    /** */                                                                                                           // | || [O.4] SE_TPD4   ||
    /** ``` */                                                                                                       // | || [O.4] SE_TPD5   ||
    /** use omnicode_track0::scan::ScanError; */                                                                     // | || [O.4] SE_TPD6   ||
    /** assert_eq!(ScanError::ExecutableViolation(1).trap_sentinel(), 0xF3); */                                      // | || [O.4] SE_TPD7   ||
    /** assert_eq!(ScanError::WallFracture(4).trap_sentinel(), 0xF9); */                                             // | || [O.4] SE_TPD8   ||
    /** assert_eq!(ScanError::ParityMismatch.trap_sentinel(), 0xFB); */                                              // | || [O.4] SE_TPD9   ||
    /** ``` */                                                                                                       // | || [O.4] SE_TPD10  ||
    #[must_use]                                                                                                      // | || [O.4] SE_TPM    ||
    pub const fn trap_sentinel(self) -> u8 {                                                                         // | || [O.4] SE_TP     ||
        match self {                                                                                                 // | || [O.4] SE_M      ||
            Self::ExecutableViolation(_) | Self::MissingBlock(_) => TRAP_SENTINEL_HALT,                              // | || [O.4] SE_M1     ||
            Self::WallFracture(_) | Self::PillarFracture(_) | Self::InvalidField(_) => {                             // | || [O.4] SE_M2     ||
                TRAP_SENTINEL_BOUNDS                                                                                 // | || [O.4] SE_M2B    ||
            }                                                                                                        // | || [O.4] SE_M2E    ||
            Self::NonAscii(_)                                                                                        // | || [O.4] SE_M3A    ||
            | Self::InvalidNumber(_)                                                                                 // | || [O.4] SE_M3B    ||
            | Self::InvalidHex(_)                                                                                    // | || [O.4] SE_M3C    ||
            | Self::InvalidBool(_)                                                                                   // | || [O.4] SE_M3D    ||
            | Self::CountMismatch { .. }                                                                             // | || [O.4] SE_M3E    ||
            | Self::ParityMismatch => TRAP_SENTINEL_PARITY,                                                          // | || [O.4] SE_M3F    ||
        }                                                                                                            // | || [O.4] SE_ME     ||
    }                                                                                                                // | || [O.4] SE_TPE    ||
}                                                                                                                    // | || [O.4] SE_IE     ||
impl fmt::Display for ScanError {                                                                                    // | || [O.4] SE_DSPI   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {                                                       // | || [O.4] SE_DSPF   ||
        match self {                                                                                                 // | || [O.4] SE_DSPM   ||
            Self::NonAscii(ln) => write!(f, "non-ascii byte at line {ln}"),                                          // | || [O.4] SE_D01    ||
            Self::ExecutableViolation(ln) => write!(f, "executable #! violation at line {ln}"),                      // | || [O.4] SE_D02    ||
            Self::WallFracture(ln) => write!(f, "vault wall fracture at line {ln}"),                                 // | || [O.4] SE_D03    ||
            Self::PillarFracture(ln) => write!(f, "central pillar fracture at line {ln}"),                           // | || [O.4] SE_D04    ||
            Self::InvalidNumber(ln) => write!(f, "invalid decimal integer at line {ln}"),                            // | || [O.4] SE_D05    ||
            Self::InvalidHex(ln) => write!(f, "invalid hex integer at line {ln}"),                                   // | || [O.4] SE_D06    ||
            Self::InvalidBool(ln) => write!(f, "invalid boolean token at line {ln}"),                                // | || [O.4] SE_D07    ||
            Self::InvalidField(ln) => write!(f, "invalid or oversized field at line {ln}"),                          // | || [O.4] SE_D08    ||
            Self::MissingBlock(b) => write!(f, "missing or out-of-order BLOCK {b}"),                                 // | || [O.4] SE_D09    ||
            Self::CountMismatch { expected, found } => {                                                             // | || [O.4] SE_D10    ||
                write!(f, "record count mismatch: expected {expected}, found {found}")                               // | || [O.4] SE_D11    ||
            }                                                                                                        // | || [O.4] SE_D12    ||
            Self::ParityMismatch => f.write_str("cross-format ABI parity mismatch"),                                 // | || [O.4] SE_D13    ||
        }                                                                                                            // | || [O.4] SE_DSPE   ||
    }                                                                                                                // | || [O.4] SE_DSPFN  ||
}                                                                                                                    // | || [O.4] SE_DSPIE  ||
/** Borrowed slice view of a single validated `.tablet` body line. */                                                // | || [O.4] DOC_TR    ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] TR_DRV    ||
pub struct TabletRow<'a> {                                                                                           // | || [O.4] TR_DEF    ||
    /** 1-based source line number inside the `.tablet` file. */                                                     // | || [O.4] TR_LND    ||
    pub line_no: usize,                                                                                              // | || [O.4] TR_LN     ||
    /** Inner Court slice (120 B in 143-col, 117 B in 140-col, 75 B in 100-col). */                                  // | || [O.4] TR_IND    ||
    pub inner: &'a str,                                                                                              // | || [O.4] TR_IN     ||
    /** Outer Gutter slice (17 B in wide 143/140-col; 22 B in legacy 100-col). */                                    // | || [O.4] TR_GTD    ||
    pub gutter: &'a str,                                                                                             // | || [O.4] TR_GT     ||
}                                                                                                                    // | || [O.4] TR_END    ||
/** Declarative format from which an ABI record or table was loaded. */                                              // | || [O.4] DOC_SF    ||
#[repr(u8)]                                                                                                          // | || [O.4] SF_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SF_DRV    ||
pub enum SourceFormat {                                                                                              // | || [O.4] SF_DEF    ||
    /** Compile-time pinned constant structure inside Rust/C bedrock. */                                             // | || [O.4] SF_CD     ||
    Compiled = 0,                                                                                                    // | || [O.4] SF_C      ||
    /** Standard flat key-value `.toml` interchange manifest. */                                                     // | || [O.4] SF_TD     ||
    Toml = 1,                                                                                                        // | || [O.4] SF_T      ||
    /** Geometric Option A `143`-col, transitional `140`-col, or `100`-col vault. */                                 // | || [O.4] SF_BD     ||
    Tablet = 2,                                                                                                      // | || [O.4] SF_B      ||
}                                                                                                                    // | || [O.4] SF_END    ||
impl SourceFormat {                                                                                                  // | || [O.4] SF_IMPL   ||
    /** Returns a compact lowercase label (`"compiled"`, `"toml"`, `"tablet"`). */                                   // | || [O.4] SF_AGD    ||
    #[must_use]                                                                                                      // | || [O.4] SF_AGM    ||
    pub const fn as_tag(self) -> &'static str {                                                                      // | || [O.4] SF_AG     ||
        match self {                                                                                                 // | || [O.4] SF_AGB    ||
            Self::Compiled => "compiled",                                                                            // | || [O.4] SF_AGC    ||
            Self::Toml => "toml",                                                                                    // | || [O.4] SF_AGT    ||
            Self::Tablet => "tablet",                                                                                // | || [O.4] SF_AGT2   ||
        }                                                                                                            // | || [O.4] SF_AGME   ||
    }                                                                                                                // | || [O.4] SF_AGE    ||
}                                                                                                                    // | || [O.4] SF_IE     ||
/** Spatial region within a source artifact where a record originated. */                                            // | || [O.4] DOC_SZ    ||
#[repr(u8)]                                                                                                          // | || [O.4] SZ_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SZ_DRV    ||
pub enum SourceZone {                                                                                                // | || [O.4] SZ_DEF    ||
    /** Whole-file span or compiled constant source. */                                                              // | || [O.4] SZ_WD     ||
    WholeFile = 0,                                                                                                   // | || [O.4] SZ_W      ||
    /** TOML `[section]` or `[[array]]` table span. */                                                               // | || [O.4] SZ_TD     ||
    TomlSection = 1,                                                                                                 // | || [O.4] SZ_T      ||
    /** `.tablet` Inner Court zone (`cols 3..119` Sovereign or `2..76` legacy). */                                   // | || [O.4] SZ_ID     ||
    TabletInner = 2,                                                                                                 // | || [O.4] SZ_I      ||
    /** Combined `.tablet` Inner Court plus Outer Gutter zone. */                                                    // | || [O.4] SZ_IGD    ||
    TabletInnerAndGutter = 3,                                                                                        // | || [O.4] SZ_IG     ||
}                                                                                                                    // | || [O.4] SZ_END    ||
impl SourceZone {                                                                                                    // | || [O.4] SZ_IMPL   ||
    /** Returns a compact ASCII descriptor for playtest and audit reports. */                                        // | || [O.4] SZ_AGD    ||
    #[must_use]                                                                                                      // | || [O.4] SZ_AGM    ||
    pub const fn as_tag(self) -> &'static str {                                                                      // | || [O.4] SZ_AG     ||
        match self {                                                                                                 // | || [O.4] SZ_AGB    ||
            Self::WholeFile => "file",                                                                               // | || [O.4] SZ_AG0    ||
            Self::TomlSection => "section",                                                                          // | || [O.4] SZ_AG1    ||
            Self::TabletInner => "inner",                                                                            // | || [O.4] SZ_AG2    ||
            Self::TabletInnerAndGutter => "inner+gutter",                                                            // | || [O.4] SZ_AG3    ||
        }                                                                                                            // | || [O.4] SZ_AGME   ||
    }                                                                                                                // | || [O.4] SZ_AGE    ||
}                                                                                                                    // | || [O.4] SZ_IE     ||
/** Fixed zero-heap coordinate pinning *where* a decoded record came from. */                                        // | || [O.4] DOC_SO1   ||
/** */                                                                                                               // | || [O.4] DOC_SO2   ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [O.4] DOC_SO3   ||
/** Tells builders the exact block, room, and line span where any ABI record lived on disk. */                       // | || [O.4] DOC_SO4   ||
/** */                                                                                                               // | || [O.4] DOC_SO5   ||
/** # Examples */                                                                                                    // | || [O.4] DOC_SO6   ||
/** */                                                                                                               // | || [O.4] DOC_SO7   ||
/** ``` */                                                                                                           // | || [O.4] DOC_SO8   ||
/** use omnicode_track0::scan::{SourceFormat, SourceOrigin, SourceZone}; */                                          // | || [O.4] DOC_SO9   ||
/** let mut orig = SourceOrigin::toml_span(42, 42); */                                                               // | || [O.4] DOC_SO10  ||
/** orig.record_line(47); */                                                                                         // | || [O.4] DOC_SO11  ||
/** assert_eq!(orig.format, SourceFormat::Toml); */                                                                  // | || [O.4] DOC_SO12  ||
/** assert_eq!(orig.zone, SourceZone::TomlSection); */                                                               // | || [O.4] DOC_SO13  ||
/** assert_eq!((orig.line_start, orig.line_end), (42, 47)); */                                                       // | || [O.4] DOC_SO14  ||
/** ``` */                                                                                                           // | || [O.4] DOC_SO15  ||
#[repr(C)]                                                                                                           // | || [O.4] SO_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] SO_DRV    ||
pub struct SourceOrigin {                                                                                            // | || [O.4] SO_DEF    ||
    /** Source file representation (`Compiled`, `Toml`, `Tablet`). */                                                // | || [O.4] SO_FD     ||
    pub format: SourceFormat,                                                                                        // | || [O.4] SO_F      ||
    /** Spatial zone within that format (`TomlSection`, `TabletInner`, etc.). */                                     // | || [O.4] SO_ZD     ||
    pub zone: SourceZone,                                                                                            // | || [O.4] SO_Z      ||
    /** `1..=5` structural block number inside `.tablet` vaults (`0` for TOML). */                                   // | || [O.4] SO_BD     ||
    pub block: u8,                                                                                                   // | || [O.4] SO_B      ||
    /** Major chamber coordinate in `ROOM X.Y` (`0` for TOML). */                                                    // | || [O.4] SO_RMD    ||
    pub room_major: u8,                                                                                              // | || [O.4] SO_RM     ||
    /** Minor chamber coordinate in `ROOM X.Y` (`0` for TOML). */                                                    // | || [O.4] SO_RND    ||
    pub room_minor: u8,                                                                                              // | || [O.4] SO_RN     ||
    /** First 1-based source line number (`0` when unset/compiled). */                                               // | || [O.4] SO_LSD    ||
    pub line_start: u16,                                                                                             // | || [O.4] SO_LS     ||
    /** Last 1-based source line number (`0` when unset/compiled). */                                                // | || [O.4] SO_LED    ||
    pub line_end: u16,                                                                                               // | || [O.4] SO_LE     ||
}                                                                                                                    // | || [O.4] SO_END    ||
impl SourceOrigin {                                                                                                  // | || [O.4] SO_IMPL   ||
    /** Constructs an empty zeroed origin stamped with `format`. */                                                  // | || [O.4] SO_EMD    ||
    #[must_use]                                                                                                      // | || [O.4] SO_EMM    ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [O.4] SO_EM     ||
        Self {                                                                                                       // | || [O.4] SO_EMS    ||
            format,                                                                                                  // | || [O.4] SO_EMF    ||
            zone: SourceZone::WholeFile,                                                                             // | || [O.4] SO_EMZ    ||
            block: 0,                                                                                                // | || [O.4] SO_EMB    ||
            room_major: 0,                                                                                           // | || [O.4] SO_EMRJ   ||
            room_minor: 0,                                                                                           // | || [O.4] SO_EMRN   ||
            line_start: 0,                                                                                           // | || [O.4] SO_EMLS   ||
            line_end: 0,                                                                                             // | || [O.4] SO_EMLE   ||
        }                                                                                                            // | || [O.4] SO_EMSE   ||
    }                                                                                                                // | || [O.4] SO_EME    ||
    /** Constructs a compile-time constant provenance tag. */                                                        // | || [O.4] SO_CD     ||
    #[must_use]                                                                                                      // | || [O.4] SO_CMM    ||
    pub const fn compiled() -> Self { Self::empty(SourceFormat::Compiled) }                                          // | || [O.4] SO_C      ||
    /** Constructs a TOML section line span (`line_start..=line_end`). */                                            // | || [O.4] SO_TSD    ||
    #[must_use]                                                                                                      // | || [O.4] SO_TSM    ||
    pub const fn toml_span(start: usize, end: usize) -> Self {                                                       // | || [O.4] SO_TS     ||
        Self {                                                                                                       // | || [O.4] SO_TSS    ||
            format: SourceFormat::Toml,                                                                              // | || [O.4] SO_TSF    ||
            zone: SourceZone::TomlSection,                                                                           // | || [O.4] SO_TSZ    ||
            block: 0,                                                                                                // | || [O.4] SO_TSB    ||
            room_major: 0,                                                                                           // | || [O.4] SO_TSRJ   ||
            room_minor: 0,                                                                                           // | || [O.4] SO_TSRN   ||
            line_start: clamp_u16(start),                                                                            // | || [O.4] SO_TSLS   ||
            line_end: clamp_u16(end),                                                                                // | || [O.4] SO_TSLE   ||
        }                                                                                                            // | || [O.4] SO_TSSE   ||
    }                                                                                                                // | || [O.4] SO_TSE    ||
    /** Constructs a `.tablet` chamber line provenance coordinate. */                                                // | || [O.4] SO_TRD    ||
    #[must_use]                                                                                                      // | || [O.4] SO_TRM    ||
    pub const fn tablet_row(                                                                                         // | || [O.4] SO_TR     ||
        zone: SourceZone,                                                                                            // | || [O.4] SO_TRZ    ||
        block: u8,                                                                                                   // | || [O.4] SO_TRB    ||
        room_major: u8,                                                                                              // | || [O.4] SO_TRRJ   ||
        room_minor: u8,                                                                                              // | || [O.4] SO_TRRN   ||
        line_no: usize,                                                                                              // | || [O.4] SO_TRLN   ||
    ) -> Self {                                                                                                      // | || [O.4] SO_TRB2   ||
        let clamped = clamp_u16(line_no);                                                                            // | || [O.4] SO_TRCL   ||
        Self {                                                                                                       // | || [O.4] SO_TRS    ||
            format: SourceFormat::Tablet,                                                                            // | || [O.4] SO_TRF    ||
            zone,                                                                                                    // | || [O.4] SO_TRZF   ||
            block,                                                                                                   // | || [O.4] SO_TRBF   ||
            room_major,                                                                                              // | || [O.4] SO_TRJF   ||
            room_minor,                                                                                              // | || [O.4] SO_TRNF   ||
            line_start: clamped,                                                                                     // | || [O.4] SO_TRLS   ||
            line_end: clamped,                                                                                       // | || [O.4] SO_TRLE   ||
        }                                                                                                            // | || [O.4] SO_TRSE   ||
    }                                                                                                                // | || [O.4] SO_TRE    ||
    /** Widens `line_start..=line_end` monotonically as multi-line sections parse. */                                // | || [O.4] SO_RLD    ||
    pub fn record_line(&mut self, line_no: usize) {                                                                  // | || [O.4] SO_RL     ||
        let l = clamp_u16(line_no);                                                                                  // | || [O.4] SO_RLL    ||
        if self.line_start == 0 || l < self.line_start { self.line_start = l; }                                      // | || [O.4] SO_RL1    ||
        if l > self.line_end { self.line_end = l; }                                                                  // | || [O.4] SO_RL2    ||
    }                                                                                                                // | || [O.4] SO_RLE    ||
}                                                                                                                    // | || [O.4] SO_IE     ||
/** Saturating `usize -> u16` line counter helper (`no_std`-safe). */                                                // | || [O.4] CLAMP_D   ||
#[inline]                                                                                                            // | || [O.4] CLAMP_I   ||
#[must_use]                                                                                                          // | || [O.4] CLAMP_M   ||
pub const fn clamp_u16(v: usize) -> u16 {                                                                            // | || [O.4] CLAMP     ||
    if v > u16::MAX as usize { u16::MAX } else { v as u16 }                                                          // | || [O.4] CLAMP_B   ||
}                                                                                                                    // | || [O.4] CLAMP_E   ||
/** Unified `[schema]` identity extracted identically from TOML or Tablet twins. */                                  // | || [O.4] DOC_DI1   ||
/** */                                                                                                               // | || [O.4] DOC_DI2   ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [O.4] DOC_DI3   ||
/** Mirrors C `omnicode_data_identity_t` in `include/bedrock/scan.h`, pinning bounded */                             // | || [O.4] DOC_DI4   ||
/** buffers across TOML `[schema]` and `.tablet` `ROOM 2.1` pairs without heap copies. */                            // | || [O.4] DOC_DI5   ||
/** */                                                                                                               // | || [O.4] DOC_DI6   ||
/** # Examples */                                                                                                    // | || [O.4] DOC_DI7   ||
/** */                                                                                                               // | || [O.4] DOC_DI8   ||
/** ``` */                                                                                                           // | || [O.4] DOC_DI9   ||
/** use omnicode_track0::scan::{DataIdentity, FixedStr}; */                                                          // | || [O.4] DOC_DI10  ||
/** let mut a = DataIdentity::empty(); */                                                                            // | || [O.4] DOC_DI11  ||
/** a.rank = 0; */                                                                                                   // | || [O.4] DOC_DI12  ||
/** a.id = FixedStr::from_str_trunc("omnicode.t0"); */                                                               // | || [O.4] DOC_DI13  ||
/** let b = a; */                                                                                                    // | || [O.4] DOC_DI14  ||
/** assert!(a.same_contract(&b)); */                                                                                 // | || [O.4] DOC_DI15  ||
/** ``` */                                                                                                           // | || [O.4] DOC_DI16  ||
#[repr(C)]                                                                                                           // | || [O.4] DI_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] DI_DRV    ||
pub struct DataIdentity {                                                                                            // | || [O.4] DI_DEF    ||
    /** Schema identifier string (e.g. `omnicode.track0.data.abi.sentinels`). */                                     // | || [O.4] DI_IDD    ||
    pub id: FixedStr<SCHEMA_STR_CAP>,                                                                                // | || [O.4] DI_ID     ||
    /** Short symbolic contract name. */                                                                             // | || [O.4] DI_NMD    ||
    pub name: FixedStr<SCHEMA_STR_CAP>,                                                                              // | || [O.4] DI_NM     ||
    /** Architectural layer tag. */                                                                                  // | || [O.4] DI_LYD    ||
    pub layer: FixedStr<SCHEMA_LAYER_CAP>,                                                                           // | || [O.4] DI_LY     ||
    /** Contract version string (`0.1.3-dev`). */                                                                    // | || [O.4] DI_VRD    ||
    pub version: FixedStr<SCHEMA_VER_CAP>,                                                                           // | || [O.4] DI_VR     ||
    /** Track data rank (`0` for passive Rank 0; `255` when unset). */                                               // | || [O.4] DI_RKD    ||
    pub rank: u8,                                                                                                    // | || [O.4] DI_RK     ||
    /** Source provenance tracking where this identity was parsed. */                                                // | || [O.4] DI_ORD    ||
    pub origin: SourceOrigin,                                                                                        // | || [O.4] DI_OR     ||
}                                                                                                                    // | || [O.4] DI_END    ||
impl DataIdentity {                                                                                                  // | || [O.4] DI_IMPL   ||
    /** Creates an unset identity (`rank = 255`, matching C zero initializer). */                                    // | || [O.4] DI_EMD    ||
    #[must_use]                                                                                                      // | || [O.4] DI_EMM    ||
    pub const fn empty() -> Self {                                                                                   // | || [O.4] DI_EM     ||
        Self {                                                                                                       // | || [O.4] DI_EMS    ||
            id: FixedStr::empty(),                                                                                   // | || [O.4] DI_EMI    ||
            name: FixedStr::empty(),                                                                                 // | || [O.4] DI_EMN    ||
            layer: FixedStr::empty(),                                                                                // | || [O.4] DI_EML    ||
            version: FixedStr::empty(),                                                                              // | || [O.4] DI_EMV    ||
            rank: SCHEMA_RANK_UNSET,                                                                                 // | || [O.4] DI_EMR    ||
            origin: SourceOrigin::compiled(),                                                                        // | || [O.4] DI_EMO    ||
        }                                                                                                            // | || [O.4] DI_EMSE   ||
    }                                                                                                                // | || [O.4] DI_EME    ||
    /** Returns true when two identities agree on id, name, layer, version & rank. */                                // | || [O.4] DI_EQD    ||
    #[must_use]                                                                                                      // | || [O.4] DI_EQM    ||
    pub fn same_contract(&self, other: &Self) -> bool {                                                              // | || [O.4] DI_EQ     ||
        self.rank == other.rank                                                                                      // | || [O.4] DI_EQ1    ||
            && self.id == other.id                                                                                   // | || [O.4] DI_EQ2    ||
            && self.name == other.name                                                                               // | || [O.4] DI_EQ3    ||
            && self.layer == other.layer                                                                             // | || [O.4] DI_EQ4    ||
            && self.version == other.version                                                                         // | || [O.4] DI_EQ5    ||
    }                                                                                                                // | || [O.4] DI_EQE    ||
}                                                                                                                    // | || [O.4] DI_IE     ||
impl Default for DataIdentity {                                                                                      // | || [O.4] DI_DEFD   ||
    fn default() -> Self { Self::empty() }                                                                           // | || [O.4] DI_DEF    ||
}                                                                                                                    // | || [O.4] DI_DEFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets up fixed measuring rules, card frame sizes, and stop-error                        : || [O.5] HUMAN     ||
// ||   :   codes upfront before any byte is read from disk.                                                            : || [O.5] HUMAN2    ||
// ||   : For Systems Programmers & Architects: Locks #[repr(C)] POD layouts (FixedStr<N>,                              : || [O.5] ENGINE    ||
// ||   :   SourceOrigin, DataIdentity) and 143/140/100 indices to match C scan.h cleanly.                              : || [O.5] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_heap=true|repr_c=true|zero_unsafe=true                                       : || [O.6] PROMISE   ||
// ||   : Core-only primitives, 143/140/100 bounds, and DataIdentity aligned cleanly at t=0.                            : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | ASCII, Radix, Collider & Schema Identity                    || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] ASCII | [B.2] Radix | [B.3] TOML/Collider | [B.4] Schema Identity                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Scanner Cogs | Z=0 NAVIGATION MAP ]-----------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   7-Bit ASCII Validation, Byte Trimming & Token Splitting                                      | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Shared Decimal/Hex Radix (u8..u64, i8/i16), Bool & Range Decoders                            | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Quote-Aware TOML, 143/140/100 Collider, Room Check & Block/Room Markers                      | || [B.0] COG_3     ||
// || | - [B.4] [Square]   Cross-Format Schema DataIdentity Extractors (.toml & .tablet)                                | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] 7-Bit Printable ASCII Validation & Whitespace Primitives | Z=0 COGS ]-------------------------+ || [B.1] Z=0 BOX   ||
/** Validates that `raw` contains strictly 7-bit printable ASCII plus `\n`, `\r`, `\t`. */                           // | || [B.1] DOC_VA1   ||
/** */                                                                                                               // | || [B.1] DOC_VA2   ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [B.1] DOC_VA3   ||
/** Rejects binary garbage upfront and names the exact 1-based line of the first bad byte. */                        // | || [B.1] DOC_VA4   ||
/** */                                                                                                               // | || [B.1] DOC_VA5   ||
/** # Errors */                                                                                                      // | || [B.1] DOC_VA6   ||
/** Returns [`ScanError::NonAscii`] carrying the 1-based line number of the first bad byte. */                       // | || [B.1] DOC_VA7   ||
/** */                                                                                                               // | || [B.1] DOC_VA8   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_VA9   ||
/** */                                                                                                               // | || [B.1] DOC_VA10  ||
/** ``` */                                                                                                           // | || [B.1] DOC_VA11  ||
/** use omnicode_track0::scan::{ScanError, validate_ascii}; */                                                       // | || [B.1] DOC_VA12  ||
/** assert_eq!(validate_ascii(b"line1\nline2"), Ok("line1\nline2")); */                                              // | || [B.1] DOC_VA13  ||
/** assert_eq!(validate_ascii(b"ok\n\xFF"), Err(ScanError::NonAscii(2))); */                                         // | || [B.1] DOC_VA14  ||
/** ``` */                                                                                                           // | || [B.1] DOC_VA15  ||
pub fn validate_ascii(raw: &[u8]) -> Result<&str, ScanError> {                                                       // | || [B.1] FN_VA     ||
    let mut line = 1usize;                                                                                           // | || [B.1] VA_LN     ||
    for &b in raw {                                                                                                  // | || [B.1] VA_LP     ||
        if b == b'\n' { line += 1; continue; }                                                                       // | || [B.1] VA_NL     ||
        if b != b'\r' && b != b'\t' && !(0x20..=0x7E).contains(&b) {                                                 // | || [B.1] VA_CHK    ||
            return Err(ScanError::NonAscii(line));                                                                   // | || [B.1] VA_ERR    ||
        }                                                                                                            // | || [B.1] VA_CB     ||
    }                                                                                                                // | || [B.1] VA_ENDL   ||
    // Every byte is already 7-bit ASCII; safe `from_utf8` preserves `zero_unsafe=true` at O(N).                     // | || [B.1] VA_WHY    ||
    str::from_utf8(raw).map_err(|_| ScanError::NonAscii(1))                                                          // | || [B.1] VA_RET    ||
}                                                                                                                    // | || [B.1] FN_VAE    ||
/** Strips a single trailing `\r` from CRLF line endings without allocating. */                                      // | || [B.1] DOC_CR1   ||
/** */                                                                                                               // | || [B.1] DOC_CR2   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_CR3   ||
/** ``` */                                                                                                           // | || [B.1] DOC_CR4   ||
/** assert_eq!(omnicode_track0::scan::strip_cr("hello\r"), "hello"); */                                              // | || [B.1] DOC_CR5   ||
/** ``` */                                                                                                           // | || [B.1] DOC_CR6   ||
#[inline]                                                                                                            // | || [B.1] CR_INL    ||
#[must_use]                                                                                                          // | || [B.1] CR_MU     ||
pub fn strip_cr(line: &str) -> &str {                                                                                // | || [B.1] FN_CR     ||
    line.strip_suffix('\r').unwrap_or(line)                                                                          // | || [B.1] CR_RET    ||
}                                                                                                                    // | || [B.1] FN_CRE    ||
/** Trims leading and trailing ASCII spaces, tabs, and `\r` in pure `core` byte indexing. */                         // | || [B.1] DOC_TRM1  ||
/** */                                                                                                               // | || [B.1] DOC_TRM2  ||
/** # Examples */                                                                                                    // | || [B.1] DOC_TRM3  ||
/** ``` */                                                                                                           // | || [B.1] DOC_TRM4  ||
/** assert_eq!(omnicode_track0::scan::trim_ascii(" \tOMNI\r "), "OMNI"); */                                          // | || [B.1] DOC_TRM5  ||
/** ``` */                                                                                                           // | || [B.1] DOC_TRM6  ||
#[inline]                                                                                                            // | || [B.1] TRM_INL   ||
#[must_use]                                                                                                          // | || [B.1] TRM_MU    ||
pub fn trim_ascii(s: &str) -> &str {                                                                                 // | || [B.1] FN_TRM    ||
    // Skipping strictly < 0x80 whitespace bytes guarantees `start..end` stays on UTF-8 char bounds.                 // | || [B.1] TRM_WHY   ||
    let b = s.as_bytes();                                                                                            // | || [B.1] TRM_B     ||
    let mut start = 0usize;                                                                                          // | || [B.1] TRM_ST    ||
    let mut end = b.len();                                                                                           // | || [B.1] TRM_EN    ||
    while start < end && matches!(b[start], b' ' | b'\t' | b'\r') { start += 1; }                                    // | || [B.1] TRM_L     ||
    while end > start && matches!(b[end - 1], b' ' | b'\t' | b'\r') { end -= 1; }                                    // | || [B.1] TRM_R     ||
    &s[start..end]                                                                                                   // | || [B.1] TRM_RET   ||
}                                                                                                                    // | || [B.1] FN_TRME   ||
/** Extracts the first non-whitespace token before any space, tab, `'('`, or `'|'`. */                               // | || [B.1] DOC_LT1   ||
/** */                                                                                                               // | || [B.1] DOC_LT2   ||
/** Mirrors `omni_leading_token` in `scan.h` so `.tablet` labels strip annotations cleanly. */                       // | || [B.1] DOC_LT3   ||
/** */                                                                                                               // | || [B.1] DOC_LT4   ||
/** # Examples */                                                                                                    // | || [B.1] DOC_LT5   ||
/** ``` */                                                                                                           // | || [B.1] DOC_LT6   ||
/** assert_eq!(omnicode_track0::scan::leading_token("  0 (passive) "), "0"); */                                      // | || [B.1] DOC_LT7   ||
/** ``` */                                                                                                           // | || [B.1] DOC_LT8   ||
#[inline]                                                                                                            // | || [B.1] LT_INL    ||
#[must_use]                                                                                                          // | || [B.1] LT_MU     ||
pub fn leading_token(s: &str) -> &str {                                                                              // | || [B.1] FN_LT     ||
    let t = trim_ascii(s);                                                                                           // | || [B.1] LT_T      ||
    match t.find([' ', '\t', '(', '|']) {                                                                            // | || [B.1] LT_M      ||
        Some(i) => trim_ascii(&t[..i]),                                                                              // | || [B.1] LT_S      ||
        None => t,                                                                                                   // | || [B.1] LT_N      ||
    }                                                                                                                // | || [B.1] LT_ME     ||
}                                                                                                                    // | || [B.1] FN_LTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Shared Radix (u8..u64, hex, i8/i16) & Boolean Decoders | Z=0 COGS ]-------------------------+ || [B.2] Z=0 BOX   ||
/** Decodes one ASCII hexadecimal nibble (`0..9`, `a..f`, `A..F`) into `0..=15`. */                                  // | || [B.2] DOC_HN1   ||
/** */                                                                                                               // | || [B.2] DOC_HN2   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_HN3   ||
/** ``` */                                                                                                           // | || [B.2] DOC_HN4   ||
/** use omnicode_track0::scan::hex_nibble; */                                                                        // | || [B.2] DOC_HN5   ||
/** assert_eq!(hex_nibble(b'f'), Some(15)); */                                                                       // | || [B.2] DOC_HN6   ||
/** assert_eq!(hex_nibble(b'G'), None); */                                                                           // | || [B.2] DOC_HN7   ||
/** ``` */                                                                                                           // | || [B.2] DOC_HN8   ||
#[inline]                                                                                                            // | || [B.2] HN_INL    ||
#[must_use]                                                                                                          // | || [B.2] HN_MU     ||
pub const fn hex_nibble(b: u8) -> Option<u8> {                                                                       // | || [B.2] FN_HN     ||
    match b {                                                                                                        // | || [B.2] HN_M      ||
        b'0'..=b'9' => Some(b - b'0'),                                                                               // | || [B.2] HN_09     ||
        b'a'..=b'f' => Some(b - b'a' + 10),                                                                          // | || [B.2] HN_AF     ||
        b'A'..=b'F' => Some(b - b'A' + 10),                                                                          // | || [B.2] HN_UP     ||
        _ => None,                                                                                                   // | || [B.2] HN_NONE   ||
    }                                                                                                                // | || [B.2] HN_ME     ||
}                                                                                                                    // | || [B.2] FN_HNE    ||
// Shared raw digit accumulator: avoids trimming so signed callers still reject `"- 5"`.                             // | || [B.2] PD_WHY    ||
fn parse_digits_u64(digits: &str, line: usize) -> Result<u64, ScanError> {                                           // | || [B.2] FN_PD     ||
    if digits.is_empty() { return Err(ScanError::InvalidNumber(line)); }                                             // | || [B.2] PD_EMP    ||
    let mut acc: u64 = 0;                                                                                            // | || [B.2] PD_ACC    ||
    for &b in digits.as_bytes() {                                                                                    // | || [B.2] PD_LP     ||
        if !b.is_ascii_digit() { return Err(ScanError::InvalidNumber(line)); }                                       // | || [B.2] PD_DG     ||
        acc = acc                                                                                                    // | || [B.2] PD_M1     ||
            .checked_mul(10)                                                                                         // | || [B.2] PD_M2     ||
            .and_then(|v| v.checked_add(u64::from(b - b'0')))                                                        // | || [B.2] PD_M3     ||
            .ok_or(ScanError::InvalidNumber(line))?;                                                                 // | || [B.2] PD_OVF    ||
    }                                                                                                                // | || [B.2] PD_LPE    ||
    Ok(acc)                                                                                                          // | || [B.2] PD_RET    ||
}                                                                                                                    // | || [B.2] FN_PDE    ||
/** Parses an overflow-checked unsigned 64-bit decimal integer after trimming whitespace. */                         // | || [B.2] DOC_U64A  ||
/** */                                                                                                               // | || [B.2] DOC_U64B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U64C  ||
/** Returns [`ScanError::InvalidNumber`] when empty, non-digit, or overflowing `u64::MAX`. */                        // | || [B.2] DOC_U64D  ||
/** */                                                                                                               // | || [B.2] DOC_U64E  ||
/** # Examples */                                                                                                    // | || [B.2] DOC_U64F  ||
/** ``` */                                                                                                           // | || [B.2] DOC_U64G  ||
/** assert_eq!(omnicode_track0::scan::parse_u64_dec(" 192000 ", 1), Ok(192_000)); */                                 // | || [B.2] DOC_U64H  ||
/** ``` */                                                                                                           // | || [B.2] DOC_U64I  ||
pub fn parse_u64_dec(s: &str, line: usize) -> Result<u64, ScanError> {                                               // | || [B.2] FN_U64    ||
    parse_digits_u64(trim_ascii(s), line)                                                                            // | || [B.2] U64_CALL  ||
}                                                                                                                    // | || [B.2] FN_U64E   ||
/** Parses an unsigned decimal `u32` (`0..=4294967295`). */                                                          // | || [B.2] DOC_U32A  ||
/** */                                                                                                               // | || [B.2] DOC_U32B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U32C  ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `u32::MAX`. */                                  // | || [B.2] DOC_U32D  ||
pub fn parse_u32_dec(s: &str, line: usize) -> Result<u32, ScanError> {                                               // | || [B.2] FN_U32    ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U32_V     ||
    u32::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                     // | || [B.2] U32_RET   ||
}                                                                                                                    // | || [B.2] FN_U32E   ||
/** Parses an unsigned decimal `u16` (`0..=65535`). */                                                               // | || [B.2] DOC_U16A  ||
/** */                                                                                                               // | || [B.2] DOC_U16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U16C  ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `u16::MAX`. */                                  // | || [B.2] DOC_U16D  ||
pub fn parse_u16_dec(s: &str, line: usize) -> Result<u16, ScanError> {                                               // | || [B.2] FN_U16    ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U16_V     ||
    u16::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                     // | || [B.2] U16_RET   ||
}                                                                                                                    // | || [B.2] FN_U16E   ||
/** Parses an unsigned decimal `u8` (`0..=255`). */                                                                  // | || [B.2] DOC_U8A   ||
/** */                                                                                                               // | || [B.2] DOC_U8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_U8C   ||
/** Returns [`ScanError::InvalidNumber`] when malformed or exceeding `255`. */                                       // | || [B.2] DOC_U8D   ||
/** */                                                                                                               // | || [B.2] DOC_U8E   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_U8F   ||
/** ``` */                                                                                                           // | || [B.2] DOC_U8G   ||
/** use omnicode_track0::scan::{ScanError, parse_u8_dec}; */                                                         // | || [B.2] DOC_U8H   ||
/** assert_eq!(parse_u8_dec("243", 1), Ok(243)); */                                                                  // | || [B.2] DOC_U8I   ||
/** assert_eq!(parse_u8_dec("256", 3), Err(ScanError::InvalidNumber(3))); */                                         // | || [B.2] DOC_U8J   ||
/** ``` */                                                                                                           // | || [B.2] DOC_U8K   ||
pub fn parse_u8_dec(s: &str, line: usize) -> Result<u8, ScanError> {                                                 // | || [B.2] FN_U8     ||
    let v = parse_u64_dec(s, line)?;                                                                                 // | || [B.2] U8_V      ||
    u8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                      // | || [B.2] U8_RET    ||
}                                                                                                                    // | || [B.2] FN_U8E    ||
/** Parses a signed decimal `i16` accepting an optional leading `+` or `-`. */                                       // | || [B.2] DOC_I16A  ||
/** */                                                                                                               // | || [B.2] DOC_I16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_I16C  ||
/** Returns [`ScanError::InvalidNumber`] on empty input, whitespace after sign, or overflow. */                      // | || [B.2] DOC_I16D  ||
/** */                                                                                                               // | || [B.2] DOC_I16E  ||
/** # Examples */                                                                                                    // | || [B.2] DOC_I16F  ||
/** ``` */                                                                                                           // | || [B.2] DOC_I16G  ||
/** assert_eq!(omnicode_track0::scan::parse_i16_dec("-32768", 1), Ok(i16::MIN)); */                                  // | || [B.2] DOC_I16H  ||
/** ``` */                                                                                                           // | || [B.2] DOC_I16I  ||
pub fn parse_i16_dec(s: &str, line: usize) -> Result<i16, ScanError> {                                               // | || [B.2] FN_I16    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] I16_T     ||
    let (neg, digits) = if let Some(rest) = t.strip_prefix('-') {                                                    // | || [B.2] I16_SG    ||
        (true, rest)                                                                                                 // | || [B.2] I16_MIN   ||
    } else if let Some(rest) = t.strip_prefix('+') {                                                                 // | || [B.2] I16_PLS   ||
        (false, rest)                                                                                                // | || [B.2] I16_PLV   ||
    } else {                                                                                                         // | || [B.2] I16_ELS   ||
        (false, t)                                                                                                   // | || [B.2] I16_POS   ||
    };                                                                                                               // | || [B.2] I16_SGE   ||
    let mag = parse_digits_u64(digits, line)?;                                                                       // | || [B.2] I16_MAG   ||
    // Widen to i32 before negation so `i16::MIN` (`32768`) succeeds without overflow.                               // | || [B.2] I16_WHY   ||
    let limit = if neg { 32_768 } else { i16::MAX as u64 };                                                          // | || [B.2] I16_LIM   ||
    if mag > limit { return Err(ScanError::InvalidNumber(line)); }                                                   // | || [B.2] I16_RNG   ||
    let signed = if neg { -(mag as i32) } else { mag as i32 };                                                       // | || [B.2] I16_SGN   ||
    i16::try_from(signed).map_err(|_| ScanError::InvalidNumber(line))                                                // | || [B.2] I16_RET   ||
}                                                                                                                    // | || [B.2] FN_I16E   ||
/** Parses a signed decimal `i8` (`-128..=127`) accepting optional `+` or `-`. */                                    // | || [B.2] DOC_I8A   ||
/** */                                                                                                               // | || [B.2] DOC_I8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_I8C   ||
/** Returns [`ScanError::InvalidNumber`] when malformed or outside `i8`. */                                          // | || [B.2] DOC_I8D   ||
/** */                                                                                                               // | || [B.2] DOC_I8E   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_I8F   ||
/** ``` */                                                                                                           // | || [B.2] DOC_I8G   ||
/** assert_eq!(omnicode_track0::scan::parse_i8_dec("-13", 1), Ok(-13)); */                                           // | || [B.2] DOC_I8H   ||
/** ``` */                                                                                                           // | || [B.2] DOC_I8I   ||
pub fn parse_i8_dec(s: &str, line: usize) -> Result<i8, ScanError> {                                                 // | || [B.2] FN_I8     ||
    let v = parse_i16_dec(s, line)?;                                                                                 // | || [B.2] I8_V      ||
    i8::try_from(v).map_err(|_| ScanError::InvalidNumber(line))                                                      // | || [B.2] I8_RET    ||
}                                                                                                                    // | || [B.2] FN_I8E    ||
// Shared hex parser enforcing explicit nibble cap (`1..=max_nibbles`) to reject `0x00FF` for u8.                    // | || [B.2] HB_WHY    ||
fn parse_hex_bounded(s: &str, max_nibbles: usize, line: usize) -> Result<u64, ScanError> {                           // | || [B.2] FN_HB     ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] HB_T      ||
    let body = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X"))                                                 // | || [B.2] HB_PFX    ||
        .ok_or(ScanError::InvalidHex(line))?;                                                                        // | || [B.2] HB_ERR    ||
    if body.is_empty() || body.len() > max_nibbles { return Err(ScanError::InvalidHex(line)); }                      // | || [B.2] HB_LEN    ||
    let mut val: u64 = 0;                                                                                            // | || [B.2] HB_ACC    ||
    for &b in body.as_bytes() {                                                                                      // | || [B.2] HB_LP     ||
        let nib = hex_nibble(b).ok_or(ScanError::InvalidHex(line))?;                                                 // | || [B.2] HB_NIB    ||
        val = (val << 4) | u64::from(nib);                                                                           // | || [B.2] HB_SHF    ||
    }                                                                                                                // | || [B.2] HB_LPE    ||
    Ok(val)                                                                                                          // | || [B.2] HB_RET    ||
}                                                                                                                    // | || [B.2] FN_HBE    ||
/** Parses a `0x`/`0X`-prefixed 64-bit hexadecimal integer (`1..=16` nibbles). */                                    // | || [B.2] DOC_H64A  ||
/** */                                                                                                               // | || [B.2] DOC_H64B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H64C  ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>16` digits. */                             // | || [B.2] DOC_H64D  ||
pub fn parse_u64_hex(s: &str, line: usize) -> Result<u64, ScanError> {                                               // | || [B.2] FN_H64    ||
    parse_hex_bounded(s, 16, line)                                                                                   // | || [B.2] H64_CALL  ||
}                                                                                                                    // | || [B.2] FN_H64E   ||
/** Parses a `0x`/`0X`-prefixed 16-bit hexadecimal word (`1..=4` nibbles). */                                        // | || [B.2] DOC_H16A  ||
/** */                                                                                                               // | || [B.2] DOC_H16B  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H16C  ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>4` digits. */                              // | || [B.2] DOC_H16D  ||
pub fn parse_u16_hex(s: &str, line: usize) -> Result<u16, ScanError> {                                               // | || [B.2] FN_H16    ||
    let v = parse_hex_bounded(s, 4, line)?;                                                                          // | || [B.2] H16_V     ||
    u16::try_from(v).map_err(|_| ScanError::InvalidHex(line))                                                        // | || [B.2] H16_RET   ||
}                                                                                                                    // | || [B.2] FN_H16E   ||
/** Parses a `0x`/`0X`-prefixed 8-bit hexadecimal byte (`1..=2` nibbles, e.g. `0xF3`). */                            // | || [B.2] DOC_H8A   ||
/** */                                                                                                               // | || [B.2] DOC_H8B   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_H8C   ||
/** Returns [`ScanError::InvalidHex`] on missing prefix, bad nibble, or `>2` digits. */                              // | || [B.2] DOC_H8D   ||
/** */                                                                                                               // | || [B.2] DOC_H8E   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_H8F   ||
/** ``` */                                                                                                           // | || [B.2] DOC_H8G   ||
/** use omnicode_track0::scan::{ScanError, parse_u8_hex}; */                                                         // | || [B.2] DOC_H8H   ||
/** assert_eq!(parse_u8_hex("0xF3", 1), Ok(0xF3)); */                                                                // | || [B.2] DOC_H8I   ||
/** assert_eq!(parse_u8_hex("0x00F3", 2), Err(ScanError::InvalidHex(2))); */                                         // | || [B.2] DOC_H8J   ||
/** ``` */                                                                                                           // | || [B.2] DOC_H8K   ||
pub fn parse_u8_hex(s: &str, line: usize) -> Result<u8, ScanError> {                                                 // | || [B.2] FN_H8     ||
    let v = parse_hex_bounded(s, 2, line)?;                                                                          // | || [B.2] H8_V      ||
    u8::try_from(v).map_err(|_| ScanError::InvalidHex(line))                                                         // | || [B.2] H8_RET    ||
}                                                                                                                    // | || [B.2] FN_H8E    ||
/** Parses strict lowercase ASCII boolean literals `"true"` or `"false"`. */                                         // | || [B.2] DOC_BLA   ||
/** */                                                                                                               // | || [B.2] DOC_BLB   ||
/** # Errors */                                                                                                      // | || [B.2] DOC_BLC   ||
/** Returns [`ScanError::InvalidBool`] for any token other than `"true"` or `"false"`. */                            // | || [B.2] DOC_BLD   ||
/** */                                                                                                               // | || [B.2] DOC_BLE   ||
/** # Examples */                                                                                                    // | || [B.2] DOC_BLF   ||
/** ``` */                                                                                                           // | || [B.2] DOC_BLG   ||
/** assert_eq!(omnicode_track0::scan::parse_bool_ascii(" false ", 1), Ok(false)); */                                 // | || [B.2] DOC_BLH   ||
/** ``` */                                                                                                           // | || [B.2] DOC_BLI   ||
pub fn parse_bool_ascii(s: &str, line: usize) -> Result<bool, ScanError> {                                           // | || [B.2] FN_BL     ||
    match trim_ascii(s) {                                                                                            // | || [B.2] BL_M      ||
        "true" => Ok(true),                                                                                          // | || [B.2] BL_T      ||
        "false" => Ok(false),                                                                                        // | || [B.2] BL_F      ||
        _ => Err(ScanError::InvalidBool(line)),                                                                      // | || [B.2] BL_ERR    ||
    }                                                                                                                // | || [B.2] BL_ME     ||
}                                                                                                                    // | || [B.2] FN_BLE    ||
/** Parses an inclusive `u8` band formatted as `A..B` (for example `243..255`). */                                   // | || [B.2] DOC_RNGA  ||
/** */                                                                                                               // | || [B.2] DOC_RNGB  ||
/** # Errors */                                                                                                      // | || [B.2] DOC_RNGC  ||
/** Returns [`ScanError::InvalidField`] without `..`, or `InvalidNumber` on bad bounds. */                           // | || [B.2] DOC_RNGD  ||
/** */                                                                                                               // | || [B.2] DOC_RNGE  ||
/** # Examples */                                                                                                    // | || [B.2] DOC_RNGF  ||
/** ``` */                                                                                                           // | || [B.2] DOC_RNGG  ||
/** assert_eq!(omnicode_track0::scan::parse_u8_range("243..255", 1), Ok((243, 255))); */                             // | || [B.2] DOC_RNGH  ||
/** ``` */                                                                                                           // | || [B.2] DOC_RNGI  ||
pub fn parse_u8_range(s: &str, line: usize) -> Result<(u8, u8), ScanError> {                                         // | || [B.2] FN_RNG    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] RNG_T     ||
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line))?;                                    // | || [B.2] RNG_SP    ||
    Ok((parse_u8_dec(left, line)?, parse_u8_dec(right, line)?))                                                      // | || [B.2] RNG_RET   ||
}                                                                                                                    // | || [B.2] FN_RNGE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} TOML Helpers, 143/140/100 Collider & Room Validation | Z=0 COGS ]-----------------------------+ || [B.3] Z=0 BOX   ||
/** Removes trailing `#` comments while preserving `#` inside double quotes. */                                      // | || [B.3] DOC_TC1   ||
/** */                                                                                                               // | || [B.3] DOC_TC2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_TC3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_TC4   ||
/** assert_eq!(omnicode_track0::scan::strip_toml_comment("k = \"a#b\" # drop"), "k = \"a#b\" "); */                  // | || [B.3] DOC_TC5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_TC6   ||
#[must_use]                                                                                                          // | || [B.3] TC_MU     ||
pub fn strip_toml_comment(line: &str) -> &str {                                                                      // | || [B.3] FN_TC     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.3] TC_B      ||
    let mut in_quotes = false;                                                                                       // | || [B.3] TC_Q      ||
    let mut escaped = false;                                                                                         // | || [B.3] TC_E      ||
    for (idx, &b) in bytes.iter().enumerate() {                                                                      // | || [B.3] TC_LP     ||
        if escaped { escaped = false; continue; }                                                                    // | || [B.3] TC_EF     ||
        if b == b'\\' && in_quotes { escaped = true; continue; }                                                     // | || [B.3] TC_BS     ||
        if b == b'"' { in_quotes = !in_quotes; continue; }                                                           // | || [B.3] TC_QT     ||
        if b == b'#' && !in_quotes { return &line[..idx]; }                                                          // | || [B.3] TC_CT     ||
    }                                                                                                                // | || [B.3] TC_LPE    ||
    line                                                                                                             // | || [B.3] TC_RET    ||
}                                                                                                                    // | || [B.3] FN_TCE    ||
/** Splits a trimmed TOML assignment `key = value` into `(key, value)`. */                                           // | || [B.3] DOC_KV1   ||
/** */                                                                                                               // | || [B.3] DOC_KV2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_KV3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_KV4   ||
/** assert_eq!(omnicode_track0::scan::parse_toml_kv("rank = 0 # lock"), Some(("rank", "0"))); */                     // | || [B.3] DOC_KV5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_KV6   ||
#[must_use]                                                                                                          // | || [B.3] KV_MU     ||
pub fn parse_toml_kv(line: &str) -> Option<(&str, &str)> {                                                           // | || [B.3] FN_KV     ||
    let clean = trim_ascii(strip_toml_comment(line));                                                                // | || [B.3] KV_CL     ||
    if clean.is_empty() || clean.starts_with('[') { return None; }                                                   // | || [B.3] KV_EMP    ||
    let (k, v) = clean.split_once('=')?;                                                                             // | || [B.3] KV_SP     ||
    let key = trim_ascii(k);                                                                                         // | || [B.3] KV_K      ||
    let val = trim_ascii(v);                                                                                         // | || [B.3] KV_V      ||
    if key.is_empty() { return None; }                                                                               // | || [B.3] KV_EK     ||
    Some((key, val))                                                                                                 // | || [B.3] KV_RET    ||
}                                                                                                                    // | || [B.3] FN_KVE    ||
/** Unquotes a single-line double-quoted TOML string value (`"..."`). */                                             // | || [B.3] DOC_UQ1   ||
/** */                                                                                                               // | || [B.3] DOC_UQ2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_UQ3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_UQ4   ||
/** assert_eq!(omnicode_track0::scan::unquote_toml_str(" \"rev5\" "), Some("rev5")); */                              // | || [B.3] DOC_UQ5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_UQ6   ||
#[inline]                                                                                                            // | || [B.3] UQ_INL    ||
#[must_use]                                                                                                          // | || [B.3] UQ_MU     ||
pub fn unquote_toml_str(v: &str) -> Option<&str> {                                                                   // | || [B.3] FN_UQ     ||
    trim_ascii(v).strip_prefix('"')?.strip_suffix('"')                                                               // | || [B.3] UQ_RET    ||
}                                                                                                                    // | || [B.3] FN_UQE    ||
// Shared collider: wide `143`/`140`-col uses `||` (w=2); legacy 100-col uses `|` (w=1).                             // | || [B.3] COL_WHY   ||
fn collide_vault_tier(                                                                                               // | || [B.3] FN_COL1   ||
    line: &str,                                                                                                      // | || [B.3] FN_COL2   ||
    line_no: usize,                                                                                                  // | || [B.3] FN_COL3   ||
    cols: usize,                                                                                                     // | || [B.3] FN_COL4   ||
    pillar: usize,                                                                                                   // | || [B.3] FN_COL5   ||
    wall_w: usize,                                                                                                   // | || [B.3] FN_COL6   ||
) -> Result<Option<TabletRow<'_>>, ScanError> {                                                                      // | || [B.3] FN_COL7   ||
    let b = line.as_bytes();                                                                                         // | || [B.3] COL_B     ||
    if b[0] == b'+' && b[cols - 1] == b'+' {                                                                         // | || [B.3] COL_BDR   ||
        let is_cap = b[1..cols - 1].iter().all(|&c| c == b'=');                                                      // | || [B.3] COL_CAP   ||
        let is_div = b[pillar] == b'+'                                                                               // | || [B.3] COL_DV1   ||
            && b[1..pillar].iter().all(|&c| c == b'=')                                                               // | || [B.3] COL_DV2   ||
            && b[pillar + 1..cols - 1].iter().all(|&c| c == b'=');                                                   // | || [B.3] COL_DV3   ||
        if !is_cap && !is_div { return Err(ScanError::PillarFracture(line_no)); }                                    // | || [B.3] COL_BAD   ||
        return Ok(None);                                                                                             // | || [B.3] COL_NON   ||
    }                                                                                                                // | || [B.3] COL_BE    ||
    if b[..wall_w] != b[cols - wall_w..] || !b[..wall_w].iter().all(|&c| c == b'|') {                                // | || [B.3] COL_WL    ||
        return Err(ScanError::WallFracture(line_no));                                                                // | || [B.3] COL_WE    ||
    }                                                                                                                // | || [B.3] COL_WLE   ||
    if !b[pillar..pillar + wall_w].iter().all(|&c| c == b'|') {                                                      // | || [B.3] COL_PL    ||
        return Err(ScanError::PillarFracture(line_no));                                                              // | || [B.3] COL_PE    ||
    }                                                                                                                // | || [B.3] COL_PLE   ||
    Ok(Some(TabletRow {                                                                                              // | || [B.3] COL_OK    ||
        line_no,                                                                                                     // | || [B.3] COL_LN    ||
        inner: &line[wall_w..pillar],                                                                                // | || [B.3] COL_IN    ||
        gutter: &line[pillar + wall_w..cols - wall_w],                                                               // | || [B.3] COL_GT    ||
    }))                                                                                                              // | || [B.3] COL_OKE   ||
}                                                                                                                    // | || [B.3] FN_COLE   ||
/** Validates Option A `143`-col, transitional `140`-col, or legacy `100`-col `.tablet` rows. */                     // | || [B.3] DOC_VT1   ||
/** */                                                                                                               // | || [B.3] DOC_VT2   ||
/** ### For Everyday Builders & Non-Programmers */                                                                   // | || [B.3] DOC_VT3   ||
/** Checks that outer walls, central pillar, and right margin align before parsing any cell. */                      // | || [B.3] DOC_VT4   ||
/** */                                                                                                               // | || [B.3] DOC_VT5   ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [B.3] DOC_VT6   ||
/** Cap/divider borders yield `Ok(None)`; body rows slice Inner Court and Outer Gutter in-place. */                  // | || [B.3] DOC_VT7   ||
/** */                                                                                                               // | || [B.3] DOC_VT8   ||
/** # Errors */                                                                                                      // | || [B.3] DOC_VT9   ||
/** Returns `ExecutableViolation`, `WallFracture`, or `PillarFracture` on fractured vaults. */                       // | || [B.3] DOC_VT10  ||
/** */                                                                                                               // | || [B.3] DOC_VT11  ||
/** # Examples */                                                                                                    // | || [B.3] DOC_VT12  ||
/** ``` */                                                                                                           // | || [B.3] DOC_VT13  ||
/** use omnicode_track0::scan::validate_tablet_line; */                                                              // | || [B.3] DOC_VT14  ||
/** let mut cap = [b'='; 143]; cap[0] = b'+'; cap[142] = b'+'; */                                                    // | || [B.3] DOC_VT15  ||
/** assert_eq!(validate_tablet_line(core::str::from_utf8(&cap).unwrap(), 1), Ok(None)); */                           // | || [B.3] DOC_VT16  ||
/** ``` */                                                                                                           // | || [B.3] DOC_VT17  ||
pub fn validate_tablet_line(line: &str, ln: usize) -> Result<Option<TabletRow<'_>>, ScanError> {                     // | || [B.3] FN_VT     ||
    let b = line.as_bytes();                                                                                         // | || [B.3] VT_B      ||
    if ln == 1 && b.starts_with(b"#!") { return Err(ScanError::ExecutableViolation(ln)); }                           // | || [B.3] VT_WX     ||
    if b.len() == TABLET_VAULT_COLS {                                                                                // | || [B.3] VT_143    ||
        return collide_vault_tier(line, ln, TABLET_VAULT_COLS, TABLET_PILLAR_IDX, 2);                                // | || [B.3] VT_C143   ||
    }                                                                                                                // | || [B.3] VT_143E   ||
    if b.len() == TABLET_TRANSITIONAL_COLS {                                                                         // | || [B.3] VT_140    ||
        return collide_vault_tier(                                                                                   // | || [B.3] VT_C140A  ||
            line, ln, TABLET_TRANSITIONAL_COLS, TABLET_TRANSITIONAL_PILLAR_IDX, 2,                                   // | || [B.3] VT_C140B  ||
        );                                                                                                           // | || [B.3] VT_C140C  ||
    }                                                                                                                // | || [B.3] VT_140E   ||
    if b.len() == TABLET_LEGACY_COLS {                                                                               // | || [B.3] VT_100    ||
        return collide_vault_tier(line, ln, TABLET_LEGACY_COLS, TABLET_LEGACY_PILLAR_IDX, 1);                        // | || [B.3] VT_C100   ||
    }                                                                                                                // | || [B.3] VT_100E   ||
    Err(ScanError::WallFracture(ln))                                                                                 // | || [B.3] VT_ERR    ||
}                                                                                                                    // | || [B.3] FN_VTE    ||
/** Verifies Inner Court breathing gutters and paired `+`/`|` room walls (`scan.h` parity). */                       // | || [B.3] DOC_VRR1  ||
/** */                                                                                                               // | || [B.3] DOC_VRR2  ||
/** # Examples */                                                                                                    // | || [B.3] DOC_VRR3  ||
/** ``` */                                                                                                           // | || [B.3] DOC_VRR4  ||
/** use omnicode_track0::scan::validate_tablet_room_row; */                                                          // | || [B.3] DOC_VRR5  ||
/** let mut row = [b' '; 120]; row[1] = b'|'; row[118] = b'|'; */                                                    // | || [B.3] DOC_VRR6  ||
/** assert!(validate_tablet_room_row(core::str::from_utf8(&row).unwrap())); */                                       // | || [B.3] DOC_VRR7  ||
/** ``` */                                                                                                           // | || [B.3] DOC_VRR8  ||
#[must_use]                                                                                                          // | || [B.3] VRR_MU    ||
pub fn validate_tablet_room_row(inner: &str) -> bool {                                                               // | || [B.3] FN_VRR    ||
    let b = inner.as_bytes();                                                                                        // | || [B.3] VRR_B     ||
    let ok_len = b.len() == TABLET_PILLAR_IDX - 2                                                                    // | || [B.3] VRR_L143  ||
        || b.len() == TABLET_TRANSITIONAL_PILLAR_IDX - 2                                                             // | || [B.3] VRR_L140  ||
        || b.len() == TABLET_LEGACY_PILLAR_IDX - 1;                                                                  // | || [B.3] VRR_L100  ||
    if !ok_len { return false; }                                                                                     // | || [B.3] VRR_LEN   ||
    if b[0] != b' ' || b[b.len() - 1] != b' ' { return false; }                                                      // | || [B.3] VRR_GUT   ||
    let right_wall = b.len() - 2;                                                                                    // | || [B.3] VRR_RW    ||
    match b[1] {                                                                                                     // | || [B.3] VRR_M     ||
        b'+' => b[right_wall] == b'+',                                                                               // | || [B.3] VRR_PLUS  ||
        b'|' => b[right_wall] == b'|',                                                                               // | || [B.3] VRR_BAR   ||
        _ => true,                                                                                                   // | || [B.3] VRR_OT    ||
    }                                                                                                                // | || [B.3] VRR_ME    ||
}                                                                                                                    // | || [B.3] FN_VRRE   ||
/** Splits a framed `.tablet` Inner Court table row into exactly `K` trimmed cells. */                               // | || [B.3] DOC_SP1   ||
/** */                                                                                                               // | || [B.3] DOC_SP2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_SP3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_SP4   ||
/** assert_eq!(omnicode_track0::scan::split_pipes::<2>("| a | b |"), Some(["a", "b"])); */                           // | || [B.3] DOC_SP5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_SP6   ||
#[must_use]                                                                                                          // | || [B.3] SP_MU     ||
pub fn split_pipes<const K: usize>(inner: &str) -> Option<[&str; K]> {                                               // | || [B.3] FN_SP     ||
    let body = trim_ascii(inner).strip_prefix('|')?.strip_suffix('|')?;                                              // | || [B.3] SP_BD     ||
    let mut cells = [""; K];                                                                                         // | || [B.3] SP_CL     ||
    let mut idx = 0usize;                                                                                            // | || [B.3] SP_IX     ||
    for part in body.split('|') {                                                                                    // | || [B.3] SP_LP     ||
        if idx >= K { return None; }                                                                                 // | || [B.3] SP_OV     ||
        cells[idx] = trim_ascii(part);                                                                               // | || [B.3] SP_AS     ||
        idx += 1;                                                                                                    // | || [B.3] SP_IN     ||
    }                                                                                                                // | || [B.3] SP_LPE    ||
    if idx != K { return None; }                                                                                     // | || [B.3] SP_EX     ||
    Some(cells)                                                                                                      // | || [B.3] SP_RET    ||
}                                                                                                                    // | || [B.3] FN_SPE    ||
/** Extracts the trimmed text inside the first `[ ... ]` tag of an Outer Gutter slice. */                            // | || [B.3] DOC_EG1   ||
/** */                                                                                                               // | || [B.3] DOC_EG2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_EG3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_EG4   ||
/** assert_eq!(omnicode_track0::scan::extract_gutter_bracket(" [B3] TAG"), Some("B3")); */                           // | || [B.3] DOC_EG5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_EG6   ||
#[must_use]                                                                                                          // | || [B.3] EG_MU     ||
pub fn extract_gutter_bracket(gutter: &str) -> Option<&str> {                                                        // | || [B.3] FN_EG     ||
    let start = gutter.find('[')?;                                                                                   // | || [B.3] EG_S      ||
    let rest = &gutter[start + 1..];                                                                                 // | || [B.3] EG_R      ||
    let end = rest.find(']')?;                                                                                       // | || [B.3] EG_E      ||
    Some(trim_ascii(&rest[..end]))                                                                                   // | || [B.3] EG_RET    ||
}                                                                                                                    // | || [B.3] FN_EGE    ||
/** Parses `BLOCK N:` monotonic block index (`1..=5`) from a block header row. */                                    // | || [B.3] DOC_BM1   ||
/** */                                                                                                               // | || [B.3] DOC_BM2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_BM3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_BM4   ||
/** assert_eq!(omnicode_track0::scan::parse_block_marker(" BLOCK 3: BODY "), Some(3)); */                            // | || [B.3] DOC_BM5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_BM6   ||
#[must_use]                                                                                                          // | || [B.3] BM_MU     ||
pub fn parse_block_marker(inner: &str) -> Option<u8> {                                                               // | || [B.3] FN_BM     ||
    let rest = trim_ascii(inner).strip_prefix("BLOCK ")?;                                                            // | || [B.3] BM_R      ||
    let b = rest.as_bytes();                                                                                         // | || [B.3] BM_B      ||
    if b.len() >= 2 && (b'1'..=b'5').contains(&b[0]) && b[1] == b':' {                                               // | || [B.3] BM_CHK    ||
        Some(b[0] - b'0')                                                                                            // | || [B.3] BM_OK     ||
    } else {                                                                                                         // | || [B.3] BM_ELS    ||
        None                                                                                                         // | || [B.3] BM_NO     ||
    }                                                                                                                // | || [B.3] BM_END    ||
}                                                                                                                    // | || [B.3] FN_BME    ||
/** Parses `ROOM X.Y:` chamber coordinate `(major, minor)` from Sovereign or legacy headers. */                      // | || [B.3] DOC_RM1   ||
/** */                                                                                                               // | || [B.3] DOC_RM2   ||
/** # Examples */                                                                                                    // | || [B.3] DOC_RM3   ||
/** ``` */                                                                                                           // | || [B.3] DOC_RM4   ||
/** assert_eq!(omnicode_track0::scan::parse_room_marker("| ROOM 3.2: EXEC"), Some((3, 2))); */                       // | || [B.3] DOC_RM5   ||
/** ``` */                                                                                                           // | || [B.3] DOC_RM6   ||
#[must_use]                                                                                                          // | || [B.3] RM_MU     ||
pub fn parse_room_marker(inner: &str) -> Option<(u8, u8)> {                                                          // | || [B.3] FN_RM     ||
    let t = trim_ascii(inner);                                                                                       // | || [B.3] RM_T      ||
    let after = t.strip_prefix('|').or_else(|| t.strip_prefix("+---["))                                              // | || [B.3] RM_A1     ||
        .or_else(|| t.strip_prefix("+ - ["))?;                                                                       // | || [B.3] RM_A2     ||
    let rest = trim_ascii(after).strip_prefix("ROOM ")?;                                                             // | || [B.3] RM_R      ||
    let b = rest.as_bytes();                                                                                         // | || [B.3] RM_B      ||
    if b.len() >= 4 && b[0].is_ascii_digit() && b[1] == b'.'                                                         // | || [B.3] RM_CHK1   ||
        && b[2].is_ascii_digit() && b[3] == b':' {                                                                   // | || [B.3] RM_CHK2   ||
        Some((b[0] - b'0', b[2] - b'0'))                                                                             // | || [B.3] RM_OK     ||
    } else {                                                                                                         // | || [B.3] RM_ELS    ||
        None                                                                                                         // | || [B.3] RM_NO     ||
    }                                                                                                                // | || [B.3] RM_END    ||
}                                                                                                                    // | || [B.3] FN_RME    ||
/** Enforces architectural invariant that `ROOM X.Y` sits inside `BLOCK X` (`1..=5`). */                             // | || [B.3] DOC_RMB1  ||
/** */                                                                                                               // | || [B.3] DOC_RMB2  ||
/** # Examples */                                                                                                    // | || [B.3] DOC_RMB3  ||
/** ``` */                                                                                                           // | || [B.3] DOC_RMB4  ||
/** assert!(omnicode_track0::scan::room_matches_block(2, 2)); */                                                     // | || [B.3] DOC_RMB5  ||
/** assert!(!omnicode_track0::scan::room_matches_block(2, 3)); */                                                    // | || [B.3] DOC_RMB6  ||
/** ``` */                                                                                                           // | || [B.3] DOC_RMB7  ||
#[inline]                                                                                                            // | || [B.3] RMB_INL   ||
#[must_use]                                                                                                          // | || [B.3] RMB_MU    ||
pub const fn room_matches_block(active_block: u8, room_major: u8) -> bool {                                          // | || [B.3] FN_RMB    ||
    active_block >= 1 && active_block <= 5 && room_major == active_block                                             // | || [B.3] RMB_RET   ||
}                                                                                                                    // | || [B.3] FN_RMBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [B.4] OPEN      ||
// || +---[ B.4: [Square] Cross-Format Schema DataIdentity Extractors (.toml & .tablet) | Z=0 COGS ]--------------------+ || [B.4] Z=0 BOX   ||
fn resolve_identity_text(v: &str, ln: usize, is_toml: bool) -> Result<&str, ScanError> {                             // | || [B.4] FN_RIT    ||
    if is_toml { unquote_toml_str(v).ok_or(ScanError::InvalidField(ln)) }                                            // | || [B.4] RIT_TOML  ||
    else { Ok(leading_token(v)) }                                                                                    // | || [B.4] RIT_TAB   ||
}                                                                                                                    // | || [B.4] FN_RITE   ||
fn apply_identity_pair(                                                                                              // | || [B.4] FN_AIP1   ||
    id: &mut DataIdentity, k: &str, v: &str, ln: usize, is_toml: bool                                                // | || [B.4] FN_AIP2   ||
) -> Result<(), ScanError> {                                                                                         // | || [B.4] FN_AIP3   ||
    match trim_ascii(k) {                                                                                            // | || [B.4] AIP_M     ||
        "id" => id.id = FixedStr::from_checked_str(resolve_identity_text(v, ln, is_toml)?, ln)?,                     // | || [B.4] AIP_ID    ||
        "name" => id.name = FixedStr::from_checked_str(resolve_identity_text(v, ln, is_toml)?, ln)?,                 // | || [B.4] AIP_NM    ||
        "layer" => {                                                                                                 // | || [B.4] AIP_LY1   ||
            let val = resolve_identity_text(v, ln, is_toml)?;                                                        // | || [B.4] AIP_LY2   ||
            id.layer = FixedStr::from_checked_str(val, ln)?;                                                         // | || [B.4] AIP_LY3   ||
        }                                                                                                            // | || [B.4] AIP_LY4   ||
        "version" => {                                                                                               // | || [B.4] AIP_VR1   ||
            let val = resolve_identity_text(v, ln, is_toml)?;                                                        // | || [B.4] AIP_VR2   ||
            id.version = FixedStr::from_checked_str(val, ln)?;                                                       // | || [B.4] AIP_VR3   ||
        }                                                                                                            // | || [B.4] AIP_VR4   ||
        "rank" => {                                                                                                  // | || [B.4] AIP_RK1   ||
            let rv = if is_toml { trim_ascii(v) } else { leading_token(v) };                                         // | || [B.4] AIP_RK2   ||
            id.rank = parse_u8_dec(rv, ln)?;                                                                         // | || [B.4] AIP_RK3   ||
        }                                                                                                            // | || [B.4] AIP_RK4   ||
        _ => {}                                                                                                      // | || [B.4] AIP_OT    ||
    }                                                                                                                // | || [B.4] AIP_ME    ||
    Ok(())                                                                                                           // | || [B.4] AIP_OK    ||
}                                                                                                                    // | || [B.4] FN_AIPE   ||
fn finish_identity(id: DataIdentity) -> Result<DataIdentity, ScanError> {                                            // | || [B.4] FN_FIN    ||
    if id.id.is_empty() || id.name.is_empty() || id.layer.is_empty()                                                 // | || [B.4] FIN_CK1   ||
        || id.version.is_empty() || id.rank == SCHEMA_RANK_UNSET                                                     // | || [B.4] FIN_CK2   ||
    {                                                                                                                // | || [B.4] FIN_CKB   ||
        return Err(ScanError::ParityMismatch);                                                                       // | || [B.4] FIN_ERR   ||
    }                                                                                                                // | || [B.4] FIN_EB    ||
    Ok(id)                                                                                                           // | || [B.4] FIN_OK    ||
}                                                                                                                    // | || [B.4] FN_FINE   ||
/** Parses `[schema]` identity (`id`, `name`, `layer`, `version`, `rank`) from a `.toml` sheet. */                   // | || [B.4] DOC_TMI1  ||
/** */                                                                                                               // | || [B.4] DOC_TMI2  ||
/** # Errors */                                                                                                      // | || [B.4] DOC_TMI3  ||
/** Returns [`ScanError`] on non-ASCII, `#!` shebang, invalid field, or incomplete `[schema]`. */                    // | || [B.4] DOC_TMI4  ||
/** */                                                                                                               // | || [B.4] DOC_TMI5  ||
/** # Examples */                                                                                                    // | || [B.4] DOC_TMI6  ||
/** ``` */                                                                                                           // | || [B.4] DOC_TMI7  ||
/** let raw = concat!( */                                                                                            // | || [B.4] DOC_TMI8  ||
/**     "[schema]\n", "id = \"omnicode.t0\"\n", "name = \"n\"\n", */                                                 // | || [B.4] DOC_TMI9  ||
/**     "layer = \"L0\"\n", "version = \"0.1.3-dev\"\n", "rank = 0\n" */                                             // | || [B.4] DOC_TMI10 ||
/** ).as_bytes(); */                                                                                                 // | || [B.4] DOC_TMI11 ||
/** let id = omnicode_track0::scan::parse_toml_identity(raw).unwrap(); */                                            // | || [B.4] DOC_TMI12 ||
/** assert_eq!((id.id.as_str(), id.rank), ("omnicode.t0", 0)); */                                                    // | || [B.4] DOC_TMI13 ||
/** ``` */                                                                                                           // | || [B.4] DOC_TMI14 ||
pub fn parse_toml_identity(raw: &[u8]) -> Result<DataIdentity, ScanError> {                                          // | || [B.4] FN_TMI    ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.4] TMI_ASC   ||
    let mut out = DataIdentity::empty();                                                                             // | || [B.4] TMI_OUT   ||
    out.origin = SourceOrigin::empty(SourceFormat::Toml);                                                            // | || [B.4] TMI_OR1   ||
    out.origin.zone = SourceZone::TomlSection;                                                                       // | || [B.4] TMI_OR2   ||
    let mut in_schema = false;                                                                                       // | || [B.4] TMI_IN    ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.4] TMI_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.4] TMI_LN    ||
        let raw_no_cr = strip_cr(raw_line);                                                                          // | || [B.4] TMI_NCR   ||
        if ln == 1 && raw_no_cr.starts_with("#!") {                                                                  // | || [B.4] TMI_WX1   ||
            return Err(ScanError::ExecutableViolation(1));                                                           // | || [B.4] TMI_WX2   ||
        }                                                                                                            // | || [B.4] TMI_WX3   ||
        let line = trim_ascii(strip_toml_comment(raw_no_cr));                                                        // | || [B.4] TMI_CL    ||
        if line.is_empty() { continue; }                                                                             // | || [B.4] TMI_EM    ||
        if line.starts_with('[') {                                                                                   // | || [B.4] TMI_SEC   ||
            in_schema = line == "[schema]";                                                                          // | || [B.4] TMI_EQ    ||
            if in_schema { out.origin.record_line(ln); }                                                             // | || [B.4] TMI_RC1   ||
            continue;                                                                                                // | || [B.4] TMI_CNT   ||
        }                                                                                                            // | || [B.4] TMI_SECE  ||
        if !in_schema { continue; }                                                                                  // | || [B.4] TMI_SKP   ||
        if let Some((k, v)) = parse_toml_kv(line) {                                                                  // | || [B.4] TMI_KV    ||
            out.origin.record_line(ln);                                                                              // | || [B.4] TMI_RC2   ||
            apply_identity_pair(&mut out, k, v, ln, true)?;                                                          // | || [B.4] TMI_AP    ||
        }                                                                                                            // | || [B.4] TMI_KVE   ||
    }                                                                                                                // | || [B.4] TMI_LPE   ||
    finish_identity(out)                                                                                             // | || [B.4] TMI_RET   ||
}                                                                                                                    // | || [B.4] FN_TMIE   ||
/** Validates `143`/`140`/`100` `.tablet` and extracts `[schema]` identity (`ROOM 2.1`/`1.1`). */                    // | || [B.4] DOC_TBI1  ||
/** */                                                                                                               // | || [B.4] DOC_TBI2  ||
/** ### For Systems Programmers & Engine Architects */                                                               // | || [B.4] DOC_TBI3  ||
/** Sovereign `ROOM 2.1` cleanly supersedes legacy `ROOM 1.1` in transitional twins. */                              // | || [B.4] DOC_TBI4  ||
/** */                                                                                                               // | || [B.4] DOC_TBI5  ||
/** # Errors */                                                                                                      // | || [B.4] DOC_TBI6  ||
/** Returns [`ScanError`] on ASCII, wall, pillar, room-block alignment, or parity faults. */                         // | || [B.4] DOC_TBI7  ||
pub fn parse_tablet_identity(raw: &[u8]) -> Result<DataIdentity, ScanError> {                                        // | || [B.4] FN_TBI    ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.4] TBI_ASC   ||
    let mut out = DataIdentity::empty();                                                                             // | || [B.4] TBI_OUT   ||
    out.origin = SourceOrigin::tablet_row(SourceZone::TabletInner, 1, 1, 1, 0);                                      // | || [B.4] TBI_OR    ||
    let (mut block, mut rmaj, mut rmin, mut seen_r21) = (0u8, 0u8, 0u8, false);                                      // | || [B.4] TBI_ST    ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.4] TBI_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.4] TBI_LN    ||
        let Some(row) = validate_tablet_line(strip_cr(raw_line), ln)? else { continue; };                            // | || [B.4] TBI_VR    ||
        if !validate_tablet_room_row(row.inner) { return Err(ScanError::WallFracture(ln)); }                         // | || [B.4] TBI_VRR   ||
        if let Some(b) = parse_block_marker(row.inner) {                                                             // | || [B.4] TBI_BM    ||
            block = b; rmaj = 0; rmin = 0; continue;                                                                 // | || [B.4] TBI_BMS   ||
        }                                                                                                            // | || [B.4] TBI_BME   ||
        if let Some((nmaj, nmin)) = parse_room_marker(row.inner) {                                                   // | || [B.4] TBI_RM    ||
            if !room_matches_block(block, nmaj) { return Err(ScanError::WallFracture(ln)); }                         // | || [B.4] TBI_RMC   ||
            rmaj = nmaj; rmin = nmin;                                                                                // | || [B.4] TBI_RMS   ||
            if block == 2 && rmaj == 2 && rmin == 1 && !seen_r21 {                                                   // | || [B.4] TBI_R21   ||
                seen_r21 = true;                                                                                     // | || [B.4] TBI_S21   ||
                out = DataIdentity::empty();                                                                         // | || [B.4] TBI_RST   ||
                out.origin = SourceOrigin::tablet_row(SourceZone::TabletInner, 2, 2, 1, ln);                         // | || [B.4] TBI_OR2   ||
            }                                                                                                        // | || [B.4] TBI_R21E  ||
            continue;                                                                                                // | || [B.4] TBI_RMC2  ||
        }                                                                                                            // | || [B.4] TBI_RME   ||
        let in_r21 = block == 2 && rmaj == 2 && rmin == 1;                                                           // | || [B.4] TBI_D1    ||
        let in_r11 = !seen_r21 && block == 1 && rmaj == 1 && rmin == 1;                                              // | || [B.4] TBI_D2    ||
        if in_r21 || in_r11 {                                                                                        // | || [B.4] TBI_DAT   ||
            let tr = trim_ascii(row.inner);                                                                          // | || [B.4] TBI_TR    ||
            if let Some(body) = tr.strip_prefix('|').and_then(|s| s.strip_suffix('|')) {                             // | || [B.4] TBI_BD    ||
                for seg in body.split('|') {                                                                         // | || [B.4] TBI_SGL   ||
                    if let Some((k, v)) = seg.split_once(':') {                                                      // | || [B.4] TBI_SP    ||
                        out.origin.record_line(ln);                                                                  // | || [B.4] TBI_OR3   ||
                        apply_identity_pair(&mut out, k, v, ln, false)?;                                             // | || [B.4] TBI_AP1   ||
                    }                                                                                                // | || [B.4] TBI_SPE   ||
                }                                                                                                    // | || [B.4] TBI_SGLE  ||
            }                                                                                                        // | || [B.4] TBI_BDE   ||
            if !seen_r21 && let Some((k, v)) = row.gutter.split_once(':') {                                          // | || [B.4] TBI_GT    ||
                out.origin.record_line(ln);                                                                          // | || [B.4] TBI_OR4   ||
                apply_identity_pair(&mut out, k, v, ln, false)?;                                                     // | || [B.4] TBI_AP2   ||
            }                                                                                                        // | || [B.4] TBI_GTE   ||
        }                                                                                                            // | || [B.4] TBI_DATE  ||
    }                                                                                                                // | || [B.4] TBI_LPE   ||
    finish_identity(out)                                                                                             // | || [B.4] TBI_RET   ||
}                                                                                                                    // | || [B.4] FN_TBIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Scanner Rationale | Z=-1 RECESSED SANCTUARY ] -----------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: One tiny scanner toolkit validates lines, splits columns, and                          : || [Z:-1] HUMAN    ||
// ||   :   extracts numbers without duplicating parsing logic or leaking memory.                                       : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Shared decimal/hex cores (parse_digits_u64,                             : || [Z:-1] ENGINE   ||
// ||   :   parse_hex_bounded) & 143/140/100 collider mirror include/bedrock/scan.h cleanly in zero-unsafe `core`.      : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff (BODY --> AUDIT) | Z=-1 SANCTUARY ] -------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=4|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   : BODY --> AUDIT hands four refactored scanner cogs and DataIdentity to Block 4 pins & suite.                   : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Compile-Time Pins, Self-Audit & 4-Section Suite                                   || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] Static Pins | [A.2] Self Audit | [A.3] 4-Section Suite                             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Verifies every width rule, decoder, and trap before readers trust input.                          | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks 8 compile-time const asserts; Validation runs scan_self_audit                   | || [A.0] ENGINE    ||
// || |   and 4 ontological test sections (+1/0/-1/NULL T4) before AUDIT --> CLOSING handoff.                           | || [A.0] ENGINE2   ||
// || | Signal Triad: Catch=143/140/100 | Throw=ScanError | Tripwire=0xF3/0xF9/0xFB T4.                                 | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=8|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Geometry, Layout & Trap Constant Pins | Z=0 PINS ]----------------------------------------+ || [A.1] Z=0 BOX   ||
// Pin vault geometry, room containment, schema capacities, and Tryte5 traps at compile time.                        // | || [A.1] PIN_WHY   ||
const _: () = assert!(TABLET_VAULT_COLS == 143 && TABLET_TRANSITIONAL_COLS == 140);                                  // | || [A.1] PIN_V143  ||
const _: () = assert!(TABLET_PILLAR_IDX == 122 && TABLET_TRANSITIONAL_PILLAR_IDX == 119);                            // | || [A.1] PIN_P143  ||
const _: () = assert!(TABLET_ROOM_RIGHT_IDX < TABLET_PILLAR_IDX);                                                    // | || [A.1] PIN_RM    ||
const _: () = assert!(SCHEMA_STR_CAP >= 64);                                                                         // | || [A.1] PIN_SCAP  ||
const _: () = assert!(core::mem::size_of::<SourceOrigin>() <= 12);                                                   // | || [A.1] PIN_SO    ||
const _: () = assert!(TRAP_SENTINEL_HALT == 0xF3);                                                                   // | || [A.1] PIN_HALT  ||
const _: () = assert!(TRAP_SENTINEL_BOUNDS == 0xF9);                                                                 // | || [A.1] PIN_BNDS  ||
const _: () = assert!(TRAP_SENTINEL_PARITY == 0xFB);                                                                 // | || [A.1] PIN_PAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory Scanner Self-Audit Probe | Z=0 AUDIT ]--------------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Executes fast `O(1)` pure `core` sanity checks on radix, strings, rooms, and vault walls. */                     // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns a static diagnostic string if fixed strings, decoders, colliders, or traps drift. */                     // | || [A.2] DOC_SA4   ||
/** */                                                                                                               // | || [A.2] DOC_SA5   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA6   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA7   ||
/** assert!(omnicode_track0::scan::scan_self_audit().is_ok()); */                                                    // | || [A.2] DOC_SA8   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA9   ||
pub fn scan_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] FN_SA     ||
    let fs = FixedStr::<8>::from_str_trunc("OMNI_OK");                                                               // | || [A.2] SA_FS     ||
    if fs.as_str() != "OMNI_OK" || fs.len() != 7 || parse_u8_hex("0xFF", 1) != Ok(255) {                             // | || [A.2] SA_CHK1   ||
        return Err("scan self-audit failed: FixedStr or hex parser drifted");                                        // | || [A.2] SA_ERR1   ||
    }                                                                                                                // | || [A.2] SA_E1     ||
    if parse_u32_dec("192000", 1) != Ok(192_000) || parse_u64_hex("0x8000", 1) != Ok(0x8000) {                       // | || [A.2] SA_CHK2   ||
        return Err("scan self-audit failed: u32 or u64 hex decoder drifted");                                        // | || [A.2] SA_ERR2   ||
    }                                                                                                                // | || [A.2] SA_E2     ||
    if parse_i8_dec("-13", 1) != Ok(-13) || parse_i16_dec("-32768", 1) != Ok(i16::MIN) {                             // | || [A.2] SA_CHK3   ||
        return Err("scan self-audit failed: signed tribble parser drifted");                                         // | || [A.2] SA_ERR3   ||
    }                                                                                                                // | || [A.2] SA_E3     ||
    let mut cap143 = [b'='; 143];                                                                                    // | || [A.2] SA_C143   ||
    cap143[0] = b'+'; cap143[142] = b'+';                                                                            // | || [A.2] SA_B143   ||
    if validate_tablet_line(str::from_utf8(&cap143).unwrap_or(""), 1) != Ok(None) {                                  // | || [A.2] SA_V143   ||
        return Err("scan self-audit failed: valid 143-col cap rejected");                                            // | || [A.2] SA_E143   ||
    }                                                                                                                // | || [A.2] SA_CE0    ||
    let mut cap140 = [b'='; 140];                                                                                    // | || [A.2] SA_C140   ||
    cap140[0] = b'+'; cap140[139] = b'+';                                                                            // | || [A.2] SA_B140   ||
    if validate_tablet_line(str::from_utf8(&cap140).unwrap_or(""), 1) != Ok(None) {                                  // | || [A.2] SA_V140   ||
        return Err("scan self-audit failed: valid 140-col cap rejected");                                            // | || [A.2] SA_E140   ||
    }                                                                                                                // | || [A.2] SA_CE1    ||
    let mut cap100 = [b'='; 100];                                                                                    // | || [A.2] SA_C100   ||
    cap100[0] = b'+'; cap100[99] = b'+';                                                                             // | || [A.2] SA_B100   ||
    let s100 = str::from_utf8(&cap100).unwrap_or("");                                                                // | || [A.2] SA_S100   ||
    if validate_tablet_line(s100, 1) != Ok(None) {                                                                   // | || [A.2] SA_V100   ||
        return Err("scan self-audit failed: valid 100-col legacy cap rejected");                                     // | || [A.2] SA_E100   ||
    }                                                                                                                // | || [A.2] SA_CE2    ||
    if validate_tablet_line(&s100[..99], 1) != Err(ScanError::WallFracture(1)) {                                     // | || [A.2] SA_FR99   ||
        return Err("scan self-audit failed: 99-col wall fracture escaped");                                          // | || [A.2] SA_EF99   ||
    }                                                                                                                // | || [A.2] SA_CE3    ||
    let mut room = [b' '; 120];                                                                                      // | || [A.2] SA_RBUF   ||
    room[1] = b'|'; room[118] = b'|';                                                                                // | || [A.2] SA_RWALL  ||
    if !validate_tablet_room_row(str::from_utf8(&room).unwrap_or("")) {                                              // | || [A.2] SA_RCHK   ||
        return Err("scan self-audit failed: valid 143-col room row rejected");                                       // | || [A.2] SA_ERCK   ||
    }                                                                                                                // | || [A.2] SA_CE3B   ||
    if !room_matches_block(2, 2) || room_matches_block(2, 3) {                                                       // | || [A.2] SA_RM     ||
        return Err("scan self-audit failed: room_matches_block drifted");                                            // | || [A.2] SA_ERM    ||
    }                                                                                                                // | || [A.2] SA_CE4    ||
    if ScanError::WallFracture(1).trap_sentinel() != TRAP_SENTINEL_BOUNDS                                            // | || [A.2] SA_TP1    ||
        || ScanError::ExecutableViolation(1).trap_sentinel() != TRAP_SENTINEL_HALT                                   // | || [A.2] SA_TP2    ||
    {                                                                                                                // | || [A.2] SA_TPB    ||
        return Err("scan self-audit failed: trap sentinel mapping drifted");                                         // | || [A.2] SA_ETP    ||
    }                                                                                                                // | || [A.2] SA_CE5    ||
    let orig = SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 3, 3, 1, 69);                              // | || [A.2] SA_OR     ||
    if orig.format != SourceFormat::Tablet || orig.block != 3 || orig.line_start != 69 {                             // | || [A.2] SA_ORC ORC||
        return Err("scan self-audit failed: SourceOrigin coordinate mismatch");                                      // | || [A.2] SA_EOR    ||
    }                                                                                                                // | || [A.2] SA_CE6    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Nominal Golden Surface Path; zero-heap static byte fixtures)                          // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_scan_sec1_always_pass_nominal_parsers_and_tablet_row() {                                                 // | || [A.3] T1_FN     ||
        assert_eq!(parse_u8_dec("243", 1), Ok(243));                                                                 // | || [A.3] T1_A1     ||
        assert_eq!(parse_u32_dec("192000", 1), Ok(192_000));                                                         // | || [A.3] T1_A2     ||
        assert_eq!(parse_u64_dec("65536", 1), Ok(65_536));                                                           // | || [A.3] T1_A3     ||
        assert_eq!(parse_u8_hex("0xF3", 1), Ok(243));                                                                // | || [A.3] T1_A4     ||
        assert_eq!(parse_u16_hex("0x8000", 1), Ok(0x8000));                                                          // | || [A.3] T1_A5     ||
        assert_eq!(parse_u64_hex("0xCAFEBABE", 1), Ok(0xCAFE_BABE));                                                 // | || [A.3] T1_A6     ||
        assert_eq!(parse_i8_dec("+4", 1), Ok(4));                                                                    // | || [A.3] T1_A7     ||
        assert_eq!(parse_i8_dec("-8", 1), Ok(-8));                                                                   // | || [A.3] T1_A8     ||
        assert_eq!(parse_i16_dec("-32768", 1), Ok(i16::MIN));                                                        // | || [A.3] T1_A8B    ||
        assert_eq!(parse_bool_ascii("true", 1), Ok(true));                                                           // | || [A.3] T1_A9     ||
        assert_eq!(parse_u8_range("243..255", 1), Ok((243, 255)));                                                   // | || [A.3] T1_A10    ||
        assert!(room_matches_block(2, 2));                                                                           // | || [A.3] T1_A11    ||
        let inner = " | 243 | 0xF3 | HALT               | OMNI_SENTINEL_HALT          | false | ";                   // | || [A.3] T1_IN     ||
        let gutter = " [NULL:HALT]          ";                                                                       // | || [A.3] T1_GT     ||
        let mut buf = [b' '; 100];                                                                                   // | || [A.3] T1_BF     ||
        buf[0] = b'|'; buf[1..76].copy_from_slice(inner.as_bytes());                                                 // | || [A.3] T1_CP1    ||
        buf[76] = b'|'; buf[77..99].copy_from_slice(gutter.as_bytes()); buf[99] = b'|';                              // | || [A.3] T1_CP2    ||
        let line = core::str::from_utf8(&buf).unwrap();                                                              // | || [A.3] T1_LN     ||
        let row = validate_tablet_line(line, 10).unwrap().unwrap();                                                  // | || [A.3] T1_RW     ||
        assert!(validate_tablet_room_row(row.inner));                                                                // | || [A.3] T1_RWR    ||
        let cells: [&str; 5] = split_pipes(row.inner).unwrap();                                                      // | || [A.3] T1_CL     ||
        assert_eq!(cells, ["243", "0xF3", "HALT", "OMNI_SENTINEL_HALT", "false"]);                                   // | || [A.3] T1_A12    ||
        assert_eq!(extract_gutter_bracket(row.gutter), Some("NULL:HALT"));                                           // | || [A.3] T1_A13    ||
        let toml = concat!(                                                                                          // | || [A.3] T1_TM1    ||
            "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\nlayer = \"L0\"\n",                                        // | || [A.3] T1_TM2    ||
            "version = \"0.1.3-dev\"\nrank = 0\n"                                                                    // | || [A.3] T1_TM3    ||
        ).as_bytes();                                                                                                // | || [A.3] T1_TM4    ||
        let id = parse_toml_identity(toml).unwrap();                                                                 // | || [A.3] T1_ID     ||
        assert_eq!(id.rank, 0);                                                                                      // | || [A.3] T1_A14    ||
        assert_eq!(id.id.as_str(), "omnicode.t0");                                                                   // | || [A.3] T1_A15    ||
        assert!(id.same_contract(&id));                                                                              // | || [A.3] T1_A16    ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)                                                // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_scan_sec2_never_fail_rejects_non_ascii_shebang_and_bounds() {                                            // | || [A.3] T2_FN     ||
        assert_eq!(validate_ascii(b"ok\n\xFFbad\n"), Err(ScanError::NonAscii(2)));                                   // | || [A.3] T2_A1     ||
        let mut shebang = [b' '; 100];                                                                               // | || [A.3] T2_SH     ||
        shebang[0] = b'#'; shebang[1] = b'!';                                                                        // | || [A.3] T2_SH2    ||
        let sh = core::str::from_utf8(&shebang).unwrap();                                                            // | || [A.3] T2_SH3    ||
        assert_eq!(validate_tablet_line(sh, 1), Err(ScanError::ExecutableViolation(1)));                             // | || [A.3] T2_A2     ||
        let mut bad_pillar = [b' '; 100];                                                                            // | || [A.3] T2_BP     ||
        bad_pillar[0] = b'|'; bad_pillar[75] = b'|'; bad_pillar[99] = b'|';                                          // | || [A.3] T2_BP2    ||
        let bp = core::str::from_utf8(&bad_pillar).unwrap();                                                         // | || [A.3] T2_BP3    ||
        assert_eq!(validate_tablet_line(bp, 5), Err(ScanError::PillarFracture(5)));                                  // | || [A.3] T2_A3     ||
        let mut bad_room = [b' '; 117];                                                                              // | || [A.3] T2_BR     ||
        bad_room[1] = b'|';                                                                                          // | || [A.3] T2_BR2    ||
        assert!(!validate_tablet_room_row(core::str::from_utf8(&bad_room).unwrap()));                                // | || [A.3] T2_A3B    ||
        assert_eq!(parse_u8_hex("0x00FF", 6), Err(ScanError::InvalidHex(6)));                                        // | || [A.3] T2_A4A    ||
        assert_eq!(parse_u16_hex("0x10000", 9), Err(ScanError::InvalidHex(9)));                                      // | || [A.3] T2_A4B    ||
        assert_eq!(parse_i16_dec("- 5", 10), Err(ScanError::InvalidNumber(10)));                                     // | || [A.3] T2_A4C    ||
        assert_eq!(parse_i16_dec("-32769", 11), Err(ScanError::InvalidNumber(11)));                                  // | || [A.3] T2_A4D    ||
        assert!(!room_matches_block(2, 3));                                                                          // | || [A.3] T2_A5     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Boundaries & TOML Comment Preservation)                                                // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_scan_sec3_invariants_quote_aware_toml_and_bounds() {                                                     // | || [A.3] T3_FN     ||
        let kv = parse_toml_kv("label = \"keep # hash\" # drop trailing");                                           // | || [A.3] T3_KV     ||
        assert_eq!(kv, Some(("label", "\"keep # hash\"")));                                                          // | || [A.3] T3_A1     ||
        assert_eq!(unquote_toml_str("\"keep # hash\""), Some("keep # hash"));                                        // | || [A.3] T3_A2     ||
        assert_eq!(leading_token("  head (nav) | col"), "head");                                                     // | || [A.3] T3_A2B    ||
        assert_eq!(parse_u8_dec("256", 3), Err(ScanError::InvalidNumber(3)));                                        // | || [A.3] T3_A3     ||
        assert_eq!(parse_i8_dec("128", 4), Err(ScanError::InvalidNumber(4)));                                        // | || [A.3] T3_A4     ||
        assert_eq!(FixedStr::<4>::from_checked_str("too_long", 7), Err(ScanError::InvalidField(7)));                 // | || [A.3] T3_A5     ||
        let fs = FixedStr::<8>::from_str_trunc("ABC");                                                               // | || [A.3] T3_FS     ||
        assert_eq!((fs.len(), fs.is_empty()), (3, false));                                                           // | || [A.3] T3_A5B    ||
        assert_eq!(SourceFormat::Toml.as_tag(), "toml");                                                             // | || [A.3] T3_A6     ||
        assert_eq!(SourceZone::TabletInnerAndGutter.as_tag(), "inner+gutter");                                       // | || [A.3] T3_A7     ||
        let mut span = SourceOrigin::toml_span(120, 120);                                                            // | || [A.3] T3_SP     ||
        span.record_line(129);                                                                                       // | || [A.3] T3_REC    ||
        assert_eq!(span.line_start, 120);                                                                            // | || [A.3] T3_A8     ||
        assert_eq!(span.line_end, 129);                                                                              // | || [A.3] T3_A9     ||
        assert!(core::mem::size_of::<SourceOrigin>() <= 12);                                                         // | || [A.3] T3_A10    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Module Self-Audit & Readiness Probe)                                                    // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_scan_sec4_emergence_self_audit_and_readiness() {                                                         // | || [A.3] T4_FN     ||
        assert!(scan_self_audit().is_ok());                                                                          // | || [A.3] T4_A1     ||
        assert!(is_scan_ready());                                                                                    // | || [A.3] T4_A2     ||
        assert_eq!(scan_status(), "READY");                                                                          // | || [A.3] T4_A3     ||
        assert_eq!(SCAN_MODULE_ID, "omnicode.track0.bedrock.scan");                                                  // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Proverbs 2:6 Seal                                || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms the scanner self-test passed before any table reader opens a file.                       | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes pure is_scan_ready(), scan_status(), SCAN_MODULE_ID & T4 handoff.                          | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via scan_self_audit & 4 ontological sections.                                  | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the bedrock scanner passes [`scan_self_audit`]. */                                           // | || [C.1] DOC_RDY1  ||
/** */                                                                                                               // | || [C.1] DOC_RDY2  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDY3  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY4  ||
/** assert!(omnicode_track0::scan::is_scan_ready()); */                                                              // | || [C.1] DOC_RDY5  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY6  ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_scan_ready() -> bool {                                                                                     // | || [C.1] FN_RDY    ||
    scan_self_audit().is_ok()                                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock preflight telemetry. */                                 // | || [C.1] DOC_STS1  ||
/** */                                                                                                               // | || [C.1] DOC_STS2  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_STS3  ||
/** ``` */                                                                                                           // | || [C.1] DOC_STS4  ||
/** assert_eq!(omnicode_track0::scan::scan_status(), "READY"); */                                                    // | || [C.1] DOC_STS5  ||
/** ``` */                                                                                                           // | || [C.1] DOC_STS6  ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn scan_status() -> &'static str {                                                                               // | || [C.1] FN_STS    ||
    if is_scan_ready() { "READY" } else { "UNAVAILABLE" }                                                            // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 8 static pins + scan_self_audit + 4 test sections green.                                         | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> scanner idle at t=0 waiting on caller byte slices.                                               | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> wall fracture, shifted pillar, or radix overflow rolls back.                                     | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> shebang #! injection or missing block halts scan immediately.                                    | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Bedrock Scanner Identity Seal | Z=0 SEAL ]---------------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 bedrock zero-heap scanner module. */                                        // | || [C.3] DOC_ID    ||
pub const SCAN_MODULE_ID: &str = "omnicode.track0.bedrock.scan";                                                     // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Proverbs 2:6) | Z=-1 SANCTUARY ]--------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | FOR YAHWEH GIVES WISDOM & UNDERSTANDING ] ------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Numbers 4:45 (open:WEB) [C15.143[0+-++]]                                                 : || [Z:-1] 3RD KEY  ||
// ||   :   "These are those who were numbered of the families of the sons of Merari, whom Moses and Aaron numbered     : || [Z:-1] VERSE    ||
// ||   :    according to the commandment of Yahweh by Moses."                                                          : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
