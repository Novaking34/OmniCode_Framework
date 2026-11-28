// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 4 Generic TOML/.tablet Fallback Reader (Rust)           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/readers/tablet.rs                          | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.readers.tablet                                                           | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4 Generic Fallback TOML & .tablet Vault Reader (Rust)                    | || [M.2] LAYER     ||
// || | @archetype     operational | generic_fallback_reader                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Generic Fallback Parser for Arbitrary .toml & Option A .tablet Files When Specialists Decline    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 4 Leaf 3)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(N) streaming record visitor + 32-slot bounded generic document & [schema] probe                | || [M.5] SCALE     ||
// || | @seams         in: crate::scan | out: crate::readers, include/bedrock/readers/tablet.h, tripwires               | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=94-col code body).                  | || [M.6] INVAR 1   ||
// || |                2. Enforces 7-bit ASCII, #! W^X halt on TOML/tablet, and 143/140/100 Vault walls without heap.   | || [M.6] INVAR 2   ||
// || |                3. Mirrors include/bedrock/readers/tablet.h caps and fallback record taxonomy cleanly in Rust.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Ezra 7:10                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "For Ezra had prepared his heart to seek the law of the LORD, and to do it, and to teach in Israel statutes": || [Z:-1] ANCHOR   ||
// ||   :   "and judgments." [C114.21]                                                                                  : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Joshua 1:8                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "This book of the law shall not depart from your mouth, but you shall meditate on it day and night, that"   : || [Z:-1] LIGHT    ||
// ||   :   "you may observe to do according to all that is written in it: for then you shall make your way prosperous,": || [Z:-1] LIGHT+   ||
// ||   :   "and then you shall have good success." [C204.31]                                                           : || [Z:-1] LIGHT++  ||
// ||   : @principle     Prepared attention reads lawful statutes or fallback records without losing sense              : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d9995996dd749b5c72403505:03e0da92238da3803d2681b9559733afc78f31b4cc73bbf5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Fallback reader decoding any Track 0 .toml or .tablet ledger when specialized tools  : || [Z:-1] HUMAN    ||
// ||   :     decline, preserving sections, keys, table cells, and rows without heap allocation.                        : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pure core Rust mirror of readers/tablet.h built atop crate::scan,     : || [Z:-1] ENGINE   ||
// ||   :     pairing bounded 32-slot GenericTabletDoc storage with unbounded FnMut streaming visitors and W^X guards.  : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Scanner Intake & Generic Record Limits             || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 Generic Limits | O.3 Record/Doc POD | O.4 OMIT | O.5 Model | O.6 Intake Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Floor 2B Scanner Imports | Z=0 MACHINE SURFACE ]--------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 4 Leaf 3 pure `core` generic `.toml` and Option A `.tablet` fallback reader. */                            // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Mirrors `include/bedrock/readers/tablet.h` over [`crate::scan`] cleanly. */                                      // | || [O.1] DOC_2     ||
use core::fmt;                                                                                                       // | || [O.1] USE_FMT   ||
use crate::scan::{                                                                                                   // | || [O.1] USE_SCN1  ||
    DataIdentity, FixedStr, ScanError, SourceFormat, TABLET_VAULT_COLS, TabletVaultCursor,                           // | || [O.1] USE_SCN2  ||
    parse_tablet_identity, parse_toml_identity, parse_toml_kv, strip_cr, strip_toml_comment,                         // | || [O.1] USE_SCN3  ||
    trim_ascii, unquote_toml_str, validate_ascii,                                                                    // | || [O.1] USE_SCN4  ||
};                                                                                                                   // | || [O.1] USE_SCNE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Compile-Time Generic Record Buffer & Document Capacity Bounds | Z=0 CONSTANTS ]------------------------+ || [O.2] Z=0 BOX   ||
/** Fixed byte capacity for section labels stored inside [`GenericRecord`]. */                                       // | || [O.2] DOC_SCAP  ||
pub const GENERIC_SEC_CAP: usize = 48;                                                                               // | || [O.2] SCAP      ||
/** Fixed byte capacity for record keys stored inside [`GenericRecord`]. */                                          // | || [O.2] DOC_KCAP  ||
pub const GENERIC_KEY_CAP: usize = 48;                                                                               // | || [O.2] KCAP      ||
/** Fixed byte capacity for record values stored inside [`GenericRecord`]. */                                        // | || [O.2] DOC_VCAP  ||
pub const GENERIC_VAL_CAP: usize = 96;                                                                               // | || [O.2] VCAP      ||
/** Stack-bounded inline record capacity on [`GenericTabletDoc`]. */                                                 // | || [O.2] DOC_MREC  ||
pub const GENERIC_MAX_RECORDS: usize = 32;                                                                           // | || [O.2] MREC      ||
/** Maximum pipe-delimited columns scanned on a single `.tablet` row. */                                             // | || [O.2] DOC_MCOL  ||
pub const GENERIC_MAX_COLS: usize = 16;                                                                              // | || [O.2] MCOL      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Generic Fallback RecordKind, Record & Document Container PODs | Z=0 STRUCTURES ]-----------------------+ || [O.3] Z=0 BOX   ||
/** Classifies how a fallback record was parsed from `.toml` or `.tablet`. */                                        // | || [O.3] DOC_KND   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.3] DER_KND   ||
#[repr(u8)]                                                                                                          // | || [O.3] REP_KND   ||
pub enum GenericRecordKind {                                                                                         // | || [O.3] EN_KND    ||
    /** Normalized `key = value` entry extracted from a `.toml` table or array table. */                             // | || [O.3] K_TOML    ||
    TomlKv = 1,                                                                                                      // | || [O.3] KV_VAL    ||
    /** Single `key : val` or `key = val` cell inside a `.tablet` vault or sanctuary. */                             // | || [O.3] K_CELL    ||
    TabletCell = 2,                                                                                                  // | || [O.3] CL_VAL    ||
    /** Pipe-delimited table row (`col0` key, remaining columns joined by `" | "`). */                               // | || [O.3] K_ROW     ||
    TabletRow = 3,                                                                                                   // | || [O.3] RW_VAL    ||
}                                                                                                                    // | || [O.3] EN_KNDE   ||
/** Normalized zero-heap record emitted by generic fallback TOML or `.tablet` parsers. */                            // | || [O.3] DOC_REC   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.3] DER_REC   ||
pub struct GenericRecord {                                                                                           // | || [O.3] ST_REC    ||
    /** Extraction mode (`TomlKv`, `TabletCell`, or `TabletRow`). */                                                 // | || [O.3] F_KND     ||
    pub kind: GenericRecordKind,                                                                                     // | || [O.3] FLD_KND   ||
    /** Vault block number (`1..=5`) for `.tablet` inputs or `0` for `.toml`. */                                     // | || [O.3] F_BLK     ||
    pub block: u8,                                                                                                   // | || [O.3] FLD_BLK   ||
    /** Vault room major index (`X` in `ROOM X.Y`) or `0` outside `.tablet` rooms. */                                // | || [O.3] F_RMJ     ||
    pub room_major: u8,                                                                                              // | || [O.3] FLD_RMJ   ||
    /** Vault room minor index (`Y` in `ROOM X.Y`) or `0` outside `.tablet` rooms. */                                // | || [O.3] F_RMIN    ||
    pub room_minor: u8,                                                                                              // | || [O.3] FLD_RMIN  ||
    /** 1-based source line number where this record appeared. */                                                    // | || [O.3] F_LNO     ||
    pub line_no: u32,                                                                                                // | || [O.3] FLD_LNO   ||
    /** Enclosing `[section]`, `[[table]]`, `"ROOM X.Y"`, or `"BLOCK M"` label. */                                   // | || [O.3] F_SEC     ||
    pub section: FixedStr<GENERIC_SEC_CAP>,                                                                          // | || [O.3] FLD_SEC   ||
    /** Extracted field name or first pipe-table column key. */                                                      // | || [O.3] F_KEY     ||
    pub key: FixedStr<GENERIC_KEY_CAP>,                                                                              // | || [O.3] FLD_KEY   ||
    /** Normalized value slice (unquoted TOML scalar or joined tablet row payload). */                               // | || [O.3] F_VAL     ||
    pub value: FixedStr<GENERIC_VAL_CAP>,                                                                            // | || [O.3] FLD_VAL   ||
    /** Set when `section`, `key`, or `value` was clamped to fixed POD bounds cleanly. */                            // | || [O.3] F_TRNC    ||
    pub truncated: bool,                                                                                             // | || [O.3] FLD_TRNC  ||
}                                                                                                                    // | || [O.3] ST_RECE   ||
/** Stack-bounded summary document produced by generic fallback parsing (`<= 32` inline records). */                 // | || [O.3] DOC_GDOC  ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.3] DER_GDOC  ||
pub struct GenericTabletDoc {                                                                                        // | || [O.3] ST_GDOC   ||
    /** Detected or parsed document container format (`Toml` or `Tablet`). */                                        // | || [O.3] D_FMT     ||
    pub format: SourceFormat,                                                                                        // | || [O.3] DF_FMT    ||
    /** Optional `[schema]` identity when present and valid; `None` for schema-free configs. */                      // | || [O.3] D_ID      ||
    pub identity: Option<DataIdentity>,                                                                              // | || [O.3] DF_ID     ||
    /** Number of `[section]` headers or unique vault rooms observed cleanly. */                                     // | || [O.3] D_SCNT    ||
    pub section_count: u16,                                                                                          // | || [O.3] DF_SCNT   ||
    /** Number of inline records retained inside [`Self::records`] (`<= 32`). */                                     // | || [O.3] D_RCNT    ||
    pub record_count: u16,                                                                                           // | || [O.3] DF_RCNT   ||
    /** Total parsed records seen across the whole stream (even past slot `32`). */                                  // | || [O.3] D_TOT     ||
    pub total_records_seen: u32,                                                                                     // | || [O.3] DF_TOT    ||
    /** Total source lines scanned (`lines_scanned`). */                                                             // | || [O.3] D_LSCN    ||
    pub lines_scanned: u32,                                                                                          // | || [O.3] DF_LSCN   ||
    /** Set when total parsed records exceeded [`GENERIC_MAX_RECORDS`]. */                                           // | || [O.3] D_TRNC    ||
    pub truncated: bool,                                                                                             // | || [O.3] DF_TRNC   ||
    /** Inline fixed-capacity array holding the first `32` fallback records. */                                      // | || [O.3] D_RECS    ||
    pub records: [Option<GenericRecord>; GENERIC_MAX_RECORDS],                                                       // | || [O.3] DF_RECS   ||
}                                                                                                                    // | || [O.3] ST_GDOCE  ||
impl GenericTabletDoc {                                                                                              // | || [O.3] IMP_GDOC  ||
    /** Constructs an empty generic document container tagged with `format`. */                                      // | || [O.3] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [O.3] MU_NEW    ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [O.3] FN_NEW    ||
        Self {                                                                                                       // | || [O.3] NW_BDY    ||
            format, identity: None, section_count: 0, record_count: 0, total_records_seen: 0,                        // | || [O.3] NW_F1     ||
            lines_scanned: 0, truncated: false, records: [None; GENERIC_MAX_RECORDS],                                // | || [O.3] NW_F2     ||
        }                                                                                                            // | || [O.3] NW_BDYE   ||
    }                                                                                                                // | || [O.3] FN_NEWE   ||
    /** Iterates over the inline retained fallback records (`0..record_count`). */                                   // | || [O.3] DOC_ITER  ||
    pub fn retained_records(&self) -> impl Iterator<Item = &GenericRecord> {                                         // | || [O.3] FN_ITER   ||
        self.records[..usize::from(self.record_count)].iter().flatten()                                              // | || [O.3] IT_RET    ||
    }                                                                                                                // | || [O.3] FN_ITERE  ||
    /** Finds the first retained record matching `key` and optional `section`. */                                    // | || [O.3] DOC_FIND  ||
    #[must_use]                                                                                                      // | || [O.3] MU_FIND   ||
    pub fn find_key(&self, section: Option<&str>, key: &str) -> Option<&GenericRecord> {                             // | || [O.3] FN_FIND   ||
        self.retained_records().find(|rec| {                                                                         // | || [O.3] FND_LP    ||
            rec.key.as_str() == key                                                                                  // | || [O.3] FND_K     ||
                && section.is_none_or(|sec| rec.section.as_str() == sec)                                             // | || [O.3] FND_S     ||
        })                                                                                                           // | || [O.3] FND_ELP   ||
    }                                                                                                                // | || [O.3] FN_FINDE  ||
    fn push_record(&mut self, rec: GenericRecord) {                                                                  // | || [O.3] FN_PUSH   ||
        self.total_records_seen = self.total_records_seen.saturating_add(1);                                         // | || [O.3] PSH_TOT   ||
        let idx = usize::from(self.record_count);                                                                    // | || [O.3] PSH_IDX   ||
        if idx < GENERIC_MAX_RECORDS {                                                                               // | || [O.3] PSH_FIT   ||
            self.records[idx] = Some(rec);                                                                           // | || [O.3] PSH_SET   ||
            self.record_count = self.record_count.saturating_add(1);                                                 // | || [O.3] PSH_INC   ||
        } else {                                                                                                     // | || [O.3] PSH_OVR   ||
            self.truncated = true;                                                                                   // | || [O.3] PSH_TRF   ||
        }                                                                                                            // | || [O.3] PSH_EFIT  ||
    }                                                                                                                // | || [O.3] FN_PUSHE  ||
}                                                                                                                    // | || [O.3] IMP_GDOCE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Specialized Table Schemas Stay in sentinels.rs / registers.rs | Z=0 BOUNDARY ]---------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: Fallback reader emits uniform POD records instead of hard-coding domain semantic tables.                  | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Fallback reader accepts any Track 0 .toml or .tablet safely when specialists decline.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Streaming visitor runs in O(1) stack while GenericTabletDoc keeps 32    : || [Z:-1] ENGINE   ||
// ||   :   records + total_records_seen cleanly with zero heap allocation and no unsafe code.                          : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true|wx_safe=true                       : || [O.6] PROMISE   ||
// ||   : FixedStr limits, GenericRecord & GenericTabletDoc PODs staged; yielding to Block 3 format & fallback parsers. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Format Detector & Generic TOML / .tablet Fallback Readers  || [Z:+1] BODY     ||
// || Chambers: B.0 Map | B.1 Helpers & Format Detect | B.2 Generic `.toml` Fallback | B.3 Geometric `.tablet` Dispatch   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Architecture & Subsystem Navigation Map | Z=0 NAVIGATION MAP ]--------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   FixedStr clampers, quote-aware TOML bracket tracker & detect_document_format()               | || [B.0] COG_1     ||
// || | - [B.2] [Square]   Generic `.toml` stream & bounded document fallback parser (`parse_generic_toml*`)            | || [B.0] COG_2     ||
// || | - [B.3] <Triangle> Generic Option A `.tablet` fallback parser & format dispatch (`parse_any_document*`)         | || [B.0] COG_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Clamped FixedStr Builders, Bracket Tracker & Format Auto-Detect | Z=0 COGS ]------------------+ || [B.1] Z=0 BOX   ||
fn clamp_fixed<const N: usize>(s: &str, trunc: &mut bool) -> FixedStr<N> {                                           // | || [B.1] FN_CLMP   ||
    let cap = N.saturating_sub(1);                                                                                   // | || [B.1] CL_CAP    ||
    if s.len() > cap {                                                                                               // | || [B.1] CL_IF     ||
        *trunc = true;                                                                                               // | || [B.1] CL_TRF    ||
        FixedStr::from_str_trunc(&s[..cap])                                                                          // | || [B.1] CL_TRC    ||
    } else {                                                                                                         // | || [B.1] CL_EL     ||
        FixedStr::from_str_trunc(s)                                                                                  // | || [B.1] CL_FULL   ||
    }                                                                                                                // | || [B.1] CL_EIF    ||
}                                                                                                                    // | || [B.1] FN_CLMPE  ||
fn append_join_pipe(                                                                                                 // | || [B.1] FN_JOIN   ||
    buf: &mut [u8; GENERIC_VAL_CAP], pos: &mut usize, piece: &str, trunc: &mut bool,                                 // | || [B.1] JN_PARS   ||
) {                                                                                                                  // | || [B.1] JN_OP     ||
    let cap = GENERIC_VAL_CAP.saturating_sub(1);                                                                     // | || [B.1] JN_CAP    ||
    if *pos > 0 {                                                                                                    // | || [B.1] JN_SEP    ||
        for &b in b" | " {                                                                                           // | || [B.1] JN_SLP    ||
            if *pos < cap { buf[*pos] = b; *pos += 1; } else { *trunc = true; }                                      // | || [B.1] JN_SCH    ||
        }                                                                                                            // | || [B.1] JN_ESLP   ||
    }                                                                                                                // | || [B.1] JN_ESEP   ||
    for &b in piece.as_bytes() {                                                                                     // | || [B.1] JN_PLP    ||
        if *pos < cap { buf[*pos] = b; *pos += 1; } else { *trunc = true; }                                          // | || [B.1] JN_PCH    ||
    }                                                                                                                // | || [B.1] JN_EPLP   ||
}                                                                                                                    // | || [B.1] FN_JOINE  ||
fn format_room_label(block: u8, room: (u8, u8), trunc: &mut bool) -> FixedStr<GENERIC_SEC_CAP> {                     // | || [B.1] FN_RM     ||
    let mut raw = [0u8; GENERIC_SEC_CAP];                                                                            // | || [B.1] RM_BUF    ||
    struct SliceWriter<'a>(&'a mut [u8], usize);                                                                     // | || [B.1] RM_WR     ||
    impl fmt::Write for SliceWriter<'_> {                                                                            // | || [B.1] RM_IMP    ||
        fn write_str(&mut self, s: &str) -> fmt::Result {                                                            // | || [B.1] RM_WS     ||
            for &b in s.as_bytes() {                                                                                 // | || [B.1] RM_LP     ||
                if self.1 < self.0.len().saturating_sub(1) {                                                         // | || [B.1] RM_FIT    ||
                    self.0[self.1] = b;                                                                              // | || [B.1] RM_PUT    ||
                    self.1 += 1;                                                                                     // | || [B.1] RM_INC    ||
                }                                                                                                    // | || [B.1] RM_EFIT   ||
            }                                                                                                        // | || [B.1] RM_ELP    ||
            Ok(())                                                                                                   // | || [B.1] RM_OK     ||
        }                                                                                                            // | || [B.1] RM_WSE    ||
    }                                                                                                                // | || [B.1] RM_IMPE   ||
    let mut w = SliceWriter(&mut raw, 0);                                                                            // | || [B.1] RM_INST   ||
    if room.0 > 0 {                                                                                                  // | || [B.1] RM_IF     ||
        let _ = fmt::write(&mut w, format_args!("ROOM {}.{}", room.0, room.1));                                      // | || [B.1] RM_FMT1   ||
    } else {                                                                                                         // | || [B.1] RM_EL     ||
        let _ = fmt::write(&mut w, format_args!("BLOCK {block}"));                                                   // | || [B.1] RM_FMT2   ||
    }                                                                                                                // | || [B.1] RM_EIF    ||
    let len = w.1;                                                                                                   // | || [B.1] RM_LEN    ||
    let s = core::str::from_utf8(&raw[..len]).unwrap_or("");                                                         // | || [B.1] RM_STR    ||
    clamp_fixed(s, trunc)                                                                                            // | || [B.1] RM_RET    ||
}                                                                                                                    // | || [B.1] FN_RME    ||
fn update_toml_brackets(s: &str, depth: &mut u32) {                                                                  // | || [B.1] FN_BRK    ||
    let (mut in_dq, mut in_sq, mut esc) = (false, false, false);                                                     // | || [B.1] BK_ST     ||
    for b in s.bytes() {                                                                                             // | || [B.1] BK_LP     ||
        if esc { esc = false; continue; }                                                                            // | || [B.1] BK_ESC    ||
        if in_dq {                                                                                                   // | || [B.1] BK_DQ     ||
            if b == b'\\' { esc = true; } else if b == b'"' { in_dq = false; }                                       // | || [B.1] BK_DQC    ||
            continue;                                                                                                // | || [B.1] BK_DQCT   ||
        }                                                                                                            // | || [B.1] BK_EDQ    ||
        if in_sq {                                                                                                   // | || [B.1] BK_SQ     ||
            if b == b'\'' { in_sq = false; }                                                                         // | || [B.1] BK_SQC    ||
            continue;                                                                                                // | || [B.1] BK_SQCT   ||
        }                                                                                                            // | || [B.1] BK_ESQ    ||
        match b {                                                                                                    // | || [B.1] BK_MAT    ||
            b'"' => in_dq = true,                                                                                    // | || [B.1] BK_M1     ||
            b'\'' => in_sq = true,                                                                                   // | || [B.1] BK_M2     ||
            b'[' => *depth = depth.saturating_add(1),                                                                // | || [B.1] BK_M3     ||
            b']' if *depth > 0 => *depth -= 1,                                                                       // | || [B.1] BK_M4     ||
            _ => {}                                                                                                  // | || [B.1] BK_MD     ||
        }                                                                                                            // | || [B.1] BK_EMAT   ||
    }                                                                                                                // | || [B.1] BK_ELP    ||
}                                                                                                                    // | || [B.1] FN_BRKE   ||
/** Auto-detects whether raw document bytes follow Option A `.tablet` or `.toml` syntax. */                          // | || [B.1] DOC_DET   ||
#[must_use]                                                                                                          // | || [B.1] MU_DET    ||
pub fn detect_document_format(raw: &[u8]) -> SourceFormat {                                                          // | || [B.1] FN_DET    ||
    let Ok(text) = core::str::from_utf8(raw) else { return SourceFormat::Toml; };                                    // | || [B.1] DT_UTF8   ||
    for raw_line in text.lines() {                                                                                   // | || [B.1] DT_LP     ||
        let t = trim_ascii(strip_cr(raw_line));                                                                      // | || [B.1] DT_TRM    ||
        if t.is_empty() || t.starts_with('#') { continue; }                                                          // | || [B.1] DT_SKP    ||
        if t.starts_with("+===") || t.starts_with("+---") || t.starts_with("||") ||                                  // | || [B.1] DT_TAB1   ||
            t.starts_with('|')                                                                                       // | || [B.1] DT_TAB2   ||
        {                                                                                                            // | || [B.1] DT_TABO   ||
            return SourceFormat::Tablet;                                                                             // | || [B.1] DT_RETT   ||
        }                                                                                                            // | || [B.1] DT_ETAB   ||
        return SourceFormat::Toml;                                                                                   // | || [B.1] DT_RETM   ||
    }                                                                                                                // | || [B.1] DT_ELP    ||
    SourceFormat::Toml                                                                                               // | || [B.1] DT_DEF    ||
}                                                                                                                    // | || [B.1] FN_DETE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: [Square] Generic Quote-Aware `.toml` Stream & Document Fallback Parser | Z=0 COGS ]--------------------+ || [B.2] Z=0 BOX   ||
fn parse_toml_section_name(line: &str) -> Option<&str> {                                                             // | || [B.2] FN_SEC    ||
    let inner = line.strip_prefix('[')?.strip_suffix(']')?;                                                          // | || [B.2] SC_STRP   ||
    let name = inner.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap_or(inner);                           // | || [B.2] SC_ARR    ||
    Some(trim_ascii(name))                                                                                           // | || [B.2] SC_RET    ||
}                                                                                                                    // | || [B.2] FN_SECE   ||
/** Parses any `.toml` byte stream via `visitor`, returning summary [`GenericTabletDoc`]. */                         // | || [B.2] DOC_TMS   ||
/** */                                                                                                               // | || [B.2] TM_D2     ||
/** # Errors */                                                                                                      // | || [B.2] TM_D3     ||
/** Returns [`ScanError`] on empty input, non-ASCII, `#!` shebang, or empty comments. */                             // | || [B.2] TM_D4     ||
pub fn parse_generic_toml_with_visitor<F>(                                                                           // | || [B.2] FN_TMS    ||
    raw: &[u8],                                                                                                      // | || [B.2] TMS_P1    ||
    mut visitor: F,                                                                                                  // | || [B.2] TMS_P2    ||
) -> Result<GenericTabletDoc, ScanError>                                                                             // | || [B.2] TMS_RET   ||
where                                                                                                                // | || [B.2] TMS_W     ||
    F: FnMut(&GenericRecord) -> bool,                                                                                // | || [B.2] TMS_F     ||
{                                                                                                                    // | || [B.2] TMS_OP    ||
    if raw.is_empty() { return Err(ScanError::ParityMismatch); }                                                     // | || [B.2] TMS_EMP   ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.2] TMS_ASC   ||
    let mut doc = GenericTabletDoc::empty(SourceFormat::Toml);                                                       // | || [B.2] TMS_DOC   ||
    doc.identity = parse_toml_identity(raw).ok();                                                                    // | || [B.2] TMS_ID    ||
    let mut cur_sec = FixedStr::<GENERIC_SEC_CAP>::empty();                                                          // | || [B.2] TMS_SEC   ||
    let mut brk_depth: u32 = 0;                                                                                      // | || [B.2] TMS_BRK   ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.2] TMS_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.2] TMS_LN    ||
        doc.lines_scanned = u32::try_from(ln).unwrap_or(u32::MAX);                                                   // | || [B.2] TMS_LSC   ||
        let cr_trimmed = trim_ascii(strip_cr(raw_line));                                                             // | || [B.2] TMS_CRT   ||
        if cr_trimmed.starts_with("#!") { return Err(ScanError::ExecutableViolation(ln)); }                          // | || [B.2] TMS_SHB   ||
        let line = trim_ascii(strip_toml_comment(strip_cr(raw_line)));                                               // | || [B.2] TMS_CLN   ||
        if line.is_empty() { continue; }                                                                             // | || [B.2] TMS_LEMP  ||
        if brk_depth > 0 {                                                                                           // | || [B.2] TMS_BIN   ||
            update_toml_brackets(line, &mut brk_depth);                                                              // | || [B.2] TMS_BUP   ||
            continue;                                                                                                // | || [B.2] TMS_BCT   ||
        }                                                                                                            // | || [B.2] TMS_EBIN  ||
        if let Some(sec_name) = parse_toml_section_name(line) {                                                      // | || [B.2] TMS_SCIF  ||
            let mut dummy = false;                                                                                   // | || [B.2] TMS_DM    ||
            cur_sec = clamp_fixed(sec_name, &mut dummy);                                                             // | || [B.2] TMS_SCST  ||
            doc.section_count = doc.section_count.saturating_add(1);                                                 // | || [B.2] TMS_SCIN  ||
            continue;                                                                                                // | || [B.2] TMS_SCCT  ||
        }                                                                                                            // | || [B.2] TMS_ESC   ||
        if let Some((k, v)) = parse_toml_kv(line) {                                                                  // | || [B.2] TMS_KVIF  ||
            let clean_v = unquote_toml_str(v).unwrap_or(v);                                                          // | || [B.2] TMS_UV    ||
            let mut tr = false;                                                                                      // | || [B.2] TMS_TR    ||
            let sec_fit = cur_sec;                                                                                   // | || [B.2] TMS_SFIT  ||
            let key_fit = clamp_fixed(k, &mut tr);                                                                   // | || [B.2] TMS_KFIT  ||
            let val_fit = clamp_fixed(clean_v, &mut tr);                                                             // | || [B.2] TMS_VFIT  ||
            let rec = GenericRecord {                                                                                // | || [B.2] TMS_REC   ||
                kind: GenericRecordKind::TomlKv, block: 0, room_major: 0, room_minor: 0,                             // | || [B.2] TMS_R1    ||
                line_no: u32::try_from(ln).unwrap_or(u32::MAX), section: sec_fit,                                    // | || [B.2] TMS_R2    ||
                key: key_fit, value: val_fit, truncated: tr,                                                         // | || [B.2] TMS_R3    ||
            };                                                                                                       // | || [B.2] TMS_RECE  ||
            doc.push_record(rec);                                                                                    // | || [B.2] TMS_PSH   ||
            update_toml_brackets(v, &mut brk_depth);                                                                 // | || [B.2] TMS_VBK   ||
            if !visitor(&rec) { return Ok(doc); }                                                                    // | || [B.2] TMS_VIS   ||
        }                                                                                                            // | || [B.2] TMS_EKV   ||
    }                                                                                                                // | || [B.2] TMS_ELP   ||
    if doc.section_count == 0 && doc.total_records_seen == 0 {                                                       // | || [B.2] TMS_ECHK  ||
        return Err(ScanError::ParityMismatch);                                                                       // | || [B.2] TMS_ERET  ||
    }                                                                                                                // | || [B.2] TMS_EECH  ||
    Ok(doc)                                                                                                          // | || [B.2] TMS_OK    ||
}                                                                                                                    // | || [B.2] FN_TMSE   ||
/** Parses any 7-bit ASCII `.toml` input into bounded [`GenericTabletDoc`]. */                                       // | || [B.2] DOC_TM    ||
/** */                                                                                                               // | || [B.2] TMD_2     ||
/** # Errors */                                                                                                      // | || [B.2] TMD_3     ||
/** Returns [`ScanError`] if empty, non-ASCII, `#!` executable, or devoid of TOML keys. */                           // | || [B.2] TMD_4     ||
pub fn parse_generic_toml(raw: &[u8]) -> Result<GenericTabletDoc, ScanError> {                                       // | || [B.2] FN_TM     ||
    parse_generic_toml_with_visitor(raw, |_| true)                                                                   // | || [B.2] TM_CALL   ||
}                                                                                                                    // | || [B.2] FN_TME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: <Triangle> Geometric Option A `.tablet` Fallback Parser & Format Dispatch | Z=0 COGS ]-----------------+ || [B.3] Z=0 BOX   ||
fn is_tablet_ident_key(s: &str) -> bool {                                                                            // | || [B.3] FN_IDK    ||
    !s.is_empty() && s.len() <= 36 && !s.starts_with("http") && !s.starts_with("//")                                 // | || [B.3] IDK_1     ||
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b'@'))                    // | || [B.3] IDK_2     ||
}                                                                                                                    // | || [B.3] FN_IDKE   ||
fn should_skip_tablet_inner(s: &str) -> bool {                                                                       // | || [B.3] FN_SKP    ||
    s.is_empty() || s.starts_with('+') || s.starts_with("---") || s.starts_with("===")                               // | || [B.3] SKP_1     ||
        || s.starts_with("ROOM ")                                                                                    // | || [B.3] SKP_2     ||
}                                                                                                                    // | || [B.3] FN_SKPE   ||
fn split_pipe_segments<'a>(inner: &'a str, out: &mut [&'a str; GENERIC_MAX_COLS]) -> usize {                         // | || [B.3] FN_SPL    ||
    let mut s = trim_ascii(inner);                                                                                   // | || [B.3] SPL_S     ||
    if let Some(stripped) = s.strip_prefix('|') { s = trim_ascii(stripped); }                                        // | || [B.3] SPL_L     ||
    if let Some(stripped) = s.strip_suffix('|') { s = trim_ascii(stripped); }                                        // | || [B.3] SPL_R     ||
    let mut count = 0usize;                                                                                          // | || [B.3] SPL_CNT   ||
    for part in s.split('|') {                                                                                       // | || [B.3] SPL_LP    ||
        let tok = trim_ascii(part);                                                                                  // | || [B.3] SPL_TOK   ||
        if !tok.is_empty() && count < GENERIC_MAX_COLS {                                                             // | || [B.3] SPL_ADD   ||
            out[count] = tok;                                                                                        // | || [B.3] SPL_SET   ||
            count += 1;                                                                                              // | || [B.3] SPL_INC   ||
        }                                                                                                            // | || [B.3] SPL_EADD  ||
    }                                                                                                                // | || [B.3] SPL_ELP   ||
    count                                                                                                            // | || [B.3] SPL_RET   ||
}                                                                                                                    // | || [B.3] FN_SPLE   ||
fn segment_is_kv_cell(seg: &str) -> bool {                                                                           // | || [B.3] FN_SGKV   ||
    seg.split_once(':')                                                                                              // | || [B.3] SGK_SP    ||
        .is_some_and(|(k, v)| is_tablet_ident_key(trim_ascii(k)) && !trim_ascii(v).is_empty())                       // | || [B.3] SGK_PR    ||
}                                                                                                                    // | || [B.3] FN_SGKVE  ||
fn process_tablet_row<F>(                                                                                            // | || [B.3] FN_PTR    ||
    inner: &str, block: u8, room: (u8, u8), ln: usize,                                                               // | || [B.3] PTR_P1    ||
    doc: &mut GenericTabletDoc, visitor: &mut F,                                                                     // | || [B.3] PTR_P2    ||
) -> bool                                                                                                            // | || [B.3] PTR_RET   ||
where                                                                                                                // | || [B.3] PTR_W     ||
    F: FnMut(&GenericRecord) -> bool,                                                                                // | || [B.3] PTR_F     ||
{                                                                                                                    // | || [B.3] PTR_OP    ||
    let trimmed = trim_ascii(inner);                                                                                 // | || [B.3] PTR_TRM   ||
    if should_skip_tablet_inner(trimmed) { return true; }                                                            // | || [B.3] PTR_SKP   ||
    let mut dummy_sec = false;                                                                                       // | || [B.3] PTR_DS    ||
    let sec = format_room_label(block, room, &mut dummy_sec);                                                        // | || [B.3] PTR_SEC   ||
    let line_u32 = u32::try_from(ln).unwrap_or(u32::MAX);                                                            // | || [B.3] PTR_LN    ||
    if trimmed.contains('|') {                                                                                       // | || [B.3] PTR_PIF   ||
        let mut cols = [""; GENERIC_MAX_COLS];                                                                       // | || [B.3] PTR_COLS  ||
        let n = split_pipe_segments(trimmed, &mut cols);                                                             // | || [B.3] PTR_N     ||
        if n == 0 || should_skip_tablet_inner(cols[0]) { return true; }                                              // | || [B.3] PTR_N0    ||
        if cols[..n].iter().all(|seg| segment_is_kv_cell(seg)) {                                                     // | || [B.3] PTR_KAIF  ||
            for seg in &cols[..n] {                                                                                  // | || [B.3] PTR_KLP   ||
                let Some((k, v)) = seg.split_once(':') else { continue; };                                           // | || [B.3] PTR_KSP   ||
                let mut tr = dummy_sec;                                                                              // | || [B.3] PTR_TR1   ||
                let rec = GenericRecord {                                                                            // | || [B.3] PTR_KR    ||
                    kind: GenericRecordKind::TabletCell, block,                                                      // | || [B.3] PTR_KR1A  ||
                    room_major: room.0, room_minor: room.1,                                                          // | || [B.3] PTR_KR1B  ||
                    line_no: line_u32, section: sec,                                                                 // | || [B.3] PTR_KR2   ||
                    key: clamp_fixed(trim_ascii(k), &mut tr),                                                        // | || [B.3] PTR_KR3   ||
                    value: clamp_fixed(trim_ascii(v), &mut tr), truncated: tr,                                       // | || [B.3] PTR_KR4   ||
                };                                                                                                   // | || [B.3] PTR_KRE   ||
                doc.push_record(rec);                                                                                // | || [B.3] PTR_KPSH  ||
                if !visitor(&rec) { return false; }                                                                  // | || [B.3] PTR_KVIS  ||
            }                                                                                                        // | || [B.3] PTR_KELP  ||
            return true;                                                                                             // | || [B.3] PTR_KRET  ||
        }                                                                                                            // | || [B.3] PTR_EKAF  ||
        let mut val_buf = [0u8; GENERIC_VAL_CAP];                                                                    // | || [B.3] PTR_VB    ||
        let (mut vpos, mut tr) = (0usize, dummy_sec);                                                                // | || [B.3] PTR_VP    ||
        for seg in &cols[1..n] { append_join_pipe(&mut val_buf, &mut vpos, seg, &mut tr); }                          // | || [B.3] PTR_JLP   ||
        let val_str = core::str::from_utf8(&val_buf[..vpos]).unwrap_or("");                                          // | || [B.3] PTR_VS    ||
        let rec = GenericRecord {                                                                                    // | || [B.3] PTR_RR    ||
            kind: GenericRecordKind::TabletRow, block, room_major: room.0, room_minor: room.1,                       // | || [B.3] PTR_RR1   ||
            line_no: line_u32, section: sec, key: clamp_fixed(cols[0], &mut tr),                                     // | || [B.3] PTR_RR2   ||
            value: clamp_fixed(val_str, &mut tr), truncated: tr,                                                     // | || [B.3] PTR_RR3   ||
        };                                                                                                           // | || [B.3] PTR_RRE   ||
        doc.push_record(rec);                                                                                        // | || [B.3] PTR_RPSH  ||
        return visitor(&rec);                                                                                        // | || [B.3] PTR_RVIS  ||
    }                                                                                                                // | || [B.3] PTR_EPIF  ||
    let mut cell = trimmed;                                                                                          // | || [B.3] PTR_CEL   ||
    if let Some(s) = cell.strip_prefix(':') { cell = trim_ascii(s); }                                                // | || [B.3] PTR_CL    ||
    if let Some(s) = cell.strip_suffix(':') { cell = trim_ascii(s); }                                                // | || [B.3] PTR_CR    ||
    let split = cell.split_once(':').or_else(|| cell.split_once('='));                                               // | || [B.3] PTR_CSP   ||
    if let Some((k, v)) = split {                                                                                    // | || [B.3] PTR_CIF   ||
        let tk = trim_ascii(k);                                                                                      // | || [B.3] PTR_CTK   ||
        let tv = trim_ascii(v);                                                                                      // | || [B.3] PTR_CTV   ||
        if !tk.is_empty() && !tv.is_empty() {                                                                        // | || [B.3] PTR_CNZ   ||
            let mut tr = dummy_sec;                                                                                  // | || [B.3] PTR_CTR   ||
            let rec = GenericRecord {                                                                                // | || [B.3] PTR_CREC  ||
                kind: GenericRecordKind::TabletCell, block, room_major: room.0, room_minor: room.1,                  // | || [B.3] PTR_CR1   ||
                line_no: line_u32, section: sec, key: clamp_fixed(tk, &mut tr),                                      // | || [B.3] PTR_CR2   ||
                value: clamp_fixed(tv, &mut tr), truncated: tr,                                                      // | || [B.3] PTR_CR3   ||
            };                                                                                                       // | || [B.3] PTR_CRECE ||
            doc.push_record(rec);                                                                                    // | || [B.3] PTR_CPSH  ||
            return visitor(&rec);                                                                                    // | || [B.3] PTR_CVIS  ||
        }                                                                                                            // | || [B.3] PTR_ECNZ  ||
    }                                                                                                                // | || [B.3] PTR_ECIF  ||
    true                                                                                                             // | || [B.3] PTR_OK    ||
}                                                                                                                    // | || [B.3] FN_PTRE   ||
/** Parses any `.tablet` stream via `visitor`, enforcing walls, W^X & 5 blocks. */                                   // | || [B.3] DOC_TBS   ||
/** */                                                                                                               // | || [B.3] TBS_D2    ||
/** # Errors */                                                                                                      // | || [B.3] TBS_D3    ||
/** Returns [`ScanError`] on empty bytes, `#!` shebang, wall/pillar fracture, or missing blocks. */                  // | || [B.3] TBS_D4    ||
pub fn parse_generic_tablet_with_visitor<F>(                                                                         // | || [B.3] FN_TBS    ||
    raw: &[u8],                                                                                                      // | || [B.3] TBS_P1    ||
    mut visitor: F,                                                                                                  // | || [B.3] TBS_P2    ||
) -> Result<GenericTabletDoc, ScanError>                                                                             // | || [B.3] TBS_RET   ||
where                                                                                                                // | || [B.3] TBS_W     ||
    F: FnMut(&GenericRecord) -> bool,                                                                                // | || [B.3] TBS_F     ||
{                                                                                                                    // | || [B.3] TBS_OP    ||
    if raw.is_empty() { return Err(ScanError::ParityMismatch); }                                                     // | || [B.3] TBS_EMP   ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.3] TBS_ASC   ||
    let mut doc = GenericTabletDoc::empty(SourceFormat::Tablet);                                                     // | || [B.3] TBS_DOC   ||
    doc.identity = parse_tablet_identity(raw).ok();                                                                  // | || [B.3] TBS_ID    ||
    let mut vcur = TabletVaultCursor::new();                                                                         // | || [B.3] TBS_CUR   ||
    let mut last_room: (u8, (u8, u8)) = (0, (0, 0));                                                                 // | || [B.3] TBS_LRM   ||
    let mut stopped = false;                                                                                         // | || [B.3] TBS_STP   ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.3] TBS_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.3] TBS_LN    ||
        doc.lines_scanned = u32::try_from(ln).unwrap_or(u32::MAX);                                                   // | || [B.3] TBS_LSC   ||
        let Some(row) = vcur.step(raw_line, ln)? else { continue; };                                                 // | || [B.3] TBS_ST    ||
        let tag = (vcur.active_block, vcur.active_room);                                                             // | || [B.3] TBS_TAG   ||
        if tag != last_room {                                                                                        // | || [B.3] TBS_RMIF  ||
            doc.section_count = doc.section_count.saturating_add(1);                                                 // | || [B.3] TBS_SINC  ||
            last_room = tag;                                                                                         // | || [B.3] TBS_LSET  ||
        }                                                                                                            // | || [B.3] TBS_ERM   ||
        if !stopped {                                                                                                // | || [B.3] TBS_PRC   ||
            stopped = !process_tablet_row(                                                                           // | || [B.3] TBS_PRCB  ||
                row.inner, tag.0, tag.1, ln, &mut doc, &mut visitor,                                                 // | || [B.3] TBS_PRCC  ||
            );                                                                                                       // | || [B.3] TBS_PRCE  ||
        }                                                                                                            // | || [B.3] TBS_EPRC  ||
    }                                                                                                                // | || [B.3] TBS_ELP   ||
    vcur.finish()?;                                                                                                  // | || [B.3] TBS_FIN   ||
    Ok(doc)                                                                                                          // | || [B.3] TBS_OK    ||
}                                                                                                                    // | || [B.3] FN_TBSE   ||
/** Parses any Option A `.tablet` byte slice into bounded [`GenericTabletDoc`]. */                                   // | || [B.3] DOC_TB    ||
/** */                                                                                                               // | || [B.3] TBD_2     ||
/** # Errors */                                                                                                      // | || [B.3] TBD_3     ||
/** Returns [`ScanError`] on collider fracture, `#!` shebang, or missing blocks. */                                  // | || [B.3] TBD_4     ||
pub fn parse_generic_tablet(raw: &[u8]) -> Result<GenericTabletDoc, ScanError> {                                     // | || [B.3] FN_TB     ||
    parse_generic_tablet_with_visitor(raw, |_| true)                                                                 // | || [B.3] TB_CALL   ||
}                                                                                                                    // | || [B.3] FN_TBE    ||
/** Auto-detects `.toml` vs `.tablet` and parses via generic fallback streaming `visitor`. */                        // | || [B.3] DOC_ANYS  ||
/** */                                                                                                               // | || [B.3] ANYS_2    ||
/** # Errors */                                                                                                      // | || [B.3] ANYS_3    ||
/** Propagates [`ScanError`] from the dispatched fallback TOML or `.tablet` parser. */                               // | || [B.3] ANYS_4    ||
pub fn parse_any_document_with_visitor<F>(                                                                           // | || [B.3] FN_ANYS   ||
    raw: &[u8],                                                                                                      // | || [B.3] ANYS_P1   ||
    visitor: F,                                                                                                      // | || [B.3] ANYS_P2   ||
) -> Result<GenericTabletDoc, ScanError>                                                                             // | || [B.3] ANYS_RET  ||
where                                                                                                                // | || [B.3] ANYS_W    ||
    F: FnMut(&GenericRecord) -> bool,                                                                                // | || [B.3] ANYS_F    ||
{                                                                                                                    // | || [B.3] ANYS_OP   ||
    match detect_document_format(raw) {                                                                              // | || [B.3] ANYS_MAT  ||
        SourceFormat::Tablet => parse_generic_tablet_with_visitor(raw, visitor),                                     // | || [B.3] ANYS_TB   ||
        SourceFormat::Toml | SourceFormat::Compiled => {                                                             // | || [B.3] ANYS_TMA  ||
            parse_generic_toml_with_visitor(raw, visitor)                                                            // | || [B.3] ANYS_TMB  ||
        }                                                                                                            // | || [B.3] ANYS_TME  ||
    }                                                                                                                // | || [B.3] ANYS_EMAT ||
}                                                                                                                    // | || [B.3] FN_ANYSE  ||
/** Auto-detects format and parses any `.toml` or `.tablet` into [`GenericTabletDoc`]. */                            // | || [B.3] DOC_ANY   ||
/** */                                                                                                               // | || [B.3] ANY_2     ||
/** # Errors */                                                                                                      // | || [B.3] ANY_3     ||
/** Propagates [`ScanError`] if format guards, W^X rules, or Vault borders fail. */                                  // | || [B.3] ANY_4     ||
pub fn parse_any_document(raw: &[u8]) -> Result<GenericTabletDoc, ScanError> {                                       // | || [B.3] FN_ANY    ||
    parse_any_document_with_visitor(raw, |_| true)                                                                   // | || [B.3] ANY_CALL  ||
}                                                                                                                    // | || [B.3] FN_ANYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Handles any future TOML or tablet file safely without waiting on custom readers.       : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Streaming closure + bounded 32-slot doc compose without alloc or drift. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Compile-Time Bounds Pins, Self-Audit & 4-Section Tests                            || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 3 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] Generic Cap Pins | [A.2] [VALIDATE] Self-Audit | [A.3] 4 DAR Unit Tests                  :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Proves empty inputs, #! traps, broken walls, and multi-line arrays cannot fool fallback.  :   | || [A.0] HUMAN     ||
// || |   : WHY Systems: Verification locks 3 const pins; Validation exercises W^X, brackets & 4 DAR unit sections. :   | || [A.0] ENGINE    ||
// || |   : Signal Triad: Catch=GenericRecord | Throw=ScanError | Tripwire=W^X/Wall/bracket (+1/0/-1/NULL T4)       :   | || [A.0] TRIAD     ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=3|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Generic Capacity & Vault Pins | Z=0 PINS ]---------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(GENERIC_MAX_RECORDS == 32);                                                                    // | || [A.1] PIN_MREC  ||
const _: () = assert!(GENERIC_KEY_CAP == 48 && GENERIC_VAL_CAP == 96);                                               // | || [A.1] PIN_CAPS  ||
const _: () = assert!(TABLET_VAULT_COLS == 143 && GENERIC_MAX_COLS == 16);                                           // | || [A.1] PIN_COLS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory Generic Fallback Reader Self-Audit Probe | Z=0 AUDIT ]-----------------------+ || [A.2] Z=0 BOX   ||
/** Verifies empty, W^X shebang, wall fracture, TOML array & `.tablet` fallback. */                                  // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns static error if W^X guards, format dispatch, or arrays drift. */                                         // | || [A.2] DOC_SA4   ||
pub fn tablet_reader_self_audit() -> Result<(), &'static str> {                                                      // | || [A.2] FN_SA     ||
    if parse_generic_toml(b"").is_ok() || parse_generic_tablet(b"").is_ok() {                                        // | || [A.2] SA_EMP    ||
        return Err("tablet reader self-audit failed: empty input accepted");                                         // | || [A.2] SA_EMPE   ||
    }                                                                                                                // | || [A.2] SA_EEND   ||
    if parse_any_document(b"#!/bin/sh\n") != Err(ScanError::ExecutableViolation(1))                                  // | || [A.2] SA_WX1    ||
        || parse_generic_tablet(b"#!/bin/sh\n") != Err(ScanError::ExecutableViolation(1))                            // | || [A.2] SA_WX2    ||
    {                                                                                                                // | || [A.2] SA_WXCHK  ||
        return Err("tablet reader self-audit failed: W^X shebang bypassed");                                         // | || [A.2] SA_WXE    ||
    }                                                                                                                // | || [A.2] SA_WXEND  ||
    if parse_any_document(b"| bad_width |\n") != Err(ScanError::WallFracture(1)) {                                   // | || [A.2] SA_WF     ||
        return Err("tablet reader self-audit failed: short-wall fracture bypassed");                                 // | || [A.2] SA_WFE    ||
    }                                                                                                                // | || [A.2] SA_WFEND  ||
    let sample = concat!(                                                                                            // | || [A.2] SA_SMP1   ||
        "# Option A comment\n[trit_cfg]\n",                                                                          // | || [A.2] SA_SMP2   ||
        "items = [\n  \"[not_sec]\",\n  \"ok\"\n]\nradix = 3\n",                                                     // | || [A.2] SA_SMP3   ||
    );                                                                                                               // | || [A.2] SA_SMP4   ||
    if detect_document_format(sample.as_bytes()) != SourceFormat::Toml {                                             // | || [A.2] SA_DF     ||
        return Err("tablet reader self-audit failed: comment TOML misdetected");                                     // | || [A.2] SA_DFE    ||
    }                                                                                                                // | || [A.2] SA_EDEF   ||
    let Ok(doc) = parse_any_document(sample.as_bytes()) else {                                                       // | || [A.2] SA_PRS    ||
        return Err("tablet reader self-audit failed: TOML fallback parse failed");                                   // | || [A.2] SA_PRSE   ||
    };                                                                                                               // | || [A.2] SA_EPRS   ||
    if doc.find_key(Some("trit_cfg"), "radix").is_none_or(|r| r.value.as_str() != "3") {                             // | || [A.2] SA_FND    ||
        return Err("tablet reader self-audit failed: bracket scope lost [trit_cfg]");                                // | || [A.2] SA_FNDE   ||
    }                                                                                                                // | || [A.2] SA_EFND   ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Arbitrary TOML with `#` Headers, Arrays & Key Lookup)                                 // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_tablet_reader_sec1_always_pass_toml_fallback() {                                                         // | || [A.3] T1_FN     ||
        let src = b"# || BLOCK 1 ||\n[trit]\nlist = [\n  \"[fake]\",\n]\nrung = 5\n";                                // | || [A.3] T1_SRC    ||
        assert_eq!(detect_document_format(src), SourceFormat::Toml);                                                 // | || [A.3] T1_DET    ||
        let doc = parse_any_document(src).unwrap();                                                                  // | || [A.3] T1_PRS    ||
        assert_eq!(doc.section_count, 1);                                                                            // | || [A.3] T1_SEC    ||
        assert_eq!(doc.find_key(Some("trit"), "rung").unwrap().value.as_str(), "5");                                 // | || [A.3] T1_FND    ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Empty Input, Comment-Only, Shebang W^X & Wall Fracture Traps)                          // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_tablet_reader_sec2_never_fail_rejects_wx_and_walls() {                                                   // | || [A.3] T2_FN     ||
        assert_eq!(parse_generic_toml(b"# only comments\n"), Err(ScanError::ParityMismatch));                        // | || [A.3] T2_CMT    ||
        assert_eq!(                                                                                                  // | || [A.3] T2_SHB1   ||
            parse_any_document(b"#!/usr/bin/env bash\n"),                                                            // | || [A.3] T2_SHB2   ||
            Err(ScanError::ExecutableViolation(1)),                                                                  // | || [A.3] T2_SHB3   ||
        );                                                                                                           // | || [A.3] T2_SHBE   ||
        assert_eq!(parse_any_document(b"+===short\n"), Err(ScanError::WallFracture(1)));                             // | || [A.3] T2_WAL    ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Minimal 5-Block `.tablet` Cells, Pipe Rows & Stream Parse)                             // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_tablet_reader_sec3_invariants_tablet_rows_and_stream_cap() {                                             // | || [A.3] T3_FN     ||
        let mut tab = [b' '; 101 * 8];                                                                               // | || [A.3] T3_BUF    ||
        let rows: [&[u8]; 8] = [                                                                                     // | || [A.3] T3_ROWS   ||
            b"BLOCK 1: META", b"wx_safe : true", b"BLOCK 2: OPEN", b"| id : ok | ver : 5 |",                         // | || [A.3] T3_R1     ||
            b"BLOCK 3: BODY", b"| 3^3 | 27 | carry |", b"BLOCK 4: AUDIT", b"BLOCK 5: CLOSE",                         // | || [A.3] T3_R2     ||
        ];                                                                                                           // | || [A.3] T3_RE     ||
        for (i, label) in rows.iter().enumerate() {                                                                  // | || [A.3] T3_LP     ||
            let off = i * 101;                                                                                       // | || [A.3] T3_OFF    ||
            tab[off] = b'|'; tab[off + 76] = b'|'; tab[off + 99] = b'|'; tab[off + 100] = b'\n';                     // | || [A.3] T3_W      ||
            tab[off + 2..off + 2 + label.len()].copy_from_slice(label);                                              // | || [A.3] T3_LBL    ||
            tab[off + 78..off + 85].copy_from_slice(b"wx_safe");                                                     // | || [A.3] T3_WX     ||
        }                                                                                                            // | || [A.3] T3_ELP    ||
        assert_eq!(detect_document_format(&tab), SourceFormat::Tablet);                                              // | || [A.3] T3_DET    ||
        let doc = parse_any_document(&tab).unwrap();                                                                 // | || [A.3] T3_PRS    ||
        assert_eq!(doc.find_key(None, "id").unwrap().value.as_str(), "ok");                                          // | || [A.3] T3_ID     ||
        assert_eq!(doc.find_key(None, "3^3").unwrap().value.as_str(), "27 | carry");                                 // | || [A.3] T3_ROW    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_tablet_reader_sec4_emergence_self_audit_and_readiness() {                                                // | || [A.3] T4_FN     ||
        assert!(tablet_reader_self_audit().is_ok());                                                                 // | || [A.3] T4_A1     ||
        assert!(is_tablet_reader_ready());                                                                           // | || [A.3] T4_A2     ||
        assert_eq!(tablet_reader_status(), "READY");                                                                 // | || [A.3] T4_A3     ||
        let mod_id = TABLET_READER_MODULE_ID;                                                                        // | || [A.3] T4_ID     ||
        assert_eq!(mod_id, "omnicode.track0.bedrock.readers.tablet");                                                // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Ezra 7:10 Seal                                   || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms generic TOML and .tablet fallback parsing agrees before unknown data loads cleanly.      | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_tablet_reader_ready(), tablet_reader_status(), TABLET_READER_MODULE_ID & T4 switches.   | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 3 static pins, tablet_reader_self_audit(), and 4 test sections.            | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the generic fallback reader passes [`tablet_reader_self_audit`]. */                          // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tablet_reader_ready() -> bool { tablet_reader_self_audit().is_ok() }                                       // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 generic fallback status queries. */                             // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn tablet_reader_status() -> &'static str {                                                                      // | || [C.1] FN_STS1   ||
    if is_tablet_reader_ready() { "READY" } else { "UNAVAILABLE" }                                                   // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 3 static pins + tablet_reader_self_audit + 4 test sections green; generic fallback verified.     | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Fallback reader idle on bench waiting for arbitrary .toml or .tablet bytes from callers.         | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Empty input, comment-only TOML, or malformed vault border snaps back cleanly via ScanError.      | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> W^X shebang injection (#!) or missing Vault block halts generic intake cleanly.                  | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Generic Fallback Reader Module Identity Seal | Z=0 SEAL ]----------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 Floor 4 generic TOML and `.tablet` fallback reader. */                      // | || [C.3] DOC_ID    ||
pub const TABLET_READER_MODULE_ID: &str = "omnicode.track0.bedrock.readers.tablet";                                  // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Ezra 7:10) | Z=-1 SANCTUARY ]-----------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | PREPARED HEART TO SEEK AND TEACH STATUTES ] - - - - - - - - - - - - - - - - - - - - + || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Isaiah 53:8 (open:WEB) [C77.12[--00-]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "He was taken away by oppression and judgment; and as for his generation, who considered that he was cut"   : || [Z:-1] VERSE    ||
// ||   :   "off out of the land of the living and stricken for the disobedience of my people?"                         : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
