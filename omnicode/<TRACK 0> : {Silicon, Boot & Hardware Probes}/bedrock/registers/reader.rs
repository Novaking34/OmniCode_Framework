// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Dual-Format Zero-Heap Registers Reader (.toml/.tablet)        | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/registers/reader.rs                        | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers.reader                                                         | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Dual Registers Reader)                                    | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 0 Silicon ABI (`RegBank` / `RegisterTable`)                                       | || [M.4] SYSTEM    ||
// || | @role          Parse Both registers.toml & registers.tablet Into Verified RegisterTable                         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Dual Registers Reader)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std pure core | C include/bedrock/registers/reader.h parity             | || [M.5] CHASSIS   ||
// || | @scale         O(N) single-pass byte scan with zero heap allocations; O(1) RegisterTrace spans                  | || [M.5] SCALE     ||
// || | @seams         in: data/abi/registers.{toml,tablet} | peers: registers/reader.h | out: RegisterTable            | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Enforces 143@123 Option A, 140@120 transitional & 100@77 legacy walls + W^X passivity.        | || [M.6] INVAR 2   ||
// || |                3. Verifies all 4 polarity planes, 27 tribble slots, and 1:1 RegisterTable symmetry.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Exodus 34:27                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD said unto Moses, Write thou these words: for after the tenor of these                         : || [Z:-1] ANCHOR   ||
// ||   :    words I have made a covenant with thee and with Israel."                                                   : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Deuteronomy 10:2                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "I will write on the tables the words that were on the first tables which you broke,                        : || [Z:-1] LIGHT    ||
// ||   :    and you shall put them in the ark."                                                                        : || [Z:-1] LIGHT2   ||
// ||   : @principle     Dual zero-heap TOML and tablet parsers decode 27 registers with exact source provenance        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e46392dec79ab5df9a570b11:129727d810aead19521d2a317231c801aea0e1c601b09d87      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Reads both the key-value register list (.toml) and the Option A 143-col geometric    : || [Z:-1] HUMAN    ||
// ||   :     vault (.tablet) into one checked 208B contract so neither side can ever drift silently.                   : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pure core finite-state parsers reporting exact 1-based line spans     : || [M.8] ENGINE    ||
// ||   :     and routing every wall, pillar, W^X, or parity breach via ScanError (0xF3 / 0xF9 / 0xFB).                 : || [M.8] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual Reader Docs, Imports & Accumulators           || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 TomlSection | O.3 PendingPlane | O.4 PendingRegister | O.5 Model | O.6 Posture     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Imports | Z=0 MACHINE SURFACE ]---------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Dual-format `.toml` and `.tablet` zero-heap parsers for [`RegisterTable`]. */                                    // | || [O.1] DOC_M1    ||
/*! */                                                                                                               // | || [O.1] DOC_M2    ||
/*! # Examples */                                                                                                    // | || [O.1] DOC_M3    ||
/*! */                                                                                                               // | || [O.1] DOC_M4    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M5    ||
/*! use omnicode_track0::registers::reader::register_reader_self_audit; */                                           // | || [O.1] DOC_M6    ||
/*! assert!(register_reader_self_audit().is_ok()); */                                                                // | || [O.1] DOC_M7    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M8    ||
use crate::registers::{                                                                                              // | || [O.1] USE_REG1  ||
    PLANE_COUNT, PlaneSpec, REGISTER_SLOTS_TOTAL, RegisterPlane, RegisterSpec, RegisterTable,                        // | || [O.1] USE_REG2  ||
    RegisterTrace, canonical_slot, parse_tribble,                                                                    // | || [O.1] USE_REG3  ||
};                                                                                                                   // | || [O.1] USE_REG4  ||
use crate::scan::{                                                                                                   // | || [O.1] USE_SCN1  ||
    FixedStr, ScanError, SourceFormat, SourceOrigin, SourceZone, clamp_u16, extract_gutter_bracket,                  // | || [O.1] USE_SCN2  ||
    parse_block_marker, parse_i16_dec, parse_i8_dec, parse_room_marker, parse_toml_kv,                               // | || [O.1] USE_SCN3  ||
    parse_u16_dec, parse_u8_dec, split_pipes, strip_cr, strip_toml_comment, trim_ascii,                              // | || [O.1] USE_SCN4  ||
    unquote_toml_str, validate_ascii, validate_tablet_line,                                                          // | || [O.1] USE_SCN5  ||
};                                                                                                                   // | || [O.1] USE_SCN6  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Incremental TOML Section State Machine | Z=0 FIREWALL ]------------------------------------------------+ || [O.2] Z=0 BOX   ||
#[derive(Clone, Copy, PartialEq, Eq)]                                                                                // | || [O.2] TS_DRV    ||
enum TomlSection { Other, Layout, Planes, Registers }                                                                // | || [O.2] EN_TS     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Zero-Heap Pending Plane Accumulator & Flush | Z=0 BOUNDS ]---------------------------------------------+ || [O.3] Z=0 BOX   ||
#[derive(Clone, Copy)]                                                                                               // | || [O.3] PP_DRV    ||
struct PendingPlane {                                                                                                // | || [O.3] ST_PP     ||
    plane: Option<RegisterPlane>,                                                                                    // | || [O.3] PP_PL     ||
    polarity: Option<i8>,                                                                                            // | || [O.3] PP_PO     ||
    index_min: Option<i8>,                                                                                           // | || [O.3] PP_MN     ||
    index_max: Option<i8>,                                                                                           // | || [O.3] PP_MX     ||
    origin: SourceOrigin,                                                                                            // | || [O.3] PP_OR     ||
}                                                                                                                    // | || [O.3] PP_END    ||
impl PendingPlane {                                                                                                  // | || [O.3] IMPL_PP   ||
    const fn empty() -> Self {                                                                                       // | || [O.3] PP_EM     ||
        Self {                                                                                                       // | || [O.3] PP_EM1    ||
            plane: None, polarity: None, index_min: None, index_max: None,                                           // | || [O.3] PP_EM2    ||
            origin: SourceOrigin::empty(SourceFormat::Toml),                                                         // | || [O.3] PP_EM3    ||
        }                                                                                                            // | || [O.3] PP_EM4    ||
    }                                                                                                                // | || [O.3] PP_EME    ||
    fn flush_into(                                                                                                   // | || [O.3] PP_FL     ||
        &mut self, table: &mut RegisterTable, trace: &mut RegisterTrace,                                             // | || [O.3] PP_FL_P1  ||
        seen: &mut [bool; PLANE_COUNT],                                                                              // | || [O.3] PP_FL_P2  ||
    ) -> Result<(), ScanError> {                                                                                     // | || [O.3] PP_FL_R   ||
        let ln = self.origin.line_start as usize;                                                                    // | || [O.3] PP_FLLN   ||
        let plane = self.plane.ok_or(ScanError::InvalidField(ln))?;                                                  // | || [O.3] PP_FL1    ||
        let polarity = self.polarity.ok_or(ScanError::InvalidField(ln))?;                                            // | || [O.3] PP_FL2    ||
        let index_min = self.index_min.ok_or(ScanError::InvalidField(ln))?;                                          // | || [O.3] PP_FL3    ||
        let index_max = self.index_max.ok_or(ScanError::InvalidField(ln))?;                                          // | || [O.3] PP_FL4    ||
        let idx = plane as usize;                                                                                    // | || [O.3] PP_FLI    ||
        if seen[idx] { return Err(ScanError::ParityMismatch); }                                                      // | || [O.3] PP_FLS    ||
        seen[idx] = true;                                                                                            // | || [O.3] PP_FLS2   ||
        table.planes[idx] = PlaneSpec { plane, polarity, index_min, index_max };                                     // | || [O.3] PP_FLT    ||
        trace.plane_origins[idx] = self.origin;                                                                      // | || [O.3] PP_FLO    ||
        *self = Self::empty();                                                                                       // | || [O.3] PP_FLR    ||
        Ok(())                                                                                                       // | || [O.3] PP_FLOK   ||
    }                                                                                                                // | || [O.3] PP_FLE    ||
}                                                                                                                    // | || [O.3] END_PP    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Zero-Heap Pending Register Accumulator & Flush | Z=0 SURFACE ]-----------------------------------------+ || [O.4] Z=0 BOX   ||
#[derive(Clone, Copy)]                                                                                               // | || [O.4] PR_DRV    ||
struct PendingRegister {                                                                                             // | || [O.4] ST_PR     ||
    index: Option<i8>,                                                                                               // | || [O.4] PR_IX     ||
    tribble: Option<[u8; 3]>,                                                                                        // | || [O.4] PR_TR     ||
    code: Option<FixedStr<8>>,                                                                                       // | || [O.4] PR_CD     ||
    name: Option<FixedStr<16>>,                                                                                      // | || [O.4] PR_NM     ||
    plane: Option<RegisterPlane>,                                                                                    // | || [O.4] PR_PL     ||
    group: Option<FixedStr<16>>,                                                                                     // | || [O.4] PR_GR     ||
    storage_offset_bytes: Option<i16>,                                                                               // | || [O.4] PR_OF     ||
    x86_64: Option<FixedStr<16>>,                                                                                    // | || [O.4] PR_X8     ||
    arm64: Option<FixedStr<16>>,                                                                                     // | || [O.4] PR_AR     ||
    riscv64: Option<FixedStr<16>>,                                                                                   // | || [O.4] PR_RV     ||
    origin: SourceOrigin,                                                                                            // | || [O.4] PR_OR     ||
}                                                                                                                    // | || [O.4] PR_END    ||
impl PendingRegister {                                                                                               // | || [O.4] IMPL_PR   ||
    const fn empty() -> Self {                                                                                       // | || [O.4] PR_EM     ||
        Self {                                                                                                       // | || [O.4] PR_EM1    ||
            index: None, tribble: None, code: None, name: None, plane: None, group: None,                            // | || [O.4] PR_EM2    ||
            storage_offset_bytes: None, x86_64: None, arm64: None, riscv64: None,                                    // | || [O.4] PR_EM3    ||
            origin: SourceOrigin::empty(SourceFormat::Toml),                                                         // | || [O.4] PR_EM4    ||
        }                                                                                                            // | || [O.4] PR_EM5    ||
    }                                                                                                                // | || [O.4] PR_EME    ||
    fn flush_into(                                                                                                   // | || [O.4] PR_FL     ||
        &mut self, table: &mut RegisterTable, trace: &mut RegisterTrace,                                             // | || [O.4] PR_FL_P1  ||
        seen: &mut [bool; REGISTER_SLOTS_TOTAL],                                                                     // | || [O.4] PR_FL_P2  ||
    ) -> Result<(), ScanError> {                                                                                     // | || [O.4] PR_FL_R   ||
        let ln = self.origin.line_start as usize;                                                                    // | || [O.4] PR_FLLN   ||
        let index = self.index.ok_or(ScanError::InvalidField(ln))?;                                                  // | || [O.4] PR_FL1    ||
        let slot = canonical_slot(index).ok_or(ScanError::InvalidNumber(ln))?;                                       // | || [O.4] PR_FLS    ||
        if seen[slot] { return Err(ScanError::ParityMismatch); }                                                     // | || [O.4] PR_FLS2   ||
        seen[slot] = true;                                                                                           // | || [O.4] PR_FLS3   ||
        table.entries[slot] = RegisterSpec {                                                                         // | || [O.4] PR_FLT    ||
            index, tribble: self.tribble.ok_or(ScanError::InvalidField(ln))?,                                        // | || [O.4] PR_FLT1   ||
            code: self.code.ok_or(ScanError::InvalidField(ln))?,                                                     // | || [O.4] PR_FLT2   ||
            name: self.name.ok_or(ScanError::InvalidField(ln))?,                                                     // | || [O.4] PR_FLT3   ||
            plane: self.plane.ok_or(ScanError::InvalidField(ln))?,                                                   // | || [O.4] PR_FLT4   ||
            group: self.group.ok_or(ScanError::InvalidField(ln))?,                                                   // | || [O.4] PR_FLT5   ||
            storage_offset_bytes: self.storage_offset_bytes.ok_or(ScanError::InvalidField(ln))?,                     // | || [O.4] PR_FLT6   ||
            x86_64: self.x86_64.ok_or(ScanError::InvalidField(ln))?,                                                 // | || [O.4] PR_FLT7   ||
            arm64: self.arm64.ok_or(ScanError::InvalidField(ln))?,                                                   // | || [O.4] PR_FLT8   ||
            riscv64: self.riscv64.ok_or(ScanError::InvalidField(ln))?,                                               // | || [O.4] PR_FLT9   ||
        };                                                                                                           // | || [O.4] PR_FLTE   ||
        trace.entry_origins[slot] = self.origin;                                                                     // | || [O.4] PR_FLO    ||
        *self = Self::empty();                                                                                       // | || [O.4] PR_FLR    ||
        Ok(())                                                                                                       // | || [O.4] PR_FLOK   ||
    }                                                                                                                // | || [O.4] PR_FLE    ||
}                                                                                                                    // | || [O.4] END_PR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Reads registers.toml and 143-col registers.tablet side by side into one verified map.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap no_std parsers keep 1-based SourceOrigin line spans on stack. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Incremental TOML plane/register accumulators primed; yielding to Block 3 dual readers.                        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Dual .toml and .tablet Register Parsers                     || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] TOML Registers Reader | [B.2] Geometric .tablet Registers Vault Reader                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Dual Reader Cogs | Z=0 NAVIGATION MAP ]-------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Traditional `.toml` Registers Parser (`parse_registers_toml{,_with_trace}`)                  | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Option A `143`-Col `.tablet` Vault Parser (`parse_registers_tablet{,_with_trace}`)           | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Traditional `.toml` Registers Reader | Z=0 COGS ]---------------------------------------------+ || [B.1] Z=0 BOX   ||
/** Parses `data/abi/registers.toml` into `(RegisterTable, RegisterTrace)` cleanly without heap. */                  // | || [B.1] TM_DOC1   ||
/** */                                                                                                               // | || [B.1] TM_DOC2   ||
/** # Errors */                                                                                                      // | || [B.1] TM_DOC3   ||
/** Returns [`ScanError`] if ASCII, counts (`4`/`27`), offsets, or tribble symmetry fail. */                         // | || [B.1] TM_DOC4   ||
pub fn parse_registers_toml_with_trace(                                                                              // | || [B.1] FN_TMT    ||
    raw: &[u8],                                                                                                      // | || [B.1] TMT_P     ||
) -> Result<(RegisterTable, RegisterTrace), ScanError> {                                                             // | || [B.1] TMT_R     ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.1] TMT_ASC   ||
    let mut table = RegisterTable::empty_zeroed();                                                                   // | || [B.1] TMT_TB    ||
    let mut trace = RegisterTrace::empty(SourceFormat::Toml);                                                        // | || [B.1] TMT_TR    ||
    trace.header_origin.zone = SourceZone::TomlSection;                                                              // | || [B.1] TMT_HZ    ||
    let mut section = TomlSection::Other;                                                                            // | || [B.1] TMT_SEC   ||
    let mut cur_plane = PendingPlane::empty();                                                                       // | || [B.1] TMT_CP    ||
    let mut cur_reg = PendingRegister::empty();                                                                      // | || [B.1] TMT_CR    ||
    let mut plane_open = false;                                                                                      // | || [B.1] TMT_PO    ||
    let mut reg_open = false;                                                                                        // | || [B.1] TMT_RO    ||
    let mut planes_seen = [false; PLANE_COUNT];                                                                      // | || [B.1] TMT_PS    ||
    let mut regs_seen = [false; REGISTER_SLOTS_TOTAL];                                                               // | || [B.1] TMT_RS    ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.1] TMT_LP    ||
        let line_no = idx + 1;                                                                                       // | || [B.1] TMT_LN    ||
        trace.lines_scanned = clamp_u16(line_no);                                                                    // | || [B.1] TMT_LS    ||
        let line = trim_ascii(strip_toml_comment(strip_cr(raw_line)));                                               // | || [B.1] TMT_CL    ||
        if line.is_empty() { continue; }                                                                             // | || [B.1] TMT_EMP   ||
        if line.starts_with('[') && line.ends_with(']') {                                                            // | || [B.1] TMT_HDR   ||
            if plane_open {                                                                                          // | || [B.1] TMT_FL1A  ||
                cur_plane.flush_into(&mut table, &mut trace, &mut planes_seen)?;                                     // | || [B.1] TMT_FL1B  ||
                plane_open = false;                                                                                  // | || [B.1] TMT_FL1C  ||
            }                                                                                                        // | || [B.1] TMT_FL1D  ||
            if reg_open {                                                                                            // | || [B.1] TMT_FL2A  ||
                cur_reg.flush_into(&mut table, &mut trace, &mut regs_seen)?;                                         // | || [B.1] TMT_FL2B  ||
                reg_open = false;                                                                                    // | || [B.1] TMT_FL2C  ||
            }                                                                                                        // | || [B.1] TMT_FL2D  ||
            section = match line {                                                                                   // | || [B.1] TMT_SM    ||
                "[layout]" => {                                                                                      // | || [B.1] TMT_S1    ||
                    trace.header_origin = SourceOrigin::toml_span(line_no, line_no);                                 // | || [B.1] TMT_S1B   ||
                    TomlSection::Layout                                                                              // | || [B.1] TMT_S1R   ||
                }                                                                                                    // | || [B.1] TMT_S1E   ||
                "[[planes]]" => {                                                                                    // | || [B.1] TMT_S2    ||
                    plane_open = true;                                                                               // | || [B.1] TMT_S2A   ||
                    cur_plane.origin = SourceOrigin::toml_span(line_no, line_no);                                    // | || [B.1] TMT_S2B   ||
                    TomlSection::Planes                                                                              // | || [B.1] TMT_S2R   ||
                }                                                                                                    // | || [B.1] TMT_S2E   ||
                "[[registers]]" => {                                                                                 // | || [B.1] TMT_S3    ||
                    reg_open = true;                                                                                 // | || [B.1] TMT_S3A   ||
                    cur_reg.origin = SourceOrigin::toml_span(line_no, line_no);                                      // | || [B.1] TMT_S3B   ||
                    TomlSection::Registers                                                                           // | || [B.1] TMT_S3R   ||
                }                                                                                                    // | || [B.1] TMT_S3E   ||
                _ => TomlSection::Other,                                                                             // | || [B.1] TMT_SO    ||
            };                                                                                                       // | || [B.1] TMT_SE    ||
            continue;                                                                                                // | || [B.1] TMT_CNT   ||
        }                                                                                                            // | || [B.1] TMT_HDRE  ||
        let Some((k, v)) = parse_toml_kv(line) else { continue; };                                                   // | || [B.1] TMT_KV    ||
        match section {                                                                                              // | || [B.1] TMT_SBM   ||
            TomlSection::Layout => apply_toml_layout(k, v, line_no, &mut table, &mut trace)?,                        // | || [B.1] TMT_SL    ||
            TomlSection::Planes => apply_toml_plane(k, v, line_no, &mut cur_plane)?,                                 // | || [B.1] TMT_SP    ||
            TomlSection::Registers => apply_toml_reg(k, v, line_no, &mut cur_reg)?,                                  // | || [B.1] TMT_SR    ||
            TomlSection::Other => {}                                                                                 // | || [B.1] TMT_SX    ||
        }                                                                                                            // | || [B.1] TMT_SBE   ||
    }                                                                                                                // | || [B.1] TMT_LPE   ||
    if plane_open { cur_plane.flush_into(&mut table, &mut trace, &mut planes_seen)?; }                               // | || [B.1] TMT_EP    ||
    if reg_open { cur_reg.flush_into(&mut table, &mut trace, &mut regs_seen)?; }                                     // | || [B.1] TMT_ER    ||
    verify_counts(&planes_seen, &regs_seen)?;                                                                        // | || [B.1] TMT_VC    ||
    table.validate_invariants()?;                                                                                    // | || [B.1] TMT_VI    ||
    Ok((table, trace))                                                                                               // | || [B.1] TMT_OK    ||
}                                                                                                                    // | || [B.1] FN_TMTE   ||
fn apply_toml_layout(                                                                                                // | || [B.1] FN_ALL    ||
    k: &str, v: &str, ln: usize, table: &mut RegisterTable, trace: &mut RegisterTrace,                               // | || [B.1] ALL_P     ||
) -> Result<(), ScanError> {                                                                                         // | || [B.1] ALL_R     ||
    trace.header_origin.record_line(ln);                                                                             // | || [B.1] ALL_RC    ||
    match k {                                                                                                        // | || [B.1] ALL_MT    ||
        "register_address_min" => table.address_min = parse_i8_dec(v, ln)?,                                          // | || [B.1] ALL_1     ||
        "register_address_max" => table.address_max = parse_i8_dec(v, ln)?,                                          // | || [B.1] ALL_2     ||
        "register_slots_total" => table.slots_total = parse_u8_dec(v, ln)?,                                          // | || [B.1] ALL_3     ||
        "stored_slots" => table.stored_slots = parse_u8_dec(v, ln)?,                                                 // | || [B.1] ALL_4     ||
        "word_bytes" => table.word_bytes = parse_u8_dec(v, ln)?,                                                     // | || [B.1] ALL_5     ||
        "regbank_size_bytes" => table.regbank_size_bytes = parse_u16_dec(v, ln)?,                                    // | || [B.1] ALL_6     ||
        _ => {}                                                                                                      // | || [B.1] ALL_O     ||
    }                                                                                                                // | || [B.1] ALL_ME    ||
    Ok(())                                                                                                           // | || [B.1] ALL_OK    ||
}                                                                                                                    // | || [B.1] FN_ALLE   ||
fn apply_toml_plane(k: &str, v: &str, ln: usize, cur: &mut PendingPlane) -> Result<(), ScanError> {                  // | || [B.1] FN_APL    ||
    cur.origin.record_line(ln);                                                                                      // | || [B.1] APL_RC    ||
    match k {                                                                                                        // | || [B.1] APL_MT    ||
        "id" => {                                                                                                    // | || [B.1] APL_ID    ||
            let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                         // | || [B.1] APL_S     ||
            cur.plane = Some(RegisterPlane::from_id(s).ok_or(ScanError::InvalidField(ln))?);                         // | || [B.1] APL_P     ||
        }                                                                                                            // | || [B.1] APL_IDE   ||
        "polarity" => cur.polarity = Some(parse_i8_dec(v, ln)?),                                                     // | || [B.1] APL_PO    ||
        "index_min" => cur.index_min = Some(parse_i8_dec(v, ln)?),                                                   // | || [B.1] APL_MN    ||
        "index_max" => cur.index_max = Some(parse_i8_dec(v, ln)?),                                                   // | || [B.1] APL_MX    ||
        _ => {}                                                                                                      // | || [B.1] APL_O     ||
    }                                                                                                                // | || [B.1] APL_ME    ||
    Ok(())                                                                                                           // | || [B.1] APL_OK    ||
}                                                                                                                    // | || [B.1] FN_APLE   ||
fn apply_toml_reg(k: &str, v: &str, ln: usize, cur: &mut PendingRegister) -> Result<(), ScanError> {                 // | || [B.1] FN_ARG    ||
    cur.origin.record_line(ln);                                                                                      // | || [B.1] ARG_RC    ||
    match k {                                                                                                        // | || [B.1] ARG_MT    ||
        "index" => cur.index = Some(parse_i8_dec(v, ln)?),                                                           // | || [B.1] ARG_IX    ||
        "tribble" => {                                                                                               // | || [B.1] ARG_TR    ||
            let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                         // | || [B.1] ARG_TRS   ||
            cur.tribble = Some(parse_tribble(s).ok_or(ScanError::InvalidField(ln))?);                                // | || [B.1] ARG_TRP   ||
        }                                                                                                            // | || [B.1] ARG_TRE   ||
        "code" => cur.code = Some(toml_fixed(v, ln)?),                                                               // | || [B.1] ARG_CD    ||
        "name" => cur.name = Some(toml_fixed(v, ln)?),                                                               // | || [B.1] ARG_NM    ||
        "plane" => {                                                                                                 // | || [B.1] ARG_PL    ||
            let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                         // | || [B.1] ARG_PLS   ||
            cur.plane = Some(RegisterPlane::from_id(s).ok_or(ScanError::InvalidField(ln))?);                         // | || [B.1] ARG_PLP   ||
        }                                                                                                            // | || [B.1] ARG_PLE   ||
        "group" => cur.group = Some(toml_fixed(v, ln)?),                                                             // | || [B.1] ARG_GR    ||
        "storage_offset_bytes" => cur.storage_offset_bytes = Some(parse_i16_dec(v, ln)?),                            // | || [B.1] ARG_OF    ||
        "x86_64" => cur.x86_64 = Some(toml_fixed(v, ln)?),                                                           // | || [B.1] ARG_X8    ||
        "arm64" => cur.arm64 = Some(toml_fixed(v, ln)?),                                                             // | || [B.1] ARG_AR    ||
        "riscv64" => cur.riscv64 = Some(toml_fixed(v, ln)?),                                                         // | || [B.1] ARG_RV    ||
        _ => {}                                                                                                      // | || [B.1] ARG_O     ||
    }                                                                                                                // | || [B.1] ARG_ME    ||
    Ok(())                                                                                                           // | || [B.1] ARG_OK    ||
}                                                                                                                    // | || [B.1] FN_ARGE   ||
fn toml_fixed<const N: usize>(v: &str, ln: usize) -> Result<FixedStr<N>, ScanError> {                                // | || [B.1] FN_TF     ||
    let s = unquote_toml_str(v).ok_or(ScanError::InvalidField(ln))?;                                                 // | || [B.1] TF_S      ||
    FixedStr::from_checked_str(s, ln)                                                                                // | || [B.1] TF_F      ||
}                                                                                                                    // | || [B.1] FN_TFE    ||
fn verify_counts(                                                                                                    // | || [B.1] FN_VCA    ||
    planes_seen: &[bool; PLANE_COUNT], regs_seen: &[bool; REGISTER_SLOTS_TOTAL],                                     // | || [B.1] FN_VCB    ||
) -> Result<(), ScanError> {                                                                                         // | || [B.1] FN_VCC    ||
    let found_planes = planes_seen.iter().filter(|&&b| b).count();                                                   // | || [B.1] VC_PL     ||
    if found_planes != PLANE_COUNT {                                                                                 // | || [B.1] VC_PLCHK  ||
        return Err(ScanError::CountMismatch { expected: PLANE_COUNT, found: found_planes });                         // | || [B.1] VC_PLERR  ||
    }                                                                                                                // | || [B.1] VC_PLE    ||
    let found_regs = regs_seen.iter().filter(|&&b| b).count();                                                       // | || [B.1] VC_RG     ||
    if found_regs != REGISTER_SLOTS_TOTAL {                                                                          // | || [B.1] VC_RGCHK  ||
        return Err(ScanError::CountMismatch { expected: REGISTER_SLOTS_TOTAL, found: found_regs });                  // | || [B.1] VC_RGERR  ||
    }                                                                                                                // | || [B.1] VC_RGE    ||
    Ok(())                                                                                                           // | || [B.1] VC_OK     ||
}                                                                                                                    // | || [B.1] FN_VCE    ||
/** Parses `data/abi/registers.toml` into [`RegisterTable`] without allocating. */                                   // | || [B.1] TM_SDOC1  ||
/** */                                                                                                               // | || [B.1] TM_SDOC2  ||
/** # Errors */                                                                                                      // | || [B.1] TM_SDOC3  ||
/** Returns [`ScanError`] if ASCII, TOML counts (`4`/`27`), offsets, or symmetry fail. */                            // | || [B.1] TM_SDOC4  ||
pub fn parse_registers_toml(raw: &[u8]) -> Result<RegisterTable, ScanError> {                                        // | || [B.1] FN_TM     ||
    parse_registers_toml_with_trace(raw).map(|(table, _)| table)                                                     // | || [B.1] TM_CALL   ||
}                                                                                                                    // | || [B.1] FN_TME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Geometric Option A `.tablet` Registers Vault Reader | Z=0 COGS ]----------------------------+ || [B.2] Z=0 BOX   ||
fn leading_ascii_token(s: &str) -> &str {                                                                            // | || [B.2] FN_LAT    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] LAT_T     ||
    match t.find([' ', '(']) { Some(idx) => trim_ascii(&t[..idx]), None => t }                                       // | || [B.2] LAT_MT    ||
}                                                                                                                    // | || [B.2] FN_LATE   ||
fn parse_i8_range(s: &str, line_no: usize) -> Result<(i8, i8), ScanError> {                                          // | || [B.2] FN_P8R    ||
    let t = trim_ascii(s);                                                                                           // | || [B.2] P8R_T     ||
    let (left, right) = t.split_once("..").ok_or(ScanError::InvalidField(line_no))?;                                 // | || [B.2] P8R_SP    ||
    Ok((parse_i8_dec(left, line_no)?, parse_i8_dec(right, line_no)?))                                                // | || [B.2] P8R_OK    ||
}                                                                                                                    // | || [B.2] FN_P8RE   ||
fn parse_reg_room22_pair(                                                                                            // | || [B.2] FN_R22    ||
    pair: &str, gutter: &str, line_no: usize, table: &mut RegisterTable,                                             // | || [B.2] R22_P     ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] R22_R     ||
    if let Some((_, gval)) = gutter.split_once("size:") {                                                            // | || [B.2] R22_GUT   ||
        table.regbank_size_bytes = parse_u16_dec(leading_ascii_token(gval), line_no)?;                               // | || [B.2] R22_GSZ   ||
    }                                                                                                                // | || [B.2] R22_GE    ||
    let Some((k, v)) = pair.split_once(':') else { return Ok(()); };                                                 // | || [B.2] R22_KV    ||
    let (key, val) = (trim_ascii(k), trim_ascii(v));                                                                 // | || [B.2] R22_KVT   ||
    match key {                                                                                                      // | || [B.2] R22_MT    ||
        "register_address" => {                                                                                      // | || [B.2] R22_RA    ||
            let (lo, hi) = parse_i8_range(val, line_no)?;                                                            // | || [B.2] R22_RA1   ||
            table.address_min = lo;                                                                                  // | || [B.2] R22_RA2   ||
            table.address_max = hi;                                                                                  // | || [B.2] R22_RA3   ||
        }                                                                                                            // | || [B.2] R22_RAE   ||
        "total_slots" => table.slots_total = parse_u8_dec(leading_ascii_token(val), line_no)?,                       // | || [B.2] R22_TS    ||
        "stored_slots" => table.stored_slots = parse_u8_dec(leading_ascii_token(val), line_no)?,                     // | || [B.2] R22_SS    ||
        "word_width" => {                                                                                            // | || [B.2] R22_WW    ||
            if let Some(open) = val.find('(')                                                                        // | || [B.2] R22_WW1   ||
                && let Some(b_pos) = val[open + 1..].find('B')                                                       // | || [B.2] R22_WW2   ||
            {                                                                                                        // | || [B.2] R22_WWB   ||
                table.word_bytes = parse_u8_dec(&val[open + 1..][..b_pos], line_no)?;                                // | || [B.2] R22_WW3   ||
            }                                                                                                        // | || [B.2] R22_WWE   ||
        }                                                                                                            // | || [B.2] R22_WWN   ||
        _ => {}                                                                                                      // | || [B.2] R22_O     ||
    }                                                                                                                // | || [B.2] R22_ME    ||
    Ok(())                                                                                                           // | || [B.2] R22_OK    ||
}                                                                                                                    // | || [B.2] FN_R22E   ||
fn split_code_and_group(tag: &str, line_no: usize)                                                                   // | || [B.2] FN_SCGA   ||
-> Result<(FixedStr<8>, FixedStr<16>), ScanError> {                                                                  // | || [B.2] FN_SCGB   ||
    let mut parts = trim_ascii(tag).split_ascii_whitespace();                                                        // | || [B.2] SCG_P     ||
    let code = parts.next().ok_or(ScanError::InvalidField(line_no))?;                                                // | || [B.2] SCG_C     ||
    let group = parts.next().ok_or(ScanError::InvalidField(line_no))?;                                               // | || [B.2] SCG_G     ||
    if parts.next().is_some() { return Err(ScanError::InvalidField(line_no)); }                                      // | || [B.2] SCG_EX    ||
    Ok((FixedStr::from_checked_str(code, line_no)?, FixedStr::from_checked_str(group, line_no)?))                    // | || [B.2] SCG_OK    ||
}                                                                                                                    // | || [B.2] FN_SCGE   ||
/** Parses geometric `data/abi/registers.tablet` into `(RegisterTable, RegisterTrace)` cleanly. */                   // | || [B.2] TB_DOC1   ||
/** */                                                                                                               // | || [B.2] TB_DOC2   ||
/** Enforces Option A `143`-col / transitional `140` / legacy `100` walls, W^X & 5-Block order. */                   // | || [B.2] TB_DOC3   ||
/** */                                                                                                               // | || [B.2] TB_DOC4   ||
/** # Errors */                                                                                                      // | || [B.2] TB_DOC5   ||
/** Returns [`ScanError`] on collider fracture, missing block, or symmetry drift. */                                 // | || [B.2] TB_DOC6   ||
pub fn parse_registers_tablet_with_trace(                                                                            // | || [B.2] FN_TBT    ||
    raw: &[u8],                                                                                                      // | || [B.2] TBT_P     ||
) -> Result<(RegisterTable, RegisterTrace), ScanError> {                                                             // | || [B.2] TBT_R     ||
    let text = validate_ascii(raw)?;                                                                                 // | || [B.2] TBT_ASC   ||
    let mut table = RegisterTable::empty_zeroed();                                                                   // | || [B.2] TBT_TB    ||
    let mut trace = RegisterTrace::empty(SourceFormat::Tablet);                                                      // | || [B.2] TBT_TR    ||
    let (mut expected_block, mut active_block, mut active_room) = (1u8, 0u8, (0u8, 0u8));                            // | || [B.2] TBT_ST    ||
    let mut wx_safe = false;                                                                                         // | || [B.2] TBT_WX    ||
    let mut planes_seen = [false; PLANE_COUNT];                                                                      // | || [B.2] TBT_PS    ||
    let mut regs_seen = [false; REGISTER_SLOTS_TOTAL];                                                               // | || [B.2] TBT_RS    ||
    for (idx, raw_line) in text.lines().enumerate() {                                                                // | || [B.2] TBT_LP    ||
        let line_no = idx + 1;                                                                                       // | || [B.2] TBT_LN    ||
        trace.lines_scanned = clamp_u16(line_no);                                                                    // | || [B.2] TBT_LS    ||
        let Some(row) = validate_tablet_line(strip_cr(raw_line), line_no)? else { continue; };                       // | || [B.2] TBT_VL    ||
        if let Some(b) = parse_block_marker(row.inner) {                                                             // | || [B.2] TBT_BM    ||
            if b != expected_block { return Err(ScanError::MissingBlock(expected_block)); }                          // | || [B.2] TBT_BMC   ||
            active_block = b;                                                                                        // | || [B.2] TBT_BMA   ||
            expected_block += 1;                                                                                     // | || [B.2] TBT_BME   ||
            active_room = (0, 0);                                                                                    // | || [B.2] TBT_BMR   ||
            continue;                                                                                                // | || [B.2] TBT_BMT   ||
        }                                                                                                            // | || [B.2] TBT_BMND  ||
        let is_wx = row.gutter.contains("wx_safe") || row.gutter.contains("pure_data")                               // | || [B.2] TBT_WX1   ||
            || row.inner.contains("wx_safe");                                                                        // | || [B.2] TBT_WX2   ||
        if active_block == 1 && is_wx { wx_safe = true; }                                                            // | || [B.2] TBT_WXS   ||
        if let Some(room) = parse_room_marker(row.inner) { active_room = room; continue; }                           // | || [B.2] TBT_RM    ||
        if active_block == 2 && active_room == (2, 2) {                                                              // | || [B.2] TBT_R22   ||
            parse_tablet_r22(row.inner, row.gutter, line_no, &mut table, &mut trace)?;                               // | || [B.2] TBT_R22C  ||
        } else if active_block == 2 && active_room == (2, 3) {                                                       // | || [B.2] TBT_R23   ||
            parse_tablet_r23(row.inner, line_no, &mut table, &mut trace, &mut planes_seen)?;                         // | || [B.2] TBT_R23C  ||
        } else if active_block == 3 && active_room.0 == 3 {                                                          // | || [B.2] TBT_R3X   ||
            parse_tablet_r3(                                                                                         // | || [B.2] TBT_R3C1  ||
                row.inner, row.gutter, active_room.1, line_no,                                                       // | || [B.2] TBT_R3C2A ||
                &mut table, &mut trace, &mut regs_seen,                                                              // | || [B.2] TBT_R3C2B ||
            )?;                                                                                                      // | || [B.2] TBT_R3C3  ||
        }                                                                                                            // | || [B.2] TBT_ENDI  ||
    }                                                                                                                // | || [B.2] TBT_LPE   ||
    if expected_block <= 5 { return Err(ScanError::MissingBlock(expected_block)); }                                  // | || [B.2] TBT_MBLK  ||
    if !wx_safe { return Err(ScanError::ExecutableViolation(1)); }                                                   // | || [B.2] TBT_NWX   ||
    verify_counts(&planes_seen, &regs_seen)?;                                                                        // | || [B.2] TBT_VC    ||
    table.validate_invariants()?;                                                                                    // | || [B.2] TBT_VI    ||
    Ok((table, trace))                                                                                               // | || [B.2] TBT_OK    ||
}                                                                                                                    // | || [B.2] FN_TBTE   ||
fn parse_tablet_r22(                                                                                                 // | || [B.2] FN_PR22   ||
    inner: &str, gutter: &str, ln: usize, table: &mut RegisterTable, trace: &mut RegisterTrace,                      // | || [B.2] PR22_P    ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] PR22_R    ||
    if let Some([left, right]) = split_pipes::<2>(inner) {                                                           // | || [B.2] PR22_SP   ||
        parse_reg_room22_pair(left, gutter, ln, table)?;                                                             // | || [B.2] PR22_L    ||
        parse_reg_room22_pair(right, gutter, ln, table)?;                                                            // | || [B.2] PR22_RG   ||
        if trace.header_origin.line_start == 0 {                                                                     // | || [B.2] PR22_O1   ||
            trace.header_origin =                                                                                    // | || [B.2] PR22_O2A  ||
                SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 2, 2, 2, ln);                             // | || [B.2] PR22_O2B  ||
        } else { trace.header_origin.record_line(ln); }                                                              // | || [B.2] PR22_O3   ||
    }                                                                                                                // | || [B.2] PR22_SPE  ||
    Ok(())                                                                                                           // | || [B.2] PR22_OK   ||
}                                                                                                                    // | || [B.2] FN_PR22E  ||
fn parse_tablet_r23(                                                                                                 // | || [B.2] FN_PR23   ||
    inner: &str, ln: usize, table: &mut RegisterTable, trace: &mut RegisterTrace,                                    // | || [B.2] PR23_P1   ||
    seen: &mut [bool; PLANE_COUNT],                                                                                  // | || [B.2] PR23_P2   ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] PR23_R    ||
    if let Some([plane_s, pol_s, idx_s, _off, _role]) = split_pipes::<5>(inner) {                                    // | || [B.2] PR23_SP   ||
        if plane_s == "PLANE" { return Ok(()); }                                                                     // | || [B.2] PR23_HDR  ||
        let plane = RegisterPlane::from_id(plane_s).ok_or(ScanError::InvalidField(ln))?;                             // | || [B.2] PR23_PL   ||
        let polarity = parse_i8_dec(pol_s, ln)?;                                                                     // | || [B.2] PR23_PO   ||
        let (index_min, index_max) = parse_i8_range(idx_s, ln)?;                                                     // | || [B.2] PR23_RG   ||
        let pidx = plane as usize;                                                                                   // | || [B.2] PR23_PI   ||
        if seen[pidx] { return Err(ScanError::ParityMismatch); }                                                     // | || [B.2] PR23_SN   ||
        seen[pidx] = true;                                                                                           // | || [B.2] PR23_SN2  ||
        table.planes[pidx] = PlaneSpec { plane, polarity, index_min, index_max };                                    // | || [B.2] PR23_TB   ||
        trace.plane_origins[pidx] = SourceOrigin::tablet_row(SourceZone::TabletInner, 2, 2, 3, ln);                  // | || [B.2] PR23_TR   ||
    }                                                                                                                // | || [B.2] PR23_SPE  ||
    Ok(())                                                                                                           // | || [B.2] PR23_OK   ||
}                                                                                                                    // | || [B.2] FN_PR23E  ||
fn parse_tablet_r3(                                                                                                  // | || [B.2] FN_PR3    ||
    inner: &str, gutter: &str, minor: u8, ln: usize,                                                                 // | || [B.2] PR3_P1    ||
    table: &mut RegisterTable, trace: &mut RegisterTrace, seen: &mut [bool; REGISTER_SLOTS_TOTAL],                   // | || [B.2] PR3_P2    ||
) -> Result<(), ScanError> {                                                                                         // | || [B.2] PR3_R     ||
    let Some(plane) = RegisterPlane::from_body_room(minor) else { return Ok(()); };                                  // | || [B.2] PR3_PL    ||
    let row7 = if let Some(c8) = split_pipes::<8>(inner) {                                                           // | || [B.2] PR3_R7A1  ||
        Some([c8[0], c8[1], c8[2], c8[3], c8[4], c8[5], c8[6]])                                                      // | || [B.2] PR3_R7A2  ||
    } else { split_pipes::<7>(inner) };                                                                              // | || [B.2] PR3_R7B   ||
    if let Some([idx_s, tri_s, name_s, off_s, x86_s, arm_s, rv_s]) = row7 {                                          // | || [B.2] PR3_M     ||
        if idx_s == "IDX" { return Ok(()); }                                                                         // | || [B.2] PR3_HDR   ||
        let reg_idx = parse_i8_dec(idx_s, ln)?;                                                                      // | || [B.2] PR3_IX    ||
        let tribble = parse_tribble(tri_s).ok_or(ScanError::InvalidField(ln))?;                                      // | || [B.2] PR3_TRB   ||
        let offset = parse_i16_dec(off_s, ln)?;                                                                      // | || [B.2] PR3_OF    ||
        let tag = extract_gutter_bracket(gutter).ok_or(ScanError::InvalidField(ln))?;                                // | || [B.2] PR3_TAG   ||
        let (code, group) = split_code_and_group(tag, ln)?;                                                          // | || [B.2] PR3_CG    ||
        let slot = canonical_slot(reg_idx).ok_or(ScanError::InvalidNumber(ln))?;                                     // | || [B.2] PR3_SL    ||
        if seen[slot] { return Err(ScanError::ParityMismatch); }                                                     // | || [B.2] PR3_SN    ||
        seen[slot] = true;                                                                                           // | || [B.2] PR3_SN2   ||
        table.entries[slot] = RegisterSpec {                                                                         // | || [B.2] PR3_ENT   ||
            index: reg_idx, tribble, code, plane, group, storage_offset_bytes: offset,                               // | || [B.2] PR3_EN1   ||
            name: FixedStr::from_checked_str(name_s, ln)?,                                                           // | || [B.2] PR3_EN2A  ||
            x86_64: FixedStr::from_checked_str(x86_s, ln)?,                                                          // | || [B.2] PR3_EN2B  ||
            arm64: FixedStr::from_checked_str(arm_s, ln)?,                                                           // | || [B.2] PR3_EN3A  ||
            riscv64: FixedStr::from_checked_str(rv_s, ln)?,                                                          // | || [B.2] PR3_EN3B  ||
        };                                                                                                           // | || [B.2] PR3_ENE   ||
        trace.entry_origins[slot] =                                                                                  // | || [B.2] PR3_TRA   ||
            SourceOrigin::tablet_row(SourceZone::TabletInnerAndGutter, 3, 3, minor, ln);                             // | || [B.2] PR3_TRB2  ||
    }                                                                                                                // | || [B.2] PR3_ME    ||
    Ok(())                                                                                                           // | || [B.2] PR3_OK    ||
}                                                                                                                    // | || [B.2] FN_PR3E   ||
/** Parses geometric `data/abi/registers.tablet` directly into [`RegisterTable`]. */                                 // | || [B.2] TB_SDOC1  ||
/** */                                                                                                               // | || [B.2] TB_SDOC2  ||
/** Enforces Option A `143`-col / transitional `140` / legacy `100` walls, W^X & 5-Block order. */                   // | || [B.2] TB_SDOC3  ||
/** */                                                                                                               // | || [B.2] TB_SDOC4  ||
/** # Errors */                                                                                                      // | || [B.2] TB_SDOC5  ||
/** Returns [`ScanError`] on collider fracture, missing block, or symmetry drift. */                                 // | || [B.2] TB_SDOC6  ||
pub fn parse_registers_tablet(raw: &[u8]) -> Result<RegisterTable, ScanError> {                                      // | || [B.2] FN_TB     ||
    parse_registers_tablet_with_trace(raw).map(|(table, _)| table)                                                   // | || [B.2] TB_CALL   ||
}                                                                                                                    // | || [B.2] FN_TBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Reads both registers.toml and 143-col registers.tablet cleanly with line citations.    : || [Z:-1] HUMAN    ||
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
// || | WHY Systems: Verification locks 3 const asserts; Validation runs register_reader_self_audit() + 4-section tests.| || [A.0] ENGINE    ||
// || | Signal Triad: Catch=Option/Continue | Throw=ScanError | Tripwire=W^X/Wall/const pins (+1/0/-1/NULL T4)          | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=3|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Trace & Slot Count Pins | Z=0 PINS ]------------------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(PLANE_COUNT == 4);                                                                             // | || [A.1] PIN_PL    ||
const _: () = assert!(REGISTER_SLOTS_TOTAL == 27);                                                                   // | || [A.1] PIN_RG    ||
const _: () = assert!(core::mem::size_of::<RegisterTrace>() > 0);                                                    // | || [A.1] PIN_TR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory Register Reader Self-Audit Probe | Z=0 AUDIT ]------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies empty, W^X shebang, and short-wall fracture inputs fail cleanly without heap. */                        // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns a static diagnostic string if empty, `#!`, or short-wall inputs succeed. */                              // | || [A.2] DOC_SA4   ||
pub fn register_reader_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] FN_SA     ||
    if parse_registers_toml(b"").is_ok() || parse_registers_tablet(b"").is_ok() {                                    // | || [A.2] SA_EMP    ||
        return Err("register reader self-audit failed: empty input accepted");                                       // | || [A.2] SA_EE     ||
    }                                                                                                                // | || [A.2] SA_EEND   ||
    if parse_registers_tablet(b"#!/usr/bin/env\n") != Err(ScanError::ExecutableViolation(1)) {                       // | || [A.2] SA_WX     ||
        return Err("register reader self-audit failed: W^X shebang bypassed");                                       // | || [A.2] SA_WXE    ||
    }                                                                                                                // | || [A.2] SA_WXEND  ||
    if parse_registers_tablet(b"| bad_width |\n") != Err(ScanError::WallFracture(1)) {                               // | || [A.2] SA_WF     ||
        return Err("register reader self-audit failed: short-wall fracture bypassed");                               // | || [A.2] SA_WFE    ||
    }                                                                                                                // | || [A.2] SA_WFEND  ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Nominal Golden Path Helpers)                                                          // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_reg_reader_sec1_always_pass_pair_and_gutter_split() {                                                    // | || [A.3] T1_FN     ||
        let mut t = RegisterTable::empty_zeroed();                                                                   // | || [A.3] T1_TB     ||
        assert!(                                                                                                     // | || [A.3] T1_A1A    ||
            parse_reg_room22_pair("register_address : -13..+13", "size:   208 bytes    ", 1, &mut t)                 // | || [A.3] T1_A1B    ||
                .is_ok()                                                                                             // | || [A.3] T1_A1B2   ||
        );                                                                                                           // | || [A.3] T1_A1C    ||
        assert!(parse_reg_room22_pair("word_width : 64-bit (8B)", "", 2, &mut t).is_ok());                           // | || [A.3] T1_A2     ||
        assert_eq!(                                                                                                  // | || [A.3] T1_A3A    ||
            (t.address_min, t.address_max, t.regbank_size_bytes, t.word_bytes), (-13, 13, 208, 8)                    // | || [A.3] T1_A3B    ||
        );                                                                                                           // | || [A.3] T1_A3C    ||
        let (code, grp) = split_code_and_group("X+4   value", 3).unwrap();                                           // | || [A.3] T1_SG     ||
        assert_eq!((code.as_str(), grp.as_str()), ("X+4", "value"));                                                 // | || [A.3] T1_A4     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)                                                // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_reg_reader_sec2_never_fail_rejects_short_inputs() {                                                      // | || [A.3] T2_FN     ||
        assert_eq!(parse_registers_toml(b"[layout]\nword_bytes = 8\n"),                                              // | || [A.3] T2_A1A    ||
            Err(ScanError::CountMismatch { expected: 4, found: 0 }));                                                // | || [A.3] T2_A1B    ||
        assert_eq!(parse_registers_tablet(b"| bad_width |\n"), Err(ScanError::WallFracture(1)));                     // | || [A.3] T2_A2     ||
        assert_eq!(parse_registers_toml(b"[registers]\n[[planes]]\nid = \"csr_negative\"\n"),                        // | || [A.3] T2_A3A    ||
            Err(ScanError::InvalidField(2)));                                                                        // | || [A.3] T2_A3B    ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Canonical Slot Mapping & Room Taxonomy)                                                // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_reg_reader_sec3_invariants_room_and_slot_bounds() {                                                      // | || [A.3] T3_FN     ||
        assert_eq!(RegisterPlane::from_body_room(1), Some(RegisterPlane::CenterEquilibrium));                        // | || [A.3] T3_A1     ||
        assert_eq!(RegisterPlane::from_body_room(2), Some(RegisterPlane::ExecPositive));                             // | || [A.3] T3_A2     ||
        assert_eq!(RegisterPlane::from_body_room(3), Some(RegisterPlane::CsrNegative));                              // | || [A.3] T3_A3     ||
        assert_eq!(RegisterPlane::from_body_room(4), Some(RegisterPlane::ExtReserved));                              // | || [A.3] T3_A4     ||
        assert_eq!(canonical_slot(0), Some(0));                                                                      // | || [A.3] T3_A5     ||
        assert_eq!(canonical_slot(13), Some(13));                                                                    // | || [A.3] T3_A6     ||
        assert_eq!(canonical_slot(-1), Some(14));                                                                    // | || [A.3] T3_A7     ||
        assert_eq!(canonical_slot(-13), Some(26));                                                                   // | || [A.3] T3_A8     ||
        assert_eq!(canonical_slot(-14), None);                                                                       // | || [A.3] T3_A9     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_reg_reader_sec4_emergence_self_audit_and_readiness() {                                                   // | || [A.3] T4_FN     ||
        assert!(register_reader_self_audit().is_ok());                                                               // | || [A.3] T4_A1     ||
        assert!(is_register_reader_ready());                                                                         // | || [A.3] T4_A2     ||
        assert_eq!(register_reader_status(), "READY");                                                               // | || [A.3] T4_A3     ||
        assert_eq!(REGISTER_READER_MODULE_ID, "omnicode.track0.bedrock.registers.reader");                           // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Deuteronomy 10:2 Seal                            || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms both registers.toml and registers.tablet readers work before boot loads register maps.   | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_register_reader_ready(), register_reader_status(), REGISTER_READER_MODULE_ID & T4.      | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 3 static pins, register_reader_self_audit(), and 4 test sections.          | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the dual register reader passes [`register_reader_self_audit`]. */                           // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_register_reader_ready() -> bool { register_reader_self_audit().is_ok() }                                   // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 register status telemetry. */                                   // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn register_reader_status() -> &'static str {                                                                    // | || [C.1] FN_STS1   ||
    if is_register_reader_ready() { "READY" } else { "UNAVAILABLE" }                                                 // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 3 static pins + register_reader_self_audit + 4 test sections green; dual readers verified.       | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Reader idle at t=0 waiting on caller byte slices from disk or embedded ROM.                      | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Wall/pillar fracture, InvalidField(ln), or count mismatch snaps cleanly back via ScanError.      | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> W^X shebang injection (#!) or MissingBlock halts tablet intake immediately at 0xF3.              | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Register Reader Module Identity Seal | Z=0 SEAL ]------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 dual `.toml`/`.tablet` register reader. */                                  // | || [C.3] DOC_ID    ||
pub const REGISTER_READER_MODULE_ID: &str = "omnicode.track0.bedrock.registers.reader";                              // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Deuteronomy 10:2) | Z=-1 SANCTUARY ]----------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | WRITE ON THE TABLES THE WORDS WHICH YOU BROKE ] ------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Isaiah 43:4 (open:WEB) [C76.45[-0+--]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "Since you have been precious and honored in my sight, and I have loved you; therefore I will give people   : || [Z:-1] VERSE    ||
// ||   :    in your place, and nations instead of your life."                                                          : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
