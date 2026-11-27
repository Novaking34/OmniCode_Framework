// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Dual-Format Zero-Heap Sentinels Reader (.toml/.tablet)        | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/sentinels/reader.rs                        | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.sentinels.reader                                                         | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Dual Sentinels Reader)                                    | || [M.2] LAYER     ||
// || | @archetype     bedrock | zero_heap_dual_reader                                                                  | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Tryte5 Control Plane (`SentinelTable`)                                          | || [M.4] SYSTEM    ||
// || | @role          Parse Both sentinels.toml & sentinels.tablet Into Verified SentinelTable                         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Dual Sentinels Reader)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std pure core | C include/bedrock/sentinels/reader.h parity             | || [M.5] CHASSIS   ||
// || | @scale         O(N) single-pass byte scan with zero heap allocations; O(1) SentinelTrace spans                  | || [M.5] SCALE     ||
// || | @seams         in: data/abi/sentinels.{toml,tablet} | peers: sentinels/reader.h | out: SentinelTable            | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 143@123 Option A, 140@120 transitional & 100@77 legacy walls + W^X passivity.        | || [M.6] INVAR 2   ||
// || |                3. Verifies 4 sub-bands, 13 sentinel bytes (byte_dec == byte_hex), & exact SourceOrigin lines.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Psalms 19:7                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "The law of the LORD is perfect, converting the soul: the testimony of the LORD                             : || [Z:-1] ANCHOR   ||
// ||   :    is sure, making wise the simple."                                                                          : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Proverbs 16:20                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "He who heeds the Word finds prosperity. Whoever trusts in Yahweh is blessed."                              : || [Z:-1] LIGHT    ||
// ||   : @principle Pure core dual TOML and tablet sentinel parsers converge identically without allocation            : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f860526f38187ea24c6edbc2:42f00a59fb0b934b1e68f3d8bc2db85739b8ba4ef66da9e5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Reads both the key-value sentinel list (.toml) and Option A 143-col geometric vault  : || [Z:-1] HUMAN    ||
// ||   :     (.tablet) into one checked 13-slot table so neither witness can silently drift or drop a fault light.     : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pure core finite-state parsers reporting exact 1-based SourceOrigin   : || [Z:-1] ENGINE   ||
// ||   :     spans and mapping every W^X, wall, pillar, field, or parity error onto 0xF3 / 0xF9 / 0xFB ScanError.      : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual Reader Docs, Imports & Accumulators           || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 TomlSection | O.3 PendingBand | O.4 PendingSentinel | O.5 Model | O.6 Posture      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Imports | Z=0 MACHINE SURFACE ]---------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Dual-format `.toml` and `.tablet` zero-heap parsers for [`SentinelTable`]. */                                    // | || [O.1] DOC_M1    ||
/*! */                                                                                                               // | || [O.1] DOC_M2    ||
/*! # Examples */                                                                                                    // | || [O.1] DOC_M3    ||
/*! */                                                                                                               // | || [O.1] DOC_M4    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M5    ||
/*! use omnicode_track0::sentinels::reader::sentinel_reader_self_audit; */                                           // | || [O.1] DOC_M6    ||
/*! assert!(sentinel_reader_self_audit().is_ok()); */                                                                // | || [O.1] DOC_M7    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M8    ||
use crate::scan::{                                                                                                   // | || [O.1] USE_SCN1  ||
    FixedStr, ScanError, SourceFormat, SourceOrigin, SourceZone, TABLET_VAULT_COLS, TabletRow,                       // | || [O.1] USE_SCN2  ||
    clamp_u16, extract_gutter_bracket, parse_block_marker, parse_bool_ascii, parse_room_marker,                      // | || [O.1] USE_SCN3  ||
    parse_toml_kv, parse_u16_dec, parse_u8_dec, parse_u8_hex, parse_u8_range, split_pipes,                           // | || [O.1] USE_SCN4  ||
    strip_cr, strip_toml_comment, trim_ascii, unquote_toml_str, validate_ascii,                                      // | || [O.1] USE_SCN5  ||
    validate_tablet_line,                                                                                            // | || [O.1] USE_SCN6  ||
};                                                                                                                   // | || [O.1] USE_SCN7  ||
use crate::sentinels::{                                                                                              // | || [O.1] USE_SNT1  ||
    BAND_COUNT, BandSpec, SENTINEL_BYTE_MIN, SENTINEL_COUNT, SENTINEL_MACRO_CAP,                                     // | || [O.1] USE_SNT2  ||
    SENTINEL_SYMBOL_CAP, SentinelBand, SentinelSpec, SentinelTable, SentinelTrace, T4State,                          // | || [O.1] USE_SNT3  ||
};                                                                                                                   // | || [O.1] USE_SNT4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Incremental TOML Section State Machine | Z=0 FIREWALL ]------------------------------------------------+ || [O.2] Z=0 BOX   ||
#[derive(Clone, Copy, PartialEq, Eq)]                                                                                // | || [O.2] TS_DRV    ||
enum TomlSection { Other, Tryte5, Bands, Sentinels }                                                                 // | || [O.2] EN_TS     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Zero-Heap Pending Band Accumulator & Flush | Z=0 BOUNDS ]----------------------------------------------+ || [O.3] Z=0 BOX   ||
#[derive(Clone, Copy)]                                                                                               // | || [O.3] PB_DRV    ||
struct PendingBand {                                                                                                 // | || [O.3] ST_PB     ||
    band: Option<SentinelBand>,                                                                                      // | || [O.3] PB_BND    ||
    byte_min: Option<u8>,                                                                                            // | || [O.3] PB_MN     ||
    byte_max: Option<u8>,                                                                                            // | || [O.3] PB_MX     ||
    slot_count: Option<u8>,                                                                                          // | || [O.3] PB_SC     ||
    origin: SourceOrigin,                                                                                            // | || [O.3] PB_OR     ||
}                                                                                                                    // | || [O.3] PB_END    ||
impl PendingBand {                                                                                                   // | || [O.3] IMPL_PB   ||
    const fn empty() -> Self {                                                                                       // | || [O.3] PB_EM     ||
        Self {                                                                                                       // | || [O.3] PB_EM1    ||
            band: None, byte_min: None, byte_max: None, slot_count: None,                                            // | || [O.3] PB_EM2    ||
            origin: SourceOrigin::empty(SourceFormat::Toml),                                                         // | || [O.3] PB_EM3    ||
        }                                                                                                            // | || [O.3] PB_EM4    ||
    }                                                                                                                // | || [O.3] PB_EME    ||
    fn flush_into(                                                                                                   // | || [O.3] PB_FL     ||
        &mut self, table: &mut SentinelTable, trace: &mut SentinelTrace,                                             // | || [O.3] PB_FL_P1  ||
        seen: &mut [bool; BAND_COUNT],                                                                               // | || [O.3] PB_FL_P2  ||
    ) -> Result<(), ScanError> {                                                                                     // | || [O.3] PB_FL_R   ||
        let ln = self.origin.line_start as usize;                                                                    // | || [O.3] PB_FLLN   ||
        let band = self.band.ok_or(ScanError::InvalidField(ln))?;                                                    // | || [O.3] PB_FL1    ||
        let byte_min = self.byte_min.ok_or(ScanError::InvalidField(ln))?;                                            // | || [O.3] PB_FL2    ||
        let byte_max = self.byte_max.ok_or(ScanError::InvalidField(ln))?;                                            // | || [O.3] PB_FL3    ||
        let slot_count = self.slot_count.ok_or(ScanError::InvalidField(ln))?;                                        // | || [O.3] PB_FL4    ||
        let idx = band as usize;                                                                                     // | || [O.3] PB_FLI    ||
        if seen[idx] { return Err(ScanError::ParityMismatch); }                                                      // | || [O.3] PB_FLS    ||
        seen[idx] = true;                                                                                            // | || [O.3] PB_FLS2   ||
        table.bands[idx] = BandSpec { band, byte_min, byte_max, slot_count };                                        // | || [O.3] PB_FLT    ||
        trace.band_origins[idx] = self.origin;                                                                       // | || [O.3] PB_FLO    ||
        *self = Self::empty();                                                                                       // | || [O.3] PB_FLR    ||
        Ok(())                                                                                                       // | || [O.3] PB_FLOK   ||
    }                                                                                                                // | || [O.3] PB_FLE    ||
}                                                                                                                    // | || [O.3] END_PB    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Zero-Heap Pending Sentinel Accumulator & Flush | Z=0 SURFACE ]-----------------------------------------+ || [O.4] Z=0 BOX   ||
#[derive(Clone, Copy)]                                                                                               // | || [O.4] PS_DRV    ||
struct PendingSentinel {                                                                                             // | || [O.4] ST_PS     ||
    byte_dec: Option<u8>,                                                                                            // | || [O.4] PS_DEC    ||
    byte_hex: Option<u8>,                                                                                            // | || [O.4] PS_HEX    ||
    band: Option<SentinelBand>,                                                                                      // | || [O.4] PS_BND    ||
    symbol: Option<FixedStr<SENTINEL_SYMBOL_CAP>>,                                                                   // | || [O.4] PS_SYM    ||
    c_macro: Option<FixedStr<SENTINEL_MACRO_CAP>>,                                                                   // | || [O.4] PS_MAC    ||
    t4_state: Option<T4State>,                                                                                       // | || [O.4] PS_T4     ||
    recoverable: Option<bool>,                                                                                       // | || [O.4] PS_REC    ||
    origin: SourceOrigin,                                                                                            // | || [O.4] PS_OR     ||
}                                                                                                                    // | || [O.4] PS_END    ||
impl PendingSentinel {                                                                                               // | || [O.4] IMPL_PS   ||
    const fn empty() -> Self {                                                                                       // | || [O.4] PS_EM     ||
        Self {                                                                                                       // | || [O.4] PS_EM1    ||
            byte_dec: None, byte_hex: None, band: None, symbol: None, c_macro: None,                                 // | || [O.4] PS_EM2    ||
            t4_state: None, recoverable: None, origin: SourceOrigin::empty(SourceFormat::Toml),                      // | || [O.4] PS_EM3    ||
        }                                                                                                            // | || [O.4] PS_EM4    ||
    }                                                                                                                // | || [O.4] PS_EME    ||
    fn flush_into(                                                                                                   // | || [O.4] PS_FL     ||
        &mut self, table: &mut SentinelTable, trace: &mut SentinelTrace,                                             // | || [O.4] PS_FL_P1  ||
        seen: &mut [bool; SENTINEL_COUNT],                                                                           // | || [O.4] PS_FL_P2  ||
    ) -> Result<(), ScanError> {                                                                                     // | || [O.4] PS_FL_R   ||
        let ln = self.origin.line_start as usize;                                                                    // | || [O.4] PS_FLLN   ||
        let dec = self.byte_dec.ok_or(ScanError::InvalidField(ln))?;                                                 // | || [O.4] PS_FL1    ||
        let hex = self.byte_hex.ok_or(ScanError::InvalidField(ln))?;                                                 // | || [O.4] PS_FL2    ||
        if dec != hex || dec < SENTINEL_BYTE_MIN { return Err(ScanError::ParityMismatch); }                          // | || [O.4] PS_FL3    ||
        let slot = usize::from(dec - SENTINEL_BYTE_MIN);                                                             // | || [O.4] PS_FLS    ||
        if seen[slot] { return Err(ScanError::ParityMismatch); }                                                     // | || [O.4] PS_FLS2   ||
        seen[slot] = true;                                                                                           // | || [O.4] PS_FLS3   ||
        table.entries[slot] = SentinelSpec {                                                                         // | || [O.4] PS_FLT    ||
            byte_dec: dec,                                                                                           // | || [O.4] PS_FLT1   ||
            band: self.band.ok_or(ScanError::InvalidField(ln))?,                                                     // | || [O.4] PS_FLT2   ||
            symbol: self.symbol.ok_or(ScanError::InvalidField(ln))?,                                                 // | || [O.4] PS_FLT3   ||
            c_macro: self.c_macro.ok_or(ScanError::InvalidField(ln))?,                                               // | || [O.4] PS_FLT4   ||
            t4_state: self.t4_state.ok_or(ScanError::InvalidField(ln))?,                                             // | || [O.4] PS_FLT5   ||
            recoverable: self.recoverable.ok_or(ScanError::InvalidField(ln))?,                                       // | || [O.4] PS_FLT6   ||
        };                                                                                                           // | || [O.4] PS_FLTE   ||
        trace.entry_origins[slot] = self.origin;                                                                     // | || [O.4] PS_FLO    ||
        *self = Self::empty();                                                                                       // | || [O.4] PS_FLR    ||
        Ok(())                                                                                                       // | || [O.4] PS_FLOK   ||
    }                                                                                                                // | || [O.4] PS_FLE    ||
}                                                                                                                    // | || [O.4] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Reads sentinels.toml and 143-col sentinels.tablet side by side into one checked map.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap no_std parsers keep nonzero SourceOrigin line spans on stack. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Incremental TOML band/sentinel accumulators primed cleanly; yielding to Block 3 dual readers.                 : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Dual .toml and 143-Col .tablet Readers                      || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Traditional `.toml` Sentinels Reader | [B.2] Geometric `.tablet` Sentinels Vault Reader|| [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Dual Reader Cogs | Z=0 NAVIGATION MAP ]-------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   `.toml` Reader (`parse_sentinels_toml_with_trace`, `parse_sentinels_toml`)                   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> `.tablet` Reader (`parse_sentinels_tablet_with_trace`, `parse_sentinels_tablet`)             | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: {Square} Traditional `.toml` Sentinels Reader | Z=0 COGS ]---------------------------------------------+ || [B.1] Z=0 BOX   ||
fn apply_sentinels_toml_kv(                                                                                          // | || [B.1] FN_KV     ||
    section: TomlSection, (k, v): (&str, &str), ln: usize,                                                           // | || [B.1] KV_P1     ||
    table: &mut SentinelTable, trace: &mut SentinelTrace, pend: &mut (PendingBand, PendingSentinel),                 // | || [B.1] KV_P2     ||
) -> Result<(), ScanError> {                                                                                         // | || [B.1] KV_RET    ||
    match section {                                                                                                  // | || [B.1] KV_MAT    ||
        TomlSection::Tryte5 => {                                                                                     // | || [B.1] KV_T5     ||
            trace.header_origin.record_line(ln);                                                                     // | || [B.1] KV_HDR    ||
            match k {                                                                                                // | || [B.1] KV_T5M    ||
                "trits_per_tryte" => table.trits_per_tryte = parse_u8_dec(v, ln)?,                                   // | || [B.1] KV_T1     ||
                "radix_states" => table.radix_states = parse_u16_dec(v, ln)?,                                        // | || [B.1] KV_T2     ||
                "data_byte_min" => table.data_byte_min = parse_u8_dec(v, ln)?,                                       // | || [B.1] KV_T3     ||
                "data_byte_max" => table.data_byte_max = parse_u8_dec(v, ln)?,                                       // | || [B.1] KV_T4     ||
                "sentinel_byte_min" => table.sentinel_byte_min = parse_u8_dec(v, ln)?,                               // | || [B.1] KV_T5A    ||
                "sentinel_byte_max" => table.sentinel_byte_max = parse_u8_dec(v, ln)?,                               // | || [B.1] KV_T6     ||
                "binary_bridge_trits_per_byte" => table.binary_bridge_trits = parse_u8_dec(v, ln)?,                  // | || [B.1] KV_T7     ||
                "binary_bridge_states" => table.binary_bridge_states = parse_u16_dec(v, ln)?,                        // | || [B.1] KV_T8     ||
                _ => {}                                                                                              // | || [B.1] KV_TD     ||
            }                                                                                                        // | || [B.1] KV_T5ME   ||
        }                                                                                                            // | || [B.1] KV_T5E    ||
        TomlSection::Bands => {                                                                                      // | || [B.1] KV_BN     ||
            pend.0.origin.record_line(ln);                                                                           // | || [B.1] KV_BO     ||
            match k {                                                                                                // | || [B.1] KV_BNM    ||
                "id" => {                                                                                            // | || [B.1] KV_BID    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                 // | || [B.1] KV_BS     ||
                    pend.0.band = Some(                                                                              // | || [B.1] KV_BB1    ||
                        SentinelBand::from_id(s).ok_or(ScanError::InvalidField(ln))?,                                // | || [B.1] KV_BB2    ||
                    );                                                                                               // | || [B.1] KV_BB3    ||
                }                                                                                                    // | || [B.1] KV_BIDE   ||
                "byte_min" => pend.0.byte_min = Some(parse_u8_dec(v, ln)?),                                          // | || [B.1] KV_BMN    ||
                "byte_max" => pend.0.byte_max = Some(parse_u8_dec(v, ln)?),                                          // | || [B.1] KV_BMX    ||
                "slot_count" => pend.0.slot_count = Some(parse_u8_dec(v, ln)?),                                      // | || [B.1] KV_BSC    ||
                _ => {}                                                                                              // | || [B.1] KV_BD     ||
            }                                                                                                        // | || [B.1] KV_BNME   ||
        }                                                                                                            // | || [B.1] KV_BNE    ||
        TomlSection::Sentinels => {                                                                                  // | || [B.1] KV_SN     ||
            pend.1.origin.record_line(ln);                                                                           // | || [B.1] KV_SO     ||
            match k {                                                                                                // | || [B.1] KV_SNM    ||
                "byte_dec" => pend.1.byte_dec = Some(parse_u8_dec(v, ln)?),                                          // | || [B.1] KV_SDC    ||
                "byte_hex" => {                                                                                      // | || [B.1] KV_SHX    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidHex(ln))?;                                   // | || [B.1] KV_SHS    ||
                    pend.1.byte_hex = Some(parse_u8_hex(s, ln)?);                                                    // | || [B.1] KV_SHV    ||
                }                                                                                                    // | || [B.1] KV_SHXE   ||
                "band" => {                                                                                          // | || [B.1] KV_SBN    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                 // | || [B.1] KV_SBS    ||
                    pend.1.band = Some(                                                                              // | || [B.1] KV_SBB1   ||
                        SentinelBand::from_id(s).ok_or(ScanError::InvalidField(ln))?,                                // | || [B.1] KV_SBB2   ||
                    );                                                                                               // | || [B.1] KV_SBB3   ||
                }                                                                                                    // | || [B.1] KV_SBNE   ||
                "symbol" => {                                                                                        // | || [B.1] KV_SSY    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                 // | || [B.1] KV_SSS    ||
                    pend.1.symbol = Some(FixedStr::from_checked_str(s, ln)?);                                        // | || [B.1] KV_SSV    ||
                }                                                                                                    // | || [B.1] KV_SSYE   ||
                "c_macro" => {                                                                                       // | || [B.1] KV_SMC    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                 // | || [B.1] KV_SMS    ||
                    pend.1.c_macro = Some(FixedStr::from_checked_str(s, ln)?);                                       // | || [B.1] KV_SMV    ||
                }                                                                                                    // | || [B.1] KV_SMCE   ||
                "t4_state" => {                                                                                      // | || [B.1] KV_ST4    ||
                    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                 // | || [B.1] KV_ST4S   ||
                    pend.1.t4_state = Some(                                                                          // | || [B.1] KV_ST4V1  ||
                        T4State::from_token(s).ok_or(ScanError::InvalidField(ln))?,                                  // | || [B.1] KV_ST4V2  ||
                    );                                                                                               // | || [B.1] KV_ST4V3  ||
                }                                                                                                    // | || [B.1] KV_ST4E   ||
                "recoverable" => pend.1.recoverable = Some(parse_bool_ascii(v, ln)?),                                // | || [B.1] KV_SRC    ||
                _ => {}                                                                                              // | || [B.1] KV_SD     ||
            }                                                                                                        // | || [B.1] KV_SNME   ||
        }                                                                                                            // | || [B.1] KV_SNE    ||
        TomlSection::Other => {}                                                                                     // | || [B.1] KV_OTH    ||
    }                                                                                                                // | || [B.1] KV_MATE   ||
    Ok(())                                                                                                           // | || [B.1] KV_OK     ||
}                                                                                                                    // | || [B.1] FN_KVE    ||
/** Parses `data/abi/sentinels.toml` into `(SentinelTable, SentinelTrace)` with zero heap. */                        // | || [B.1] TM_DOC1   ||
/** */                                                                                                               // | || [B.1] TM_DOC2   ||
/** Preserves exact 1-based line spans per band and sentinel record. */                                              // | || [B.1] TM_DOC3   ||
/** */                                                                                                               // | || [B.1] TM_DOC4   ||
/** # Errors */                                                                                                      // | || [B.1] TM_DOC5   ||
/** Returns [`ScanError`] if ASCII, TOML values, counts (`4` / `13`), or invariants fail. */                         // | || [B.1] TM_DOC6   ||
pub fn parse_sentinels_toml_with_trace(                                                                              // | || [B.1] FN_TMA    ||
    raw: &[u8],                                                                                                      // | || [B.1] FN_TMB    ||
) -> Result<(SentinelTable, SentinelTrace), ScanError> {                                                             // | || [B.1] FN_TMC    ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.1] TM_TXT    ||
    let mut table = SentinelTable::empty_zeroed();                                                                   // | || [B.1] TM_INIT1  ||
    let mut trace = SentinelTrace::empty(SourceFormat::Toml);                                                        // | || [B.1] TM_INIT2  ||
    trace.header_origin.zone = SourceZone::TomlSection;                                                              // | || [B.1] TM_ZON    ||
    let mut section = TomlSection::Other;                                                                            // | || [B.1] TM_ST1    ||
    let mut pend = (PendingBand::empty(), PendingSentinel::empty());                                                 // | || [B.1] TM_ST2    ||
    let (mut band_open, mut sent_open) = (false, false);                                                             // | || [B.1] TM_ST3    ||
    let (mut bands_seen, mut sents_seen) = ([false; BAND_COUNT], [false; SENTINEL_COUNT]);                           // | || [B.1] TM_ST4    ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.1] TM_LP     ||
        let line_no = idx + 1;                                                                                       // | || [B.1] TM_LN     ||
        trace.lines_scanned = clamp_u16(line_no);                                                                    // | || [B.1] TM_SCAN   ||
        let line = trim_ascii(strip_toml_comment(strip_cr(raw_line)));                                               // | || [B.1] TM_CLN    ||
        if line.is_empty() { continue; }                                                                             // | || [B.1] TM_EMP    ||
        if line.starts_with('[') && line.ends_with(']') {                                                            // | || [B.1] TM_SEC    ||
            if band_open {                                                                                           // | || [B.1] TM_FLB1   ||
                pend.0.flush_into(&mut table, &mut trace, &mut bands_seen)?;                                         // | || [B.1] TM_FLB2   ||
                band_open = false;                                                                                   // | || [B.1] TM_FLB3   ||
            }                                                                                                        // | || [B.1] TM_FLB4   ||
            if sent_open {                                                                                           // | || [B.1] TM_FLS1   ||
                pend.1.flush_into(&mut table, &mut trace, &mut sents_seen)?;                                         // | || [B.1] TM_FLS2   ||
                sent_open = false;                                                                                   // | || [B.1] TM_FLS3   ||
            }                                                                                                        // | || [B.1] TM_FLS4   ||
            section = match line {                                                                                   // | || [B.1] TM_SMAT   ||
                "[tryte5]" => {                                                                                      // | || [B.1] TM_S1     ||
                    trace.header_origin = SourceOrigin::toml_span(line_no, line_no);                                 // | || [B.1] TM_S1B1   ||
                    TomlSection::Tryte5                                                                              // | || [B.1] TM_S1B2   ||
                }                                                                                                    // | || [B.1] TM_S1E    ||
                "[[bands]]" => {                                                                                     // | || [B.1] TM_S2     ||
                    band_open = true; pend.0.origin = SourceOrigin::toml_span(line_no, line_no);                     // | || [B.1] TM_S2B    ||
                    TomlSection::Bands                                                                               // | || [B.1] TM_S2C    ||
                }                                                                                                    // | || [B.1] TM_S2E    ||
                "[[sentinels]]" => {                                                                                 // | || [B.1] TM_S3     ||
                    sent_open = true; pend.1.origin = SourceOrigin::toml_span(line_no, line_no);                     // | || [B.1] TM_S3B    ||
                    TomlSection::Sentinels                                                                           // | || [B.1] TM_S3C    ||
                }                                                                                                    // | || [B.1] TM_S3E    ||
                _ => TomlSection::Other,                                                                             // | || [B.1] TM_SOTH   ||
            };                                                                                                       // | || [B.1] TM_SMATE  ||
            continue;                                                                                                // | || [B.1] TM_SCNT   ||
        }                                                                                                            // | || [B.1] TM_SECE   ||
        let Some(kv) = parse_toml_kv(line) else { continue; };                                                       // | || [B.1] TM_KV     ||
        apply_sentinels_toml_kv(section, kv, line_no, &mut table, &mut trace, &mut pend)?;                           // | || [B.1] TM_KVA    ||
    }                                                                                                                // | || [B.1] TM_LPE    ||
    if band_open { pend.0.flush_into(&mut table, &mut trace, &mut bands_seen)?; }                                    // | || [B.1] TM_EB     ||
    if sent_open { pend.1.flush_into(&mut table, &mut trace, &mut sents_seen)?; }                                    // | || [B.1] TM_ES     ||
    let found_bands = bands_seen.iter().filter(|&&b| b).count();                                                     // | || [B.1] TM_FBC    ||
    if found_bands != BAND_COUNT {                                                                                   // | || [B.1] TM_FBE1   ||
        return Err(ScanError::CountMismatch { expected: BAND_COUNT, found: found_bands });                           // | || [B.1] TM_FBE2   ||
    }                                                                                                                // | || [B.1] TM_FBE3   ||
    let found_sents = sents_seen.iter().filter(|&&s| s).count();                                                     // | || [B.1] TM_FSC    ||
    if found_sents != SENTINEL_COUNT {                                                                               // | || [B.1] TM_FSB    ||
        return Err(ScanError::CountMismatch { expected: SENTINEL_COUNT, found: found_sents });                       // | || [B.1] TM_FSE    ||
    }                                                                                                                // | || [B.1] TM_FSEND  ||
    table.validate_invariants()?;                                                                                    // | || [B.1] TM_VAL    ||
    Ok((table, trace))                                                                                               // | || [B.1] TM_OK     ||
}                                                                                                                    // | || [B.1] FN_TME    ||
/** Parses `data/abi/sentinels.toml` directly into [`SentinelTable`] without heap allocation. */                     // | || [B.1] TS_DOC1   ||
/** */                                                                                                               // | || [B.1] TS_DOC2   ||
/** # Errors */                                                                                                      // | || [B.1] TS_DOC3   ||
/** Returns [`ScanError`] if ASCII, TOML values, counts (`4` / `13`), or invariants fail. */                         // | || [B.1] TS_DOC4   ||
pub fn parse_sentinels_toml(raw: &[u8]) -> Result<SentinelTable, ScanError> {                                        // | || [B.1] FN_TS     ||
    parse_sentinels_toml_with_trace(raw).map(|(table, _)| table)                                                     // | || [B.1] TS_CALL   ||
}                                                                                                                    // | || [B.1] FN_TSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Geometric Option A 143-Col `.tablet` Sentinels Vault Reader | Z=0 COGS ]--------------------+ || [B.2] Z=0 BOX   ||
fn parse_room22_pair(                                                                                                // | || [B.2] FN_R22A   ||
    pair: &str, line_no: usize, table: &mut SentinelTable,                                                           // | || [B.2] FN_R22B   ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] FN_R22C   ||
    let Some((k, v)) = pair.split_once(':') else { return Ok(()); };                                                 // | || [B.2] R22_SP    ||
    let (key, val) = (trim_ascii(k), trim_ascii(v));                                                                 // | || [B.2] R22_KV    ||
    match key {                                                                                                      // | || [B.2] R22_MAT   ||
        "trits_per_tryte" => table.trits_per_tryte = parse_u8_dec(val, line_no)?,                                    // | || [B.2] R22_M1    ||
        "radix_states" => table.radix_states = parse_u16_dec(val, line_no)?,                                         // | || [B.2] R22_M2    ||
        "binary_bridge_trits" => table.binary_bridge_trits = parse_u8_dec(val, line_no)?,                            // | || [B.2] R22_M3    ||
        "binary_bridge_states" => table.binary_bridge_states = parse_u16_dec(val, line_no)?,                         // | || [B.2] R22_M4    ||
        "data_byte_range" => {                                                                                       // | || [B.2] R22_M5    ||
            let (lo, hi) = parse_u8_range(val, line_no)?;                                                            // | || [B.2] R22_M5A   ||
            table.data_byte_min = lo; table.data_byte_max = hi;                                                      // | || [B.2] R22_M5B   ||
        }                                                                                                            // | || [B.2] R22_M5E   ||
        "sentinel_byte_range" => {                                                                                   // | || [B.2] R22_M6    ||
            let (lo, hi) = parse_u8_range(val, line_no)?;                                                            // | || [B.2] R22_M6A   ||
            table.sentinel_byte_min = lo; table.sentinel_byte_max = hi;                                              // | || [B.2] R22_M6B   ||
        }                                                                                                            // | || [B.2] R22_M6E   ||
        _ => {}                                                                                                      // | || [B.2] R22_MD    ||
    }                                                                                                                // | || [B.2] R22_MATE  ||
    Ok(())                                                                                                           // | || [B.2] R22_OK    ||
}                                                                                                                    // | || [B.2] FN_R22E   ||
fn parse_tablet_band_row(                                                                                            // | || [B.2] FN_PBR    ||
    inner: &str, block: u8, room: (u8, u8), ln: usize,                                                               // | || [B.2] PBR_P1    ||
    table: &mut SentinelTable, trace: &mut SentinelTrace, seen: &mut [bool; BAND_COUNT],                             // | || [B.2] PBR_P2    ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] PBR_RET   ||
    let Some([band_str, bytes_str, slots_str, _]) = split_pipes::<4>(inner) else { return Ok(()); };                 // | || [B.2] PBR_SP    ||
    if band_str == "BAND" { return Ok(()); }                                                                         // | || [B.2] PBR_HDR   ||
    let band = SentinelBand::from_id(band_str).ok_or(ScanError::InvalidField(ln))?;                                  // | || [B.2] PBR_BND   ||
    let (byte_min, byte_max) = parse_u8_range(bytes_str, ln)?;                                                       // | || [B.2] PBR_RNG   ||
    let slot_count = parse_u8_dec(slots_str, ln)?;                                                                   // | || [B.2] PBR_CNT   ||
    let idx = band as usize;                                                                                         // | || [B.2] PBR_IDX   ||
    if seen[idx] { return Err(ScanError::ParityMismatch); }                                                          // | || [B.2] PBR_SN    ||
    seen[idx] = true;                                                                                                // | || [B.2] PBR_SN2   ||
    table.bands[idx] = BandSpec { band, byte_min, byte_max, slot_count };                                            // | || [B.2] PBR_ENT   ||
    let zone = SourceZone::TabletInner;                                                                              // | || [B.2] PBR_ZN    ||
    trace.band_origins[idx] = SourceOrigin::tablet_row(zone, block, room.0, room.1, ln);                             // | || [B.2] PBR_TR    ||
    Ok(())                                                                                                           // | || [B.2] PBR_OK    ||
}                                                                                                                    // | || [B.2] FN_PBRE   ||
fn parse_tablet_sentinel_row(                                                                                        // | || [B.2] FN_PSR    ||
    row: &TabletRow<'_>, block: u8, room: (u8, u8),                                                                  // | || [B.2] PSR_P1    ||
    table: &mut SentinelTable, trace: &mut SentinelTrace, seen: &mut [bool; SENTINEL_COUNT],                         // | || [B.2] PSR_P2    ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] PSR_RET   ||
    let ln = row.line_no;                                                                                            // | || [B.2] PSR_LN    ||
    let Some(band) = SentinelBand::from_body_room(room.1) else { return Ok(()); };                                   // | || [B.2] PSR_BND   ||
    let row5 = if let Some(c6) = split_pipes::<6>(row.inner) {                                                       // | || [B.2] PSR_C6A   ||
        Some([c6[0], c6[1], c6[2], c6[3], c6[4]])                                                                    // | || [B.2] PSR_C6B   ||
    } else { split_pipes::<5>(row.inner) };                                                                          // | || [B.2] PSR_C5    ||
    let Some([dec_str, hex_str, sym_str, mac_str, rec_str]) = row5 else { return Ok(()); };                          // | || [B.2] PSR_SP    ||
    if dec_str == "DEC" { return Ok(()); }                                                                           // | || [B.2] PSR_HDR   ||
    let (dec, hex) = (parse_u8_dec(dec_str, ln)?, parse_u8_hex(hex_str, ln)?);                                       // | || [B.2] PSR_DH    ||
    if dec != hex || dec < SENTINEL_BYTE_MIN { return Err(ScanError::ParityMismatch); }                              // | || [B.2] PSR_PAR   ||
    let t4_tok = extract_gutter_bracket(row.gutter).ok_or(ScanError::InvalidField(ln))?;                             // | || [B.2] PSR_GT    ||
    let t4_state = T4State::from_token(t4_tok).ok_or(ScanError::InvalidField(ln))?;                                  // | || [B.2] PSR_T4    ||
    let slot = usize::from(dec - SENTINEL_BYTE_MIN);                                                                 // | || [B.2] PSR_SLT   ||
    if seen[slot] { return Err(ScanError::ParityMismatch); }                                                         // | || [B.2] PSR_SN    ||
    seen[slot] = true;                                                                                               // | || [B.2] PSR_SN2   ||
    let recoverable = parse_bool_ascii(rec_str, ln)?;                                                                // | || [B.2] PSR_REC   ||
    table.entries[slot] = SentinelSpec {                                                                             // | || [B.2] PSR_ENT   ||
        byte_dec: dec, band, symbol: FixedStr::from_checked_str(sym_str, ln)?,                                       // | || [B.2] PSR_E1    ||
        c_macro: FixedStr::from_checked_str(mac_str, ln)?, t4_state, recoverable,                                    // | || [B.2] PSR_E2    ||
    };                                                                                                               // | || [B.2] PSR_EE    ||
    trace.entry_origins[slot] =                                                                                      // | || [B.2] PSR_TR1   ||
        SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, block, room.0, room.1, ln);                       // | || [B.2] PSR_TR2   ||
    Ok(())                                                                                                           // | || [B.2] PSR_OK    ||
}                                                                                                                    // | || [B.2] FN_PSRE   ||
/** Parses geometric `data/abi/sentinels.tablet` into `(SentinelTable, SentinelTrace)`. */                           // | || [B.2] TB_DOC1   ||
/** */                                                                                                               // | || [B.2] TB_DOC2   ||
/** Enforces Option A `143`-col (`123..124` pillar), `140` & `100` walls, W^X and 5-Block order. */                  // | || [B.2] TB_DOC3   ||
/** */                                                                                                               // | || [B.2] TB_DOC4   ||
/** # Errors */                                                                                                      // | || [B.2] TB_DOC5   ||
/** Returns [`ScanError`] on collider fracture, W^X fault, missing block, or ABI drift. */                           // | || [B.2] TB_DOC6   ||
pub fn parse_sentinels_tablet_with_trace(                                                                            // | || [B.2] FN_TBT1   ||
    raw: &[u8],                                                                                                      // | || [B.2] FN_TBT2   ||
) -> Result<(SentinelTable, SentinelTrace), ScanError> {                                                             // | || [B.2] FN_TBT3   ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.2] TBT_TXT   ||
    let mut table = SentinelTable::empty_zeroed();                                                                   // | || [B.2] TBT_INI1  ||
    let mut trace = SentinelTrace::empty(SourceFormat::Tablet);                                                      // | || [B.2] TBT_INI2  ||
    let (mut expected_block, mut active_block, mut active_room) = (1u8, 0u8, (0u8, 0u8));                            // | || [B.2] TBT_ST1   ||
    let (mut wx_safe, mut bands_seen, mut sents_seen) =                                                              // | || [B.2] TBT_ST2A  ||
        (false, [false; BAND_COUNT], [false; SENTINEL_COUNT]);                                                       // | || [B.2] TBT_ST2B  ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.2] TBT_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.2] TBT_LN    ||
        trace.lines_scanned = clamp_u16(ln);                                                                         // | || [B.2] TBT_SC    ||
        let Some(row) = validate_tablet_line(strip_cr(raw_line), ln)? else { continue; };                            // | || [B.2] TBT_VAL   ||
        if let Some(b) = parse_block_marker(row.inner) {                                                             // | || [B.2] TBT_BLK   ||
            if b != expected_block { return Err(ScanError::MissingBlock(expected_block)); }                          // | || [B.2] TBT_BCHK  ||
            active_block = b; expected_block += 1; active_room = (0, 0); continue;                                   // | || [B.2] TBT_BSET  ||
        }                                                                                                            // | || [B.2] TBT_BLKE  ||
        let has_wx = row.gutter.contains("wx_safe")                                                                  // | || [B.2] TBT_WX1   ||
            || row.gutter.contains("pure_data") || row.inner.contains("wx_safe");                                    // | || [B.2] TBT_WX2   ||
        if active_block == 1 && has_wx { wx_safe = true; }                                                           // | || [B.2] TBT_WX3   ||
        if let Some(room) = parse_room_marker(row.inner) { active_room = room; continue; }                           // | || [B.2] TBT_RM    ||
        if active_block == 2 && active_room == (2, 2) {                                                              // | || [B.2] TBT_R22   ||
            if let Some([left, right]) = split_pipes::<2>(row.inner) {                                               // | || [B.2] TBT_R22P  ||
                parse_room22_pair(left, ln, &mut table)?; parse_room22_pair(right, ln, &mut table)?;                 // | || [B.2] TBT_R22A  ||
                if trace.header_origin.line_start == 0 {                                                             // | || [B.2] TBT_HO0   ||
                    trace.header_origin =                                                                            // | || [B.2] TBT_HO1   ||
                        SourceOrigin::tablet_row(SourceZone::TabletInner, active_block, 2, 2, ln);                   // | || [B.2] TBT_HO2   ||
                } else { trace.header_origin.record_line(ln); }                                                      // | || [B.2] TBT_HOE   ||
            }                                                                                                        // | || [B.2] TBT_R22PE ||
        } else if active_block == 2 && active_room == (2, 3) {                                                       // | || [B.2] TBT_R23   ||
            parse_tablet_band_row(                                                                                   // | || [B.2] TBT_R23A  ||
                row.inner, active_block, active_room, ln, &mut table, &mut trace, &mut bands_seen,                   // | || [B.2] TBT_R23B  ||
            )?;                                                                                                      // | || [B.2] TBT_R23C  ||
        } else if active_block == 3 && active_room.0 == 3 {                                                          // | || [B.2] TBT_R3X   ||
            parse_tablet_sentinel_row(                                                                               // | || [B.2] TBT_R3A   ||
                &row, active_block, active_room, &mut table, &mut trace, &mut sents_seen,                            // | || [B.2] TBT_R3B   ||
            )?;                                                                                                      // | || [B.2] TBT_R3C   ||
        }                                                                                                            // | || [B.2] TBT_R3E   ||
    }                                                                                                                // | || [B.2] TBT_LPE   ||
    if expected_block <= 5 { return Err(ScanError::MissingBlock(expected_block)); }                                  // | || [B.2] TBT_MBLK  ||
    if !wx_safe { return Err(ScanError::ExecutableViolation(1)); }                                                   // | || [B.2] TBT_WXERR ||
    let found_bands = bands_seen.iter().filter(|&&b| b).count();                                                     // | || [B.2] TBT_FBC   ||
    if found_bands != BAND_COUNT {                                                                                   // | || [B.2] TBT_FBE1  ||
        return Err(ScanError::CountMismatch { expected: BAND_COUNT, found: found_bands });                           // | || [B.2] TBT_FBE2  ||
    }                                                                                                                // | || [B.2] TBT_FBE3  ||
    let found_sents = sents_seen.iter().filter(|&&s| s).count();                                                     // | || [B.2] TBT_FSC   ||
    if found_sents != SENTINEL_COUNT {                                                                               // | || [B.2] TBT_FSB   ||
        return Err(ScanError::CountMismatch { expected: SENTINEL_COUNT, found: found_sents });                       // | || [B.2] TBT_FSE   ||
    }                                                                                                                // | || [B.2] TBT_FSEND ||
    table.validate_invariants()?;                                                                                    // | || [B.2] TBT_VAL   ||
    Ok((table, trace))                                                                                               // | || [B.2] TBT_OK    ||
}                                                                                                                    // | || [B.2] FN_TBTE   ||
/** Parses geometric `data/abi/sentinels.tablet` directly into [`SentinelTable`]. */                                 // | || [B.2] TS_DOC1   ||
/** */                                                                                                               // | || [B.2] TS_DOC2   ||
/** Enforces Option A `143`-col / transitional `140` / legacy `100` walls, W^X & 5-Block order. */                   // | || [B.2] TS_DOC3   ||
/** */                                                                                                               // | || [B.2] TS_DOC4   ||
/** # Errors */                                                                                                      // | || [B.2] TS_DOC5   ||
/** Returns [`ScanError`] on collider fracture, W^X fault, missing block, or ABI drift. */                           // | || [B.2] TS_DOC6   ||
pub fn parse_sentinels_tablet(raw: &[u8]) -> Result<SentinelTable, ScanError> {                                      // | || [B.2] FN_TBS    ||
    parse_sentinels_tablet_with_trace(raw).map(|(table, _)| table)                                                   // | || [B.2] TBS_CALL  ||
}                                                                                                                    // | || [B.2] FN_TBSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Reads both sentinels.toml and 143-col sentinels.tablet cleanly with line citations.    : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap accumulators flush nonzero SourceOrigin line spans on exit.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Compile-Time Bounds Pins, Self-Audit & 4-Section Tests                            || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 3 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Proves empty files, broken borders, and sneaky #! scripts are caught before data loads.           | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks 3 const asserts; Validation runs sentinel_reader_self_audit() + 4 test sections.| || [A.0] ENGINE    ||
// || | Signal Triad: Catch=comment trim | Throw=ScanError | Tripwire=W^X/Wall/const pins (+1/0/-1/NULL T4)             | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=3|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Option A Width, Band & Slot Pins | Z=0 PINS ]---------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TABLET_VAULT_COLS == 143);                                                                     // | || [A.1] PIN_V143  ||
const _: () = assert!(SENTINEL_COUNT == 13);                                                                         // | || [A.1] PIN_SCNT  ||
const _: () = assert!(BAND_COUNT == 4);                                                                              // | || [A.1] PIN_BCNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory Sentinel Reader Self-Audit Probe | Z=0 AUDIT ]------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies empty, W^X shebang, wall fracture & incomplete TOML inputs fail cleanly. */                             // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns a static diagnostic if empty, `#!`, or short-wall inputs succeed unexpectedly. */                        // | || [A.2] DOC_SA4   ||
pub fn sentinel_reader_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] FN_SA     ||
    if parse_sentinels_toml(b"").is_ok() || parse_sentinels_tablet(b"").is_ok() {                                    // | || [A.2] SA_EMP    ||
        return Err("sentinel reader self-audit failed: empty input accepted");                                       // | || [A.2] SA_EE     ||
    }                                                                                                                // | || [A.2] SA_EEND   ||
    if parse_sentinels_tablet(b"#!/bin/sh\n") != Err(ScanError::ExecutableViolation(1)) {                            // | || [A.2] SA_WX     ||
        return Err("sentinel reader self-audit failed: W^X shebang bypassed");                                       // | || [A.2] SA_WXE    ||
    }                                                                                                                // | || [A.2] SA_WXEND  ||
    if parse_sentinels_tablet(b"| bad_width |\n") != Err(ScanError::WallFracture(1)) {                               // | || [A.2] SA_WF     ||
        return Err("sentinel reader self-audit failed: short-wall fracture bypassed");                               // | || [A.2] SA_WFE    ||
    }                                                                                                                // | || [A.2] SA_WFEND  ||
    let mut tbl = SentinelTable::empty_zeroed();                                                                     // | || [A.2] SA_TBL    ||
    let mut tr = SentinelTrace::empty(SourceFormat::Tablet);                                                         // | || [A.2] SA_TR     ||
    let mut seen = [false; BAND_COUNT];                                                                              // | || [A.2] SA_SN     ||
    let row = "| t4_verdicts | 243..246 | 4 | Quad verdicts |";                                                      // | || [A.2] SA_ROW    ||
    if parse_tablet_band_row(row, 2, (2, 3), 67, &mut tbl, &mut tr, &mut seen).is_err()                              // | || [A.2] SA_B1     ||
        || tbl.bands[0].slot_count != 4 || tr.band_origins[0].line_start != 67                                       // | || [A.2] SA_B2     ||
    { return Err("sentinel reader self-audit failed: band row parse drifted"); }                                     // | || [A.2] SA_BE     ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Nominal Room 2.2 Pair & Tablet Sentinel Row Extraction)                               // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_sentinel_reader_sec1_always_pass_room22_and_row() {                                                      // | || [A.3] T1_FN     ||
        let mut t = SentinelTable::empty_zeroed();                                                                   // | || [A.3] T1_TBL    ||
        assert!(parse_room22_pair("trits_per_tryte : 5", 1, &mut t).is_ok());                                        // | || [A.3] T1_A1     ||
        assert!(parse_room22_pair("data_byte_range : 0..242", 2, &mut t).is_ok());                                   // | || [A.3] T1_A2     ||
        assert_eq!((t.trits_per_tryte, t.data_byte_max), (5, 242));                                                  // | || [A.3] T1_A3     ||
        let mut tr = SentinelTrace::empty(SourceFormat::Tablet);                                                     // | || [A.3] T1_TR     ||
        let mut seen = [false; SENTINEL_COUNT];                                                                      // | || [A.3] T1_SN     ||
        let srow = "| 255 | 0xFF | TRIT_NULL_SENTINEL | OMNI_SENTINEL_NULL | false |";                               // | || [A.3] T1_SROW   ||
        let trow = TabletRow { line_no: 120, inner: srow, gutter: "[NULL:HALT]" };                                   // | || [A.3] T1_TROW   ||
        assert!(                                                                                                     // | || [A.3] T1_A4A    ||
            parse_tablet_sentinel_row(&trow, 3, (3, 4), &mut t, &mut tr, &mut seen).is_ok()                          // | || [A.3] T1_A4B    ||
        );                                                                                                           // | || [A.3] T1_A4D    ||
        assert_eq!(t.entries[12].c_macro.as_str(), "OMNI_SENTINEL_NULL");                                            // | || [A.3] T1_A5     ||
        assert_eq!(tr.entry_origins[12].line_start, 120);                                                            // | || [A.3] T1_A6     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Broken TOML Counts, Wall Fracture & Exact InvalidField Line Number)                    // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_sentinel_reader_sec2_never_fail_rejects_broken_toml_and_tablet() {                                       // | || [A.3] T2_FN     ||
        assert_eq!(                                                                                                  // | || [A.3] T2_A1A    ||
            parse_sentinels_toml(b"[tryte5]\ntrits_per_tryte = 5\n"),                                                // | || [A.3] T2_A1B    ||
            Err(ScanError::CountMismatch { expected: 4, found: 0 }),                                                 // | || [A.3] T2_A1C    ||
        );                                                                                                           // | || [A.3] T2_A1E    ||
        assert_eq!(parse_sentinels_tablet(b"+===short\n"), Err(ScanError::WallFracture(1)));                         // | || [A.3] T2_A2     ||
        assert_eq!(                                                                                                  // | || [A.3] T2_A3A    ||
            parse_sentinels_toml(b"[tryte5]\n[[bands]]\nid = \"t4_verdicts\"\n"),                                    // | || [A.3] T2_A3B    ||
            Err(ScanError::InvalidField(2)),                                                                         // | || [A.3] T2_A3C    ||
        );                                                                                                           // | || [A.3] T2_A3E    ||
        assert_eq!(                                                                                                  // | || [A.3] T2_A4A    ||
            parse_sentinels_toml(b"[tryte5]\n[[sentinels]]\nbyte_dec = 243\n"),                                      // | || [A.3] T2_A4B    ||
            Err(ScanError::InvalidField(2)),                                                                         // | || [A.3] T2_A4C    ||
        );                                                                                                           // | || [A.3] T2_A4E    ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Room-to-Band Taxonomy Mapping)                                                         // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_sentinel_reader_sec3_invariants_room_mapping() {                                                         // | || [A.3] T3_FN     ||
        assert_eq!(SentinelBand::from_body_room(1), Some(SentinelBand::T4Verdicts));                                 // | || [A.3] T3_A1     ||
        assert_eq!(SentinelBand::from_body_room(2), Some(SentinelBand::DomainEscape));                               // | || [A.3] T3_A2     ||
        assert_eq!(SentinelBand::from_body_room(3), Some(SentinelBand::HardwareTraps));                              // | || [A.3] T3_A3     ||
        assert_eq!(SentinelBand::from_body_room(4), Some(SentinelBand::NullAnchor));                                 // | || [A.3] T3_A4     ||
        assert_eq!(SentinelBand::from_body_room(5), None);                                                           // | || [A.3] T3_A5     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_sentinel_reader_sec4_emergence_self_audit_and_readiness() {                                              // | || [A.3] T4_FN     ||
        assert!(sentinel_reader_self_audit().is_ok());                                                               // | || [A.3] T4_A1     ||
        assert!(is_sentinel_reader_ready());                                                                         // | || [A.3] T4_A2     ||
        assert_eq!(sentinel_reader_status(), "READY");                                                               // | || [A.3] T4_A3     ||
        assert_eq!(SENTINEL_READER_MODULE_ID, "omnicode.track0.bedrock.sentinels.reader");                           // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Proverbs 16:20 Seal                              || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms both sentinels.toml and sentinels.tablet readers agree before boot decodes control bytes.| || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_sentinel_reader_ready(), sentinel_reader_status(), SENTINEL_READER_MODULE_ID & T4.      | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 3 static asserts, sentinel_reader_self_audit(), and 4 test sections.       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the dual sentinel reader passes [`sentinel_reader_self_audit`]. */                           // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sentinel_reader_ready() -> bool { sentinel_reader_self_audit().is_ok() }                                   // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 bedrock sentinel reader status queries. */                      // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sentinel_reader_status() -> &'static str {                                                                    // | || [C.1] FN_STS1   ||
    if is_sentinel_reader_ready() { "READY" } else { "UNAVAILABLE" }                                                 // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 3 static pins + sentinel_reader_self_audit + 4 test sections green; dual readers verified.       | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Reader idle at t=0 waiting on caller byte slices from disk or embedded ROM.                      | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Wall/pillar fracture, InvalidField(ln), or dec/hex mismatch snaps back via ScanError.            | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> W^X shebang injection (#!) or MissingBlock halts tablet intake immediately at 0xF3.              | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Sentinel Reader Module Identity Seal | Z=0 SEAL ]------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 dual `.toml`/`.tablet` sentinel reader. */                                  // | || [C.3] DOC_ID    ||
pub const SENTINEL_READER_MODULE_ID: &str = "omnicode.track0.bedrock.sentinels.reader";                              // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Proverbs 16:20) | Z=-1 SANCTUARY ]------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | HE WHO HEEDS THE WORD FINDS PROSPERITY ] -------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Psalms 68:2 (open:WEB) [C61.83[0---+]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "As smoke is driven away, so drive them away. As wax melts before the fire, so let the wicked perish at the : || [Z:-1] VERSE    ||
// ||   :    presence of God."                                                                                          : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
