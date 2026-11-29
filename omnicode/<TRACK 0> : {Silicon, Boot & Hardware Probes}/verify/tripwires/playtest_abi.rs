// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Live Playtest Witness: ABI Triangles, Silicon Cells & Traps   | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/verify/tripwires/playtest_abi.rs                   | || [M.1] FILE      ||
// || | @id            omnicode.track0.verify.playtest_abi                                                              | || [M.2] IDENTITY  ||
// || | @group         track0.verify.playtest                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 4 - Live Hardware, Silicon-Cell & ABI Provenance Playtest Witness                  | || [M.2] LAYER     ||
// || | @archetype     verification | interactive_playtest_witness                                                      | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Verification Floor                                                              | || [M.4] SYSTEM    ||
// || | @role          Render Chassis DAG, 4 Schema Pairs, 8 Fault Traps & 6 Omni Files                                 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 7-Domain Silicon, DAG & ABI Witness)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 Edition (std hosted binary over no_std core crate)                         | || [M.5] CHASSIS   ||
// || | @scale         O(N) 6-omni + 4-schema read + O(128) DAG + O(1) 64B/208B/256B probes                             | || [M.5] SCALE     ||
// || | @seams         in: omnicode_track0 bedrock, data/{abi,profiles}/*, bedrock/omni/* | out: stdout/ExitCode        | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Zero external crates (std only); zero temp writes to disk.                                    | || [M.6] INVAR 2   ||
// || |                3. Verifies 128-state DAG, 4 schemas, 13s, 27r, 8/8 traps, 6 omni & 62-col status card.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Genesis 42:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Send one of you, and let him fetch your brother, and ye shall be kept in prison, that your words           : || [Z:-1] ANCHOR   ||
// ||   :    may be proved, whether there be any truth in you: or else by the life of Pharaoh surely ye are spies."     : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Exodus 15:25                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Then he cried to Yahweh. Yahweh showed him a tree, and he threw it into the waters, and the waters         : || [Z:-1] LIGHT    ||
// ||   :    were made sweet. There he made a statute and an ordinance for them, and there he tested them;"             : || [Z:-1] LIGHT2   ||
// ||   : @principle     Live playtest witness verifies chassis DAG, 4 schemas, 8 traps, and 6 omni files               : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8823616f03ba08cc738b4ff6:0f00c5439537507145ad5788ccc01df14b21bf6530c3ab16      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Prints a live side-by-side playtest showing 7-bit DAG, 4 schemas, sentinel signals,  : || [Z:-1] HUMAN    ||
// ||   :     and 27 CPU registers read from both .tablet and .toml, plus 8 fault traps & all 6 omni specs.             : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Proves 36/128 DAG, 4 schema pairs, no_std *_with_trace spans,         : || [Z:-1] ENGINE   ||
// ||   :     silicon -1/0/+1/NULL classifiers, 64B-aligned 256B bank, 8/8 traps & all 6 Option A omni specs.           : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Hosted Imports & Stack Formatter                   || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Imports | O.2 Bedrock Imports | O.3 StackBuf | O.4 Helpers | O.5 Model | O.6 Posture             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Hosted Standard Library Imports | Z=0 MACHINE SURFACE ]-------------------------+ || [O.1] Z=0 BOX   ||
/*! Track 0 Layer 4 live playtest witness displaying chassis DAG, silicon cells, 4 schemas, */                       // | || [O.1] DOC_M1    ||
/*! 13 sentinels, 27 registers, exact provenance traces, 10 fault traps & 6 omni envelopes. */                       // | || [O.1] DOC_M2    ||
use core::fmt::{self, Write};                                                                                        // | || [O.1] USE_FMT   ||
use std::borrow::ToOwned;                                                                                            // | || [O.1] USE_OWN   ||
use std::env;                                                                                                        // | || [O.1] USE_ENV   ||
use std::fs;                                                                                                         // | || [O.1] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PTH   ||
use std::process::ExitCode;                                                                                          // | || [O.1] USE_EX    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: No-Std Track 0 Crate Imports | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::readers::registers::{                                                                           // | || [O.2] USE_RR1   ||
    parse_registers_tablet_with_trace, parse_registers_toml_with_trace,                                              // | || [O.2] USE_RR2   ||
};                                                                                                                   // | || [O.2] USE_RR3   ||
use omnicode_track0::registers::{                                                                                    // | || [O.2] USE_RG1   ||
    AlignedRegBank, REGBANK_SRAM_6T_TRANSISTORS, RegBank, RegisterTable, negate_tribble,                             // | || [O.2] USE_RG2   ||
};                                                                                                                   // | || [O.2] USE_RG3   ||
use omnicode_track0::readers::tablet::{                                                                              // | || [O.2] USE_TR1   ||
    detect_document_format, parse_any_document, parse_any_document_with_visitor,                                     // | || [O.2] USE_TR2   ||
};                                                                                                                   // | || [O.2] USE_TR3   ||
use omnicode_track0::scan::{                                                                                         // | || [O.2] USE_SCN1  ||
    SCAN_INTERFACE_REV, SCAN_MASK_ALL, SCAN_MODULE_ID, SCAN_PARSE_MODULE_ID,                                         // | || [O.2] USE_SCN2  ||
    SCAN_SUBMODULE_COUNT, SCAN_TYPES_MODULE_ID, SCAN_VAULT_MODULE_ID, SourceFormat, SourceOrigin,                    // | || [O.2] USE_SCN2B ||
    is_scan_parse_ready, is_scan_ready, is_scan_types_ready, is_scan_vault_ready,                                    // | || [O.2] USE_SCN2C ||
    parse_tablet_identity, parse_toml_identity, parse_u8_hex, scan_all_leaves_ready,                                 // | || [O.2] USE_SCN2D ||
    scan_mask_is_coherent, scan_self_audit, scan_status, validate_ascii,                                             // | || [O.2] USE_SCN2E ||
};                                                                                                                   // | || [O.2] USE_SCN3  ||
use omnicode_track0::sentinels::{                                                                                    // | || [O.2] USE_SN1   ||
    BAND_ESCAPE_COUNT, BAND_NULL_COUNT, BAND_T4_COUNT, BAND_TRAPS_COUNT,                                             // | || [O.2] USE_SN2   ||
    SENTINEL_COUNT, SentinelCode, SentinelTable, T4State, is_recoverable_sentinel,                                   // | || [O.2] USE_SN3   ||
    is_sentinel_byte, is_tryte5_data, sentinel_band_for_byte, sentinel_t4_state,                                     // | || [O.2] USE_SN4   ||
};                                                                                                                   // | || [O.2] USE_SN5   ||
use omnicode_track0::readers::sentinels::{                                                                           // | || [O.2] USE_SR1   ||
    parse_sentinels_tablet_with_trace, parse_sentinels_toml_with_trace,                                              // | || [O.2] USE_SR2   ||
};                                                                                                                   // | || [O.2] USE_SR3   ||
use omnicode_track0::trit::arith::{TRIT_ARITH_MODULE_ID, is_trit_arith_ready};                                       // | || [O.2] USE_TA    ||
use omnicode_track0::trit::codec::{TRIT_CODEC_MODULE_ID, is_trit_codec_ready};                                       // | || [O.2] USE_TC    ||
use omnicode_track0::trit::types::{TRIT_TYPES_MODULE_ID, is_trit_types_ready};                                       // | || [O.2] USE_TT    ||
use omnicode_track0::trit::{                                                                                         // | || [O.2] USE_TR1   ||
    TRIT_INTERFACE_REV, TRIT_MASK_ALL, TRIT_MODULE_ID, TRIT_SUBMODULE_COUNT, is_trit_ready,                          // | || [O.2] USE_TR2   ||
    trit_mask_is_coherent, trit_self_audit, trit_status, trit_submodules_ready,                                      // | || [O.2] USE_TR3   ||
};                                                                                                                   // | || [O.2] USE_TRE   ||
use omnicode_track0::chassis::{                                                                                      // | || [O.2] USE_CH1   ||
    CHASSIS_INTERFACE_REV, CHASSIS_MODULE_ID, ChassisProbe, chassis_self_audit, chassis_status,                      // | || [O.2] USE_CH2   ||
    execute_chassis_probe, is_chassis_ready,                                                                         // | || [O.2] USE_CH3   ||
};                                                                                                                   // | || [O.2] USE_CHE   ||
use omnicode_track0::{                                                                                               // | || [O.2] USE_HB1   ||
    BEDROCK_ACTIVE_MASK_RUST, BEDROCK_BIT_REG_READER, BEDROCK_BIT_REGISTERS, BEDROCK_BIT_SCAN,                       // | || [O.2] USE_HB1B  ||
    BEDROCK_BIT_SENTINEL_READER, BEDROCK_BIT_SENTINELS, BEDROCK_BIT_TRIT, BEDROCK_MODULE_ID,                         // | || [O.2] USE_HB2A  ||
    TIER_IDEAL, TIER_MAX,                                                                                            // | || [O.2] USE_HB2   ||
    TIER_MIN, TIER_NULL, VIEW_COLS_COMPACT, VIEW_COLS_CONTENT, VIEW_COLS_RESCUE,                                     // | || [O.2] USE_HB3   ||
    VIEW_COLS_SOVEREIGN, arch_name, bedrock_mask_is_coherent, bedrock_self_audit,                                    // | || [O.2] USE_HB4   ||
    classify_cacheline, classify_simd, plat_name, probe_chassis, regbank_stride_bytes,                               // | || [O.2] USE_HB5   ||
    select_view_cols, vault_slab_bytes,                                                                              // | || [O.2] USE_HB6   ||
};                                                                                                                   // | || [O.2] USE_HBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Stack-Backed Text Formatter & Four-Schema / Six-Omni Tables | Z=0 BOUNDS ]-----------------------------+ || [O.3] Z=0 BOX   ||
const PLAYTEST_SCHEMA_PAIRS: [(&str, &str); 7] = [                                                                   // | || [O.3] TBL_SCH1  ||
    ("data/abi/sentinels/sentinels.toml", "data/abi/sentinels/sentinels.tablet"),                                    // | || [O.3] TBL_SCH2  ||
    ("data/abi/registers/registers.toml", "data/abi/registers/registers.tablet"),                                    // | || [O.3] TBL_SCH3  ||
    ("data/abi/trit/trit.toml", "data/abi/trit/trit.tablet"),                                                        // | || [O.3] TBL_SCH3B ||
    ("data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet"),                                            // | || [O.3] TBL_SCH3C ||
    ("data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet"),                                    // | || [O.3] TBL_SCH3D ||
    (                                                                                                                // | || [O.3] TBL_SCH4A ||
        "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                      // | || [O.3] TBL_SCH4B ||
        "data/profiles/elasticity_tiers/elasticity_tiers.tablet",                                                    // | || [O.3] TBL_SCH4C ||
    ),                                                                                                               // | || [O.3] TBL_SCH4D ||
    (                                                                                                                // | || [O.3] TBL_SCH5A ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                            // | || [O.3] TBL_SCH5B ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet",                                          // | || [O.3] TBL_SCH5C ||
    ),                                                                                                               // | || [O.3] TBL_SCH5D ||
];                                                                                                                   // | || [O.3] TBL_SCHE  ||
const PLAYTEST_OMNI_FILES: [&str; 6] = [                                                                             // | || [O.3] TBL_OMN1  ||
    "bedrock/omni/tablet_reader/tablet_reader.tape",                                                                 // | || [O.3] TBL_OMN2  ||
    "bedrock/omni/tablet_reader/tablet_reader.omni",                                                                 // | || [O.3] TBL_OMN3  ||
    "bedrock/omni/bedrock/bedrock.tape",                                                                             // | || [O.3] TBL_OMN4  ||
    "bedrock/omni/bedrock/bedrock.omni",                                                                             // | || [O.3] TBL_OMN5  ||
    "bedrock/omni/scan/scan.tape",                                                                                   // | || [O.3] TBL_OMN6  ||
    "bedrock/omni/scan/scan.omni",                                                                                   // | || [O.3] TBL_OMN7  ||
];                                                                                                                   // | || [O.3] TBL_OMNE  ||
struct StackBuf<const N: usize> {                                                                                    // | || [O.3] ST_BUF    ||
    buf: [u8; N],                                                                                                    // | || [O.3] BUF_ARR   ||
    len: usize,                                                                                                      // | || [O.3] BUF_LEN   ||
}                                                                                                                    // | || [O.3] BUF_END   ||
impl<const N: usize> StackBuf<N> {                                                                                   // | || [O.3] IMPL_BUF  ||
    const fn new() -> Self { Self { buf: [0u8; N], len: 0 } }                                                        // | || [O.3] BUF_NEW   ||
    fn into_string(self) -> String {                                                                                 // | || [O.3] BUF_STR   ||
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("").to_owned()                                         // | || [O.3] BUF_STRB  ||
    }                                                                                                                // | || [O.3] BUF_STRE  ||
}                                                                                                                    // | || [O.3] IMPL_BUFE ||
impl<const N: usize> Write for StackBuf<N> {                                                                         // | || [O.3] IMPL_WRT  ||
    fn write_str(&mut self, s: &str) -> fmt::Result {                                                                // | || [O.3] WRT_FN    ||
        let b = s.as_bytes();                                                                                        // | || [O.3] WRT_B     ||
        let take = b.len().min(N.saturating_sub(self.len));                                                          // | || [O.3] WRT_TK    ||
        self.buf[self.len..self.len + take].copy_from_slice(&b[..take]);                                             // | || [O.3] WRT_CP    ||
        self.len += take;                                                                                            // | || [O.3] WRT_INC   ||
        Ok(())                                                                                                       // | || [O.3] WRT_OK    ||
    }                                                                                                                // | || [O.3] WRT_FNE   ||
}                                                                                                                    // | || [O.3] IMPL_WRTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Silicon Witness Check Helper & Fault Counter POD | Z=0 SURFACE ]---------------------------------------+ || [O.4] Z=0 BOX   ||
fn check_silicon_resonance() -> bool {                                                                               // | || [O.4] FN_SIL    ||
    let ch = probe_chassis();                                                                                        // | || [O.4] SIL_CH    ||
    let chassis_ok = CHASSIS_INTERFACE_REV == 5                                                                      // | || [O.4] SIL_F1A   ||
        && CHASSIS_MODULE_ID == "omnicode.track0.bedrock.chassis"                                                    // | || [O.4] SIL_F1B   ||
        && chassis_self_audit().is_ok()                                                                              // | || [O.4] SIL_F1C   ||
        && is_chassis_ready()                                                                                        // | || [O.4] SIL_F1D   ||
        && chassis_status() == "READY"                                                                               // | || [O.4] SIL_F1E   ||
        && execute_chassis_probe() == Ok(ch);                                                                        // | || [O.4] SIL_F1F   ||
    chassis_ok                                                                                                       // | || [O.4] SIL_F1G   ||
        && ch.view_cols_min == VIEW_COLS_RESCUE                                                                      // | || [O.4] SIL_1     ||
        && ch.view_cols_max == VIEW_COLS_SOVEREIGN                                                                   // | || [O.4] SIL_2     ||
        && select_view_cols(160) == VIEW_COLS_SOVEREIGN                                                              // | || [O.4] SIL_3     ||
        && select_view_cols(121) == VIEW_COLS_CONTENT                                                                // | || [O.4] SIL_4     ||
        && select_view_cols(105) == VIEW_COLS_COMPACT                                                                // | || [O.4] SIL_5     ||
        && select_view_cols(72) == VIEW_COLS_RESCUE                                                                  // | || [O.4] SIL_6     ||
        && classify_cacheline(32) == TIER_MIN                                                                        // | || [O.4] SIL_7     ||
        && classify_cacheline(64) == TIER_IDEAL                                                                      // | || [O.4] SIL_8     ||
        && classify_cacheline(128) == TIER_MAX                                                                       // | || [O.4] SIL_9     ||
        && classify_cacheline(48) == TIER_NULL                                                                       // | || [O.4] SIL_10    ||
        && classify_simd(8) == TIER_MIN                                                                              // | || [O.4] SIL_11    ||
        && classify_simd(16) == TIER_MIN                                                                             // | || [O.4] SIL_12    ||
        && classify_simd(32) == TIER_IDEAL                                                                           // | || [O.4] SIL_13    ||
        && classify_simd(64) == TIER_MAX                                                                             // | || [O.4] SIL_14    ||
        && classify_simd(24) == TIER_NULL                                                                            // | || [O.4] SIL_15    ||
        && vault_slab_bytes(32) == 288                                                                               // | || [O.4] SIL_16    ||
        && vault_slab_bytes(64) == 576                                                                               // | || [O.4] SIL_17    ||
        && vault_slab_bytes(128) == 1152                                                                             // | || [O.4] SIL_18    ||
        && vault_slab_bytes(48) == 0                                                                                 // | || [O.4] SIL_19    ||
        && regbank_stride_bytes(32) == 224                                                                           // | || [O.4] SIL_20    ||
        && regbank_stride_bytes(64) == 256                                                                           // | || [O.4] SIL_21    ||
        && regbank_stride_bytes(128) == 256                                                                          // | || [O.4] SIL_22    ||
        && regbank_stride_bytes(96) == 0                                                                             // | || [O.4] SIL_23    ||
        && RegBank::cacheline_count(32) == 7                                                                         // | || [O.4] SIL_24    ||
        && RegBank::cacheline_count(64) == 4                                                                         // | || [O.4] SIL_25    ||
        && RegBank::cacheline_count(128) == 2                                                                        // | || [O.4] SIL_26    ||
        && RegBank::cacheline_count(48) == 0                                                                         // | || [O.4] SIL_27    ||
        && core::mem::size_of::<AlignedRegBank>() == 256                                                             // | || [O.4] SIL_28    ||
        && core::mem::align_of::<AlignedRegBank>() == 64                                                             // | || [O.4] SIL_29    ||
        && REGBANK_SRAM_6T_TRANSISTORS == 9984                                                                       // | || [O.4] SIL_30    ||
}                                                                                                                    // | || [O.4] FN_SILE   ||
fn check_sentinel_resonance(table: &SentinelTable) -> bool {                                                         // | || [O.4] FN_SNR    ||
    let sum = BAND_T4_COUNT + BAND_ESCAPE_COUNT + BAND_TRAPS_COUNT + BAND_NULL_COUNT;                                // | || [O.4] SNR_SUM   ||
    if usize::from(sum) != SENTINEL_COUNT || !is_tryte5_data(242) { return false; }                                  // | || [O.4] SNR_1A    ||
    if is_tryte5_data(243) { return false; }                                                                         // | || [O.4] SNR_1B    ||
    if is_sentinel_byte(242) || !is_sentinel_byte(243) || !is_sentinel_byte(0xFF) { return false; }                  // | || [O.4] SNR_2     ||
    if sentinel_t4_state(0xFF) != T4State::Halt || is_recoverable_sentinel(0xFF) { return false; }                   // | || [O.4] SNR_3     ||
    if !is_recoverable_sentinel(0xF8) { return false; }                                                              // | || [O.4] SNR_4     ||
    table.entries.iter().all(|e| {                                                                                   // | || [O.4] SNR_LP    ||
        SentinelCode::from_byte(e.byte_dec).is_some_and(|c| {                                                        // | || [O.4] SNR_CD    ||
            c.band() == e.band && c.t4_state() == e.t4_state && c.is_recoverable() == e.recoverable                  // | || [O.4] SNR_P1    ||
                && sentinel_band_for_byte(e.byte_dec) == Some(e.band)                                                // | || [O.4] SNR_P2    ||
                && sentinel_t4_state(e.byte_dec) == e.t4_state                                                       // | || [O.4] SNR_P3    ||
                && is_recoverable_sentinel(e.byte_dec) == e.recoverable                                              // | || [O.4] SNR_P4    ||
                && table.entry_for_byte(e.byte_dec) == Some(e)                                                       // | || [O.4] SNR_P5    ||
        })                                                                                                           // | || [O.4] SNR_CDE   ||
    })                                                                                                               // | || [O.4] SNR_LPE   ||
}                                                                                                                    // | || [O.4] FN_SNRE   ||
fn check_scan_resonance() -> bool {                                                                                  // | || [O.4] FN_SCR    ||
    let coh = (0u8..=SCAN_MASK_ALL).filter(|&m| scan_mask_is_coherent(m)).count();                                   // | || [O.4] SCR_COH   ||
    SCAN_INTERFACE_REV == 5                                                                                          // | || [O.4] SCR_REV   ||
        && SCAN_SUBMODULE_COUNT == 3                                                                                 // | || [O.4] SCR_CNT   ||
        && SCAN_MASK_ALL == 0x07                                                                                     // | || [O.4] SCR_MSK   ||
        && coh == 4                                                                                                  // | || [O.4] SCR_4OF8  ||
        && scan_all_leaves_ready()                                                                                   // | || [O.4] SCR_ALL   ||
        && is_scan_types_ready()                                                                                     // | || [O.4] SCR_TYP   ||
        && is_scan_parse_ready()                                                                                     // | || [O.4] SCR_PRS   ||
        && is_scan_vault_ready()                                                                                     // | || [O.4] SCR_VLT   ||
        && is_scan_ready()                                                                                           // | || [O.4] SCR_HUB   ||
        && scan_status() == "READY"                                                                                  // | || [O.4] SCR_STS   ||
        && scan_self_audit().is_ok()                                                                                 // | || [O.4] SCR_AUD   ||
        && SCAN_TYPES_MODULE_ID == "omnicode.track0.bedrock.scan.types"                                              // | || [O.4] SCR_ID1   ||
        && SCAN_PARSE_MODULE_ID == "omnicode.track0.bedrock.scan.parse"                                              // | || [O.4] SCR_ID2   ||
        && SCAN_VAULT_MODULE_ID == "omnicode.track0.bedrock.scan.vault"                                              // | || [O.4] SCR_ID3   ||
        && SCAN_MODULE_ID == "omnicode.track0.bedrock.scan"                                                          // | || [O.4] SCR_ID4   ||
}                                                                                                                    // | || [O.4] FN_SCRE   ||
fn check_trit_resonance() -> bool {                                                                                  // | || [O.4] FN_TRR    ||
    let coh = (0u8..=TRIT_MASK_ALL).filter(|&m| trit_mask_is_coherent(m)).count();                                   // | || [O.4] TRR_COH   ||
    TRIT_INTERFACE_REV == 5                                                                                          // | || [O.4] TRR_REV   ||
        && TRIT_SUBMODULE_COUNT == 3                                                                                 // | || [O.4] TRR_CNT   ||
        && TRIT_MASK_ALL == 0x07                                                                                     // | || [O.4] TRR_MSK   ||
        && coh == 4                                                                                                  // | || [O.4] TRR_4OF8  ||
        && trit_submodules_ready()                                                                                   // | || [O.4] TRR_ALL   ||
        && is_trit_types_ready()                                                                                     // | || [O.4] TRR_TYP   ||
        && is_trit_codec_ready()                                                                                     // | || [O.4] TRR_CDC   ||
        && is_trit_arith_ready()                                                                                     // | || [O.4] TRR_ART   ||
        && is_trit_ready()                                                                                           // | || [O.4] TRR_HUB   ||
        && trit_status() == "READY"                                                                                  // | || [O.4] TRR_STS   ||
        && trit_self_audit().is_ok()                                                                                 // | || [O.4] TRR_AUD   ||
        && TRIT_TYPES_MODULE_ID == "omnicode.track0.bedrock.trit.types"                                              // | || [O.4] TRR_ID1   ||
        && TRIT_CODEC_MODULE_ID == "omnicode.track0.bedrock.trit.codec"                                              // | || [O.4] TRR_ID2   ||
        && TRIT_ARITH_MODULE_ID == "omnicode.track0.bedrock.trit.arith"                                              // | || [O.4] TRR_ID3   ||
        && TRIT_MODULE_ID == "omnicode.track0.bedrock.trit"                                                          // | || [O.4] TRR_ID4   ||
}                                                                                                                    // | || [O.4] FN_TRRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Prints silicon hardware bounds, 4 schemas, decoded tables & 10 traps onto terminal.    : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Hosted std verifier exercising trace parsers, DAG & 62-col cards.       : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|zero_temp_writes=true                                          : || [O.6] PROMISE   ||
// ||   : Hosted imports, 4-schema/6-omni tables, and silicon classifiers ready; entering Block 3 witness core.         : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Formatters, Live Witness & 10 Fault-Inversion Probes       || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Origin, Envelope & Card Renderers | [B.2] Live DAG, Schemas, Omni & 10-Trap Runner     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Playtest Witness Cogs | Z=0 NAVIGATION MAP ]--------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   SourceOrigin, 143-Col Option A Verifier & 62-Col Playtest Status Card Renderer               | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Live DAG, 4 Schemas, 13s, 27r, 64B Bank, 6 Omni & 10-Trap Runner (run_live_playtest)         | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] SourceOrigin, 5-Block Envelope & 62-Col Card Renderer | Z=0 COGS ]----------------------------+ || [B.1] Z=0 BOX   ||
fn fmt_origin(orig: &SourceOrigin) -> String {                                                                       // | || [B.1] FN_FO     ||
    let mut b = StackBuf::<64>::new();                                                                               // | || [B.1] FO_BUF    ||
    if orig.block > 0 {                                                                                              // | || [B.1] FO_IF     ||
        let _ = write!(                                                                                              // | || [B.1] FO_W1     ||
            b, "B{}/R{}.{}:L{} [{}]",                                                                                // | || [B.1] FO_W2     ||
            orig.block, orig.room_major, orig.room_minor, orig.line_start, orig.zone.as_tag()                        // | || [B.1] FO_W3     ||
        );                                                                                                           // | || [B.1] FO_W4     ||
    } else {                                                                                                         // | || [B.1] FO_ELS    ||
        let _ = write!(b, "L{}..L{} [{}]", orig.line_start, orig.line_end, orig.zone.as_tag());                      // | || [B.1] FO_W5     ||
    }                                                                                                                // | || [B.1] FO_END    ||
    b.into_string()                                                                                                  // | || [B.1] FO_RET    ||
}                                                                                                                    // | || [B.1] FN_FOE    ||
fn check_five_block_envelope(raw: &[u8]) -> Result<(usize, bool, bool), &'static str> {                              // | || [B.1] FN_ENV    ||
    let text = core::str::from_utf8(raw).map_err(|_| "non-utf8 input")?;                                             // | || [B.1] ENV_TXT   ||
    let (mut lines, mut next_block) = (0usize, 1u8);                                                                 // | || [B.1] ENV_ST    ||
    for raw_line in text.lines() {                                                                                   // | || [B.1] ENV_LP    ||
        lines += 1;                                                                                                  // | || [B.1] ENV_INC   ||
        let line = raw_line.trim_end_matches('\r');                                                                  // | || [B.1] ENV_LN    ||
        if !line.is_ascii() { return Err("non-ascii input"); }                                                       // | || [B.1] ENV_ASC   ||
        if line.is_empty() { continue; }                                                                             // | || [B.1] ENV_EMP   ||
        if line.len() != 143 { return Err("Option A line width != 143 cols"); }                                      // | || [B.1] ENV_143   ||
        if let Some(idx) = line.find("# | ||")                                                                       // | || [B.1] ENV_PIL1  ||
            && line[..idx].trim_end().len() > 100                                                                    // | || [B.1] ENV_PIL2  ||
        {                                                                                                            // | || [B.1] ENV_PIL3  ||
            return Err("active code lane > 100 cols");                                                               // | || [B.1] ENV_PIL4  ||
        }                                                                                                            // | || [B.1] ENV_PIL5  ||
        let clean = line.trim_start_matches('#').trim_start();                                                       // | || [B.1] ENV_CL1   ||
        let inner = clean.strip_prefix("||").map(str::trim_start).unwrap_or(clean);                                  // | || [B.1] ENV_CL2   ||
        if let Some(rest) = inner.strip_prefix("BLOCK ")                                                             // | || [B.1] ENV_BLK1  ||
            && let Some(b) = rest.as_bytes().first().copied()                                                        // | || [B.1] ENV_BLK2  ||
            && b.is_ascii_digit()                                                                                    // | || [B.1] ENV_BLK3  ||
            && rest.as_bytes().get(1) == Some(&b':')                                                                 // | || [B.1] ENV_BLK4  ||
            && (b - b'0') == next_block                                                                              // | || [B.1] ENV_BLK5  ||
        { next_block += 1; }                                                                                         // | || [B.1] ENV_BLK6  ||
    }                                                                                                                // | || [B.1] ENV_LPE   ||
    if next_block != 6 { return Err("missing BLOCK 1..5"); }                                                         // | || [B.1] ENV_CHK   ||
    let has_seal = text.contains("@scripture_seal OMNI-SEAL-V2:")                                                    // | || [B.1] ENV_SL1   ||
        || text.contains("@scripture_seal OMNI-SEAL-V1:");                                                           // | || [B.1] ENV_SL1+  ||
    if !has_seal {                                                                                                   // | || [B.1] ENV_SL1B  ||
        return Err("missing Option A @scripture_seal");                                                              // | || [B.1] ENV_SL2   ||
    }                                                                                                                // | || [B.1] ENV_SL3   ||
    Ok((                                                                                                             // | || [B.1] ENV_OK1   ||
        lines,                                                                                                       // | || [B.1] ENV_OK2   ||
        text.contains("data/abi/sentinels/sentinels.tablet"),                                                        // | || [B.1] ENV_OK3   ||
        text.contains("data/abi/registers/registers.tablet"),                                                        // | || [B.1] ENV_OK4   ||
    ))                                                                                                               // | || [B.1] ENV_OK5   ||
}                                                                                                                    // | || [B.1] FN_ENVE   ||
/** Renders the fixed 60-col inner-width (`62` chars/line) Track 0 status card. */                                   // | || [B.1] DOC_CRD   ||
#[must_use]                                                                                                          // | || [B.1] CRD_MU    ||
pub fn format_playtest_card(                                                                                         // | || [B.1] FN_CRD    ||
    sents_ok: bool, regs_ok: bool, schemas_ok: bool,                                                                 // | || [B.1] CRD_P1    ||
    silicon_ok: bool, faults_caught: usize, omni_ok: bool,                                                           // | || [B.1] CRD_P2    ||
) -> String {                                                                                                        // | || [B.1] CRD_R     ||
    let all_ok = sents_ok && regs_ok && schemas_ok && silicon_ok && faults_caught == 10 && omni_ok;                  // | || [B.1] CRD_ALL   ||
    let verdict = if all_ok {                                                                                        // | || [B.1] CRD_V1    ||
        "READY (+1:PROCEED)"                                                                                         // | || [B.1] CRD_VOK   ||
    } else {                                                                                                         // | || [B.1] CRD_VEL   ||
        "FAULT (-1:ROLLBACK)"                                                                                        // | || [B.1] CRD_VNO   ||
    };                                                                                                               // | || [B.1] CRD_VE    ||
    let mut sum = StackBuf::<64>::new();                                                                             // | || [B.1] CRD_SB    ||
    let _ = write!(sum, "13s | 27r | 7id | {faults_caught}/10 traps | 6 omni");                                      // | || [B.1] CRD_SW    ||
    let summary = core::str::from_utf8(&sum.buf[..sum.len]).unwrap_or("");                                           // | || [B.1] CRD_SS    ||
    let rule = "+------------------------------------------------------------+";                                     // | || [B.1] CRD_RL    ||
    let mut out = StackBuf::<640>::new();                                                                            // | || [B.1] CRD_OB    ||
    let _ = writeln!(out, "{rule}");                                                                                 // | || [B.1] CRD_W1    ||
    let _ = writeln!(out, "| {:<58} |", "OMNICODE TRACK 0 PLAYTEST PROVENANCE WITNESS");                             // | || [B.1] CRD_W2    ||
    let _ = writeln!(out, "{rule}");                                                                                 // | || [B.1] CRD_W3    ||
    let _ = writeln!(out, "| Module:   {:<48} |", "omnicode.track0.verify.playtest_abi");                            // | || [B.1] CRD_W4    ||
    let _ = writeln!(out, "| Bridges:  {:<48} |", "TOML <-> .tablet <-> Compiled <-> Silicon/ABI");                  // | || [B.1] CRD_W5    ||
    let _ = writeln!(out, "| Verified: {:<48} |", summary);                                                          // | || [B.1] CRD_W6    ||
    let _ = writeln!(out, "| Verdict:  {:<48} |", verdict);                                                          // | || [B.1] CRD_W7    ||
    let _ = write!(out, "{rule}");                                                                                   // | || [B.1] CRD_W8    ||
    out.into_string()                                                                                                // | || [B.1] CRD_RET   ||
}                                                                                                                    // | || [B.1] FN_CRDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Live DAG, 4 Schemas, 6 Omni Specs & 10-Trap Execution | Z=0 COGS ]--------------------------+ || [B.2] Z=0 BOX   ||
const fn expected_dag_coherent(mask: u32) -> bool {                                                                  // | || [B.2] FN_EDG    ||
    if (mask & BEDROCK_BIT_SCAN) != 0 && (mask & BEDROCK_BIT_SENTINELS) == 0 { return false; }                       // | || [B.2] EDG_1     ||
    if (mask & BEDROCK_BIT_TRIT) != 0 && (mask & BEDROCK_BIT_SENTINELS) == 0 { return false; }                       // | || [B.2] EDG_1T    ||
    if (mask & BEDROCK_BIT_REGISTERS) != 0 {                                                                         // | || [B.2] EDG_2A    ||
        let need = BEDROCK_BIT_SENTINELS | BEDROCK_BIT_TRIT;                                                         // | || [B.2] EDG_2B    ||
        if (mask & need) != need { return false; }                                                                   // | || [B.2] EDG_2C    ||
    }                                                                                                                // | || [B.2] EDG_2     ||
    if (mask & BEDROCK_BIT_SENTINEL_READER) != 0                                                                     // | || [B.2] EDG_3A    ||
        && (mask & (BEDROCK_BIT_SENTINELS | BEDROCK_BIT_SCAN))                                                       // | || [B.2] EDG_3B    ||
            != (BEDROCK_BIT_SENTINELS | BEDROCK_BIT_SCAN)                                                            // | || [B.2] EDG_3C    ||
    { return false; }                                                                                                // | || [B.2] EDG_3D    ||
    if (mask & BEDROCK_BIT_REG_READER) != 0 {                                                                        // | || [B.2] EDG_4A    ||
        let need = BEDROCK_BIT_SENTINELS                                                                             // | || [B.2] EDG_4B    ||
            | BEDROCK_BIT_SCAN | BEDROCK_BIT_TRIT | BEDROCK_BIT_REGISTERS;                                           // | || [B.2] EDG_4C    ||
        if (mask & need) != need { return false; }                                                                   // | || [B.2] EDG_4D1   ||
    }                                                                                                                // | || [B.2] EDG_4D    ||
    true                                                                                                             // | || [B.2] EDG_OK    ||
}                                                                                                                    // | || [B.2] FN_EDGE   ||
fn check_eight_bit_dag() -> Option<usize> {                                                                          // | || [B.2] FN_DAG    ||
    if BEDROCK_ACTIVE_MASK_RUST != 0x3F || !bedrock_mask_is_coherent(BEDROCK_ACTIVE_MASK_RUST) {                     // | || [B.2] DAG_3F    ||
        return None;                                                                                                 // | || [B.2] DAG_1FN   ||
    }                                                                                                                // | || [B.2] DAG_1FE   ||
    let mut coherent = 0usize;                                                                                       // | || [B.2] DAG_COH   ||
    let mut mask = 0u32;                                                                                             // | || [B.2] DAG_M     ||
    while mask <= 0xFF {                                                                                             // | || [B.2] DAG_LP    ||
        let got = bedrock_mask_is_coherent(mask);                                                                    // | || [B.2] DAG_GOT   ||
        if got != expected_dag_coherent(mask) { return None; }                                                       // | || [B.2] DAG_EQ    ||
        if got { coherent += 1; }                                                                                    // | || [B.2] DAG_INC   ||
        mask += 1;                                                                                                   // | || [B.2] DAG_NX    ||
    }                                                                                                                // | || [B.2] DAG_LPE   ||
    Some(coherent)                                                                                                   // | || [B.2] DAG_RET   ||
}                                                                                                                    // | || [B.2] FN_DAGE   ||
fn verify_seven_schemas(base: &Path) -> Result<bool, String> {                                                       // | || [B.2] FN_SCH    ||
    let mut ok = true;                                                                                               // | || [B.2] SCH_OK    ||
    for (toml_rel, tablet_rel) in PLAYTEST_SCHEMA_PAIRS {                                                            // | || [B.2] SCH_LP    ||
        let raw_toml = read_rel(base, toml_rel)?;                                                                    // | || [B.2] SCH_TM    ||
        let raw_tab = read_rel(base, tablet_rel)?;                                                                   // | || [B.2] SCH_TB    ||
        let tid = parse_toml_identity(&raw_toml).map_err(|_| "bad toml schema".to_owned())?;                         // | || [B.2] SCH_TID   ||
        let bid = parse_tablet_identity(&raw_tab).map_err(|_| "bad tablet schema".to_owned())?;                      // | || [B.2] SCH_BID   ||
        let matched = tid.same_contract(&bid);                                                                       // | || [B.2] SCH_EQ    ||
        ok &= matched;                                                                                               // | || [B.2] SCH_AND   ||
        println!("  [{}] {} | v={} | {} <-> {}",                                                                     // | || [B.2] SCH_PR1   ||
            if matched { "OK" } else { "DIFF" }, tid.id.as_str(),                                                    // | || [B.2] SCH_PR2A  ||
            tid.version.as_str(), toml_rel, tablet_rel);                                                             // | || [B.2] SCH_PR2B  ||
    }                                                                                                                // | || [B.2] SCH_LPE   ||
    Ok(ok)                                                                                                           // | || [B.2] SCH_RET   ||
}                                                                                                                    // | || [B.2] FN_SCHE   ||
fn verify_generic_fallback(base: &Path) -> Result<bool, String> {                                                    // | || [B.2] FN_GFB    ||
    let mut ok = true;                                                                                               // | || [B.2] GFB_OK    ||
    for &(toml_rel, tablet_rel) in &PLAYTEST_SCHEMA_PAIRS[2..] {                                                     // | || [B.2] GFB_LP    ||
        let raw_toml = read_rel(base, toml_rel)?;                                                                    // | || [B.2] GFB_TM    ||
        let raw_tab = read_rel(base, tablet_rel)?;                                                                   // | || [B.2] GFB_TB    ||
        if toml_rel.ends_with("trit.toml") || toml_rel.ends_with("asm_codes.toml") {                                 // | || [B.2] GFB_SPC   ||
            let declined = parse_sentinels_toml_with_trace(&raw_toml).is_err()                                       // | || [B.2] GFB_D1    ||
                && parse_registers_toml_with_trace(&raw_toml).is_err()                                               // | || [B.2] GFB_D2    ||
                && parse_sentinels_tablet_with_trace(&raw_tab).is_err()                                              // | || [B.2] GFB_D3    ||
                && parse_registers_tablet_with_trace(&raw_tab).is_err();                                             // | || [B.2] GFB_D4    ||
            ok &= declined;                                                                                          // | || [B.2] GFB_D5    ||
        }                                                                                                            // | || [B.2] GFB_ESPC  ||
        let fmt_ok = detect_document_format(&raw_toml) == SourceFormat::Toml                                         // | || [B.2] GFB_DF1   ||
            && detect_document_format(&raw_tab) == SourceFormat::Tablet;                                             // | || [B.2] GFB_DF2   ||
        let tm_doc = parse_any_document(&raw_toml).map_err(|_| "fallback toml failed".to_owned())?;                  // | || [B.2] GFB_PTM   ||
        let tb_doc = parse_any_document(&raw_tab).map_err(|_| "fallback tablet failed".to_owned())?;                 // | || [B.2] GFB_PTB   ||
        let id_ok = match (&tm_doc.identity, &tb_doc.identity) {                                                     // | || [B.2] GFB_ID1   ||
            (Some(a), Some(b)) => a.same_contract(b),                                                                // | || [B.2] GFB_ID2   ||
            _ => false,                                                                                              // | || [B.2] GFB_ID3   ||
        };                                                                                                           // | || [B.2] GFB_EID   ||
        let key_ok = match (                                                                                         // | || [B.2] GFB_KY1   ||
            tm_doc.find_key(Some("schema"), "id"),                                                                   // | || [B.2] GFB_KY2   ||
            tb_doc.find_key(Some("ROOM 2.1"), "id"),                                                                 // | || [B.2] GFB_KY3   ||
        ) {                                                                                                          // | || [B.2] GFB_KY4   ||
            (Some(k1), Some(k2)) => k1.value.as_str() == k2.value.as_str(),                                          // | || [B.2] GFB_KY5   ||
            _ => false,                                                                                              // | || [B.2] GFB_KY6   ||
        };                                                                                                           // | || [B.2] GFB_EKY   ||
        let extra_ok = if toml_rel.ends_with("asm_codes.toml") {                                                     // | || [B.2] GFB_EX1   ||
            tm_doc                                                                                                   // | || [B.2] GFB_EX2   ||
                .find_key(Some("opening.policy"), "consumed_by_prelude")                                             // | || [B.2] GFB_EX3   ||
                .is_some_and(|r| r.value.as_str() == "false")                                                        // | || [B.2] GFB_EX4   ||
        } else if toml_rel.ends_with("trit.toml") {                                                                  // | || [B.2] GFB_EX5   ||
            let mut streamed = 0u32;                                                                                 // | || [B.2] GFB_EX6   ||
            let st_doc = parse_any_document_with_visitor(&raw_toml, |_| {                                            // | || [B.2] GFB_EX7   ||
                streamed += 1;                                                                                       // | || [B.2] GFB_EX8   ||
                true                                                                                                 // | || [B.2] GFB_EX9   ||
            })                                                                                                       // | || [B.2] GFB_EX10  ||
            .map_err(|_| "fallback stream failed".to_owned())?;                                                      // | || [B.2] GFB_EX11  ||
            streamed == st_doc.total_records_seen && streamed > 32                                                   // | || [B.2] GFB_EX12  ||
        } else {                                                                                                     // | || [B.2] GFB_EX13  ||
            true                                                                                                     // | || [B.2] GFB_EX14  ||
        };                                                                                                           // | || [B.2] GFB_EEX   ||
        let pair_ok = fmt_ok && id_ok && key_ok && extra_ok;                                                         // | || [B.2] GFB_POK   ||
        ok &= pair_ok;                                                                                               // | || [B.2] GFB_AND   ||
        println!(                                                                                                    // | || [B.2] GFB_PR1   ||
            "  [{}] fallback seen=({}, {}) rec=({}, {}) | {} <-> {}",                                                // | || [B.2] GFB_PR2   ||
            if pair_ok { "OK" } else { "DIFF" },                                                                     // | || [B.2] GFB_PR3   ||
            tm_doc.total_records_seen, tb_doc.total_records_seen,                                                    // | || [B.2] GFB_PR4   ||
            tm_doc.record_count, tb_doc.record_count,                                                                // | || [B.2] GFB_PR5   ||
            toml_rel, tablet_rel                                                                                     // | || [B.2] GFB_PR6   ||
        );                                                                                                           // | || [B.2] GFB_PRE   ||
    }                                                                                                                // | || [B.2] GFB_ELP   ||
    Ok(ok)                                                                                                           // | || [B.2] GFB_RET   ||
}                                                                                                                    // | || [B.2] FN_GFBE   ||
fn verify_all_omni_envelopes(base: &Path) -> Result<bool, String> {                                                  // | || [B.2] FN_OMN    ||
    let mut reader_pair_ok = true;                                                                                   // | || [B.2] OMN_RD    ||
    for rel in PLAYTEST_OMNI_FILES {                                                                                 // | || [B.2] OMN_LP    ||
        let raw = read_rel(base, rel)?;                                                                              // | || [B.2] OMN_RAW   ||
        let (lines, has_s, has_r) = check_five_block_envelope(&raw).map_err(str::to_owned)?;                         // | || [B.2] OMN_CHK   ||
        if rel == "bedrock/omni/tablet_reader/tablet_reader.tape" { reader_pair_ok &= has_s; }                       // | || [B.2] OMN_TP    ||
        if rel == "bedrock/omni/tablet_reader/tablet_reader.omni" { reader_pair_ok &= has_r; }                       // | || [B.2] OMN_OM    ||
        println!("  {rel:<34} : {lines} lines | Option A 143-col OK");                                               // | || [B.2] OMN_PR    ||
    }                                                                                                                // | || [B.2] OMN_LPE   ||
    Ok(reader_pair_ok)                                                                                               // | || [B.2] OMN_RET   ||
}                                                                                                                    // | || [B.2] FN_OMNE   ||
fn read_rel(base: &Path, rel: &str) -> Result<Vec<u8>, String> {                                                     // | || [B.2] FN_RD     ||
    let p = base.join(rel);                                                                                          // | || [B.2] RD_P      ||
    fs::read(&p).map_err(|_| {                                                                                       // | || [B.2] RD_F      ||
        let mut msg = StackBuf::<192>::new();                                                                        // | || [B.2] RD_MSG    ||
        let _ = write!(msg, "failed to read {}", p.display());                                                       // | || [B.2] RD_W      ||
        msg.into_string()                                                                                            // | || [B.2] RD_RET    ||
    })                                                                                                               // | || [B.2] RD_FE     ||
}                                                                                                                    // | || [B.2] FN_RDE    ||
fn run_live_playtest(base: &Path) -> Result<(), String> {                                                            // | || [B.2] FN_RUN    ||
    let s_tab_raw = read_rel(base, "data/abi/sentinels/sentinels.tablet")?;                                          // | || [B.2] RUN_F1    ||
    let s_toml_raw = read_rel(base, "data/abi/sentinels/sentinels.toml")?;                                           // | || [B.2] RUN_F2    ||
    let r_tab_raw = read_rel(base, "data/abi/registers/registers.tablet")?;                                          // | || [B.2] RUN_F3    ||
    let r_toml_raw = read_rel(base, "data/abi/registers/registers.toml")?;                                           // | || [B.2] RUN_F4    ||
    let (s_tab, s_tab_tr) = parse_sentinels_tablet_with_trace(&s_tab_raw)                                            // | || [B.2] RUN_P1A   ||
        .map_err(|_| "bad s.tab".to_owned())?;                                                                       // | || [B.2] RUN_P1B   ||
    let (s_toml, s_toml_tr) = parse_sentinels_toml_with_trace(&s_toml_raw)                                           // | || [B.2] RUN_P2A   ||
        .map_err(|_| "bad s.toml".to_owned())?;                                                                      // | || [B.2] RUN_P2B   ||
    let (r_tab, r_tab_tr) = parse_registers_tablet_with_trace(&r_tab_raw)                                            // | || [B.2] RUN_P3A   ||
        .map_err(|_| "bad r.tab".to_owned())?;                                                                       // | || [B.2] RUN_P3B   ||
    let (r_toml, r_toml_tr) = parse_registers_toml_with_trace(&r_toml_raw)                                           // | || [B.2] RUN_P4A   ||
        .map_err(|_| "bad r.toml".to_owned())?;                                                                      // | || [B.2] RUN_P4B   ||
    let (s_comp, r_comp) = (SentinelTable::canonical(), RegisterTable::canonical());                                 // | || [B.2] RUN_CM    ||
    let sents_ok = s_tab == s_comp && s_toml == s_comp && s_tab == s_toml                                            // | || [B.2] RUN_SOK1  ||
        && check_sentinel_resonance(&s_tab);                                                                         // | || [B.2] RUN_SOK2  ||
    let regs_ok = r_tab == r_comp && r_toml == r_comp && r_tab == r_toml;                                            // | || [B.2] RUN_ROK   ||
    let silicon_ok = check_silicon_resonance();                                                                      // | || [B.2] RUN_SIL   ||
    let scan_ok = check_scan_resonance();                                                                            // | || [B.2] RUN_SCN   ||
    let dag_coh = check_eight_bit_dag().unwrap_or(0);                                                                // | || [B.2] RUN_DAG   ||
    let audit_ok = bedrock_self_audit().is_ok();                                                                     // | || [B.2] RUN_AUD   ||
    let ch_audit_ok = chassis_self_audit().is_ok();                                                                  // | || [B.2] RUN_CAUD  ||
    let ch = probe_chassis();                                                                                        // | || [B.2] RUN_CH    ||
    println!("=== TRACK 0 LIVE PLAYTEST & PROVENANCE WITNESS ===");                                                  // | || [B.2] PR_HDR    ||
    println!("Root: {}", base.display());                                                                            // | || [B.2] PR_RT     ||
    println!("  sentinels.tablet : {} B ({} lines) | R2.2 @ {}",                                                     // | || [B.2] PR_ST1    ||
        s_tab_raw.len(), s_tab_tr.lines_scanned, fmt_origin(&s_tab_tr.header_origin));                               // | || [B.2] PR_ST2    ||
    println!("  sentinels.toml   : {} B ({} lines) | [tryte5] @ {}",                                                 // | || [B.2] PR_SM1    ||
        s_toml_raw.len(), s_toml_tr.lines_scanned, fmt_origin(&s_toml_tr.header_origin));                            // | || [B.2] PR_SM2    ||
    println!("  registers.tablet : {} B ({} lines) | R2.2 @ {}",                                                     // | || [B.2] PR_RT1    ||
        r_tab_raw.len(), r_tab_tr.lines_scanned, fmt_origin(&r_tab_tr.header_origin));                               // | || [B.2] PR_RT2    ||
    println!("  registers.toml   : {} B ({} lines) | [layout] @ {}",                                                 // | || [B.2] PR_RM1    ||
        r_toml_raw.len(), r_toml_tr.lines_scanned, fmt_origin(&r_toml_tr.header_origin));                            // | || [B.2] PR_RM2    ||
    println!("\n[0] HOST CHASSIS, SILICON-CELL RESONANCE & 8-BIT LIMB DAG:");                                        // | || [B.2] PR_S0     ||
    println!("  Arch={} | Plat={} | Ptr={}b | View=[{}, {}, {}, {}]",                                                // | || [B.2] PR_S01    ||
        arch_name(ch.arch_id), plat_name(ch.plat_id), ch.ptr_bits,                                                   // | || [B.2] PR_S02    ||
        ch.view_cols_min, select_view_cols(105), select_view_cols(121), ch.view_cols_max);                           // | || [B.2] PR_S03    ||
    println!(                                                                                                        // | || [B.2] PR_CHS1   ||
        "  ChassisRev={} | ChassisAudit={} | Status={} | ModID={}",                                                  // | || [B.2] PR_CHS2   ||
        CHASSIS_INTERFACE_REV,                                                                                       // | || [B.2] PR_CHS3   ||
        if ch_audit_ok { "OK" } else { "ERR" },                                                                      // | || [B.2] PR_CHS4   ||
        chassis_status(),                                                                                            // | || [B.2] PR_CHS5   ||
        CHASSIS_MODULE_ID,                                                                                           // | || [B.2] PR_CHS6   ||
    );                                                                                                               // | || [B.2] PR_CHSE   ||
    println!("  CacheLine(-1/0/+1/NULL): 32B={} 64B={} 128B={} 48B=0x{:02X} | 6T={}",                                // | || [B.2] PR_S04    ||
        classify_cacheline(32), classify_cacheline(64), classify_cacheline(128),                                     // | || [B.2] PR_S05    ||
        classify_cacheline(48), REGBANK_SRAM_6T_TRANSISTORS);                                                        // | || [B.2] PR_S06    ||
    println!("  SIMD(8/16/32/64/24)={}/{}/{}/{}/0x{:02X} | Slab=288/576/1152 ({}) | Stride={}/{}",                   // | || [B.2] PR_S07    ||
        classify_simd(8), classify_simd(16), classify_simd(32),                                                      // | || [B.2] PR_S08A   ||
        classify_simd(64), classify_simd(24),                                                                        // | || [B.2] PR_S08B   ||
        vault_slab_bytes(64), regbank_stride_bytes(32), regbank_stride_bytes(64));                                   // | || [B.2] PR_S09    ||
    println!("  LimbDAG(0x00..0xFF): coherent={dag_coh}/256 | active=0x{:02X} | audit={}",                           // | || [B.2] PR_S0D1   ||
        BEDROCK_ACTIVE_MASK_RUST, if audit_ok { "OK" } else { "ERR" });                                              // | || [B.2] PR_S0D2   ||
    println!("  ScanHub(0x00..0x07): leaves={SCAN_SUBMODULE_COUNT} | status={} | res={}",                            // | || [B.2] PR_S0SC1  ||
        scan_status(), if scan_ok { "OK" } else { "ERR" });                                                          // | || [B.2] PR_S0SC2  ||
    println!("\n[1] SENTINELS TRIANGLE (243..255 | 13 SLOTS):");                                                     // | || [B.2] PR_S1     ||
    println!("  DEC | HEX  | SYMBOL             | T4          | TABLET               | TOML");                       // | || [B.2] PR_S1H    ||
    for i in 0..s_tab.entries.len() {                                                                                // | || [B.2] PR_S1L    ||
        let e = &s_tab.entries[i];                                                                                   // | || [B.2] PR_S1E    ||
        let eq = s_tab.entries[i] == s_toml.entries[i] && s_tab.entries[i] == s_comp.entries[i];                     // | || [B.2] PR_S1Q    ||
        println!("  {:>3} | 0x{:02X} | {:<18} | {:<11} | {:<20} | {} [{}]",                                          // | || [B.2] PR_S1P    ||
            e.byte_dec, e.byte_dec, e.symbol.as_str(), e.t4_state.as_token(),                                        // | || [B.2] PR_S1A    ||
            fmt_origin(&s_tab_tr.entry_origins[i]), fmt_origin(&s_toml_tr.entry_origins[i]),                         // | || [B.2] PR_S1B    ||
            if eq { "OK" } else { "DIFF" });                                                                         // | || [B.2] PR_S1C    ||
    }                                                                                                                // | || [B.2] PR_S1LE   ||
    println!("  Bands=4+1+7+1=13 | O(1) dispatch=13/13 | 0xFF=NULL:HALT(rec=false)");                                // | || [B.2] PR_S1BND  ||
    println!("\n[2] REGISTERS TRIANGLE (-13..0..+13 | 27 SLOTS | 208B RegBank):");                                   // | || [B.2] PR_S2     ||
    println!("  IDX | TRI | NAME     | OFF | X86_64     | TABLET               | TOML");                             // | || [B.2] PR_S2H    ||
    for i in 0..r_tab.entries.len() {                                                                                // | || [B.2] PR_S2L    ||
        let e = &r_tab.entries[i];                                                                                   // | || [B.2] PR_S2E    ||
        let tri = core::str::from_utf8(&e.tribble).unwrap_or("???");                                                 // | || [B.2] PR_S2T    ||
        let eq = r_tab.entries[i] == r_toml.entries[i] && r_tab.entries[i] == r_comp.entries[i];                     // | || [B.2] PR_S2Q    ||
        println!("  {:>+3} | {} | {:<8} | {:>3} | {:<10} | {:<20} | {} [{}]",                                        // | || [B.2] PR_S2P    ||
            e.index, tri, e.name.as_str(), e.storage_offset_bytes, e.x86_64.as_str(),                                // | || [B.2] PR_S2A    ||
            fmt_origin(&r_tab_tr.entry_origins[i]), fmt_origin(&r_toml_tr.entry_origins[i]),                         // | || [B.2] PR_S2B    ||
            if eq { "OK" } else { "DIFF" });                                                                         // | || [B.2] PR_S2C    ||
    }                                                                                                                // | || [B.2] PR_S2LE   ||
    println!("\n[3] SEVEN-SCHEMA DATA IDENTITY PARITY (.toml <-> .tablet):");                                        // | || [B.2] PR_S3     ||
    let schemas_ok = verify_seven_schemas(base)?;                                                                    // | || [B.2] RUN_SCH   ||
    println!("\n[3B] GENERIC FALLBACK READER (readers::tablet) PARITY:");                                            // | || [B.2] PR_S3B0   ||
    let fallback_ok = verify_generic_fallback(base)?;                                                                // | || [B.2] RUN_GFB   ||
    println!("\n[4] LIVE REGBANK (208B / 256B ALIGNED) & 10 FAULT-INVERSION PROBES:");                               // | || [B.2] PR_S4     ||
    let (mut bank, mut aligned) = (RegBank::zeroed(), AlignedRegBank::zeroed());                                     // | || [B.2] RUN_BK    ||
    let aligned_mod64 = (core::ptr::from_ref(&aligned) as usize) % 64;                                               // | || [B.2] RUN_M64   ||
    bank.write(0, 0xBAD0_0000).map_err(|_| "z0 write failed".to_owned())?;                                           // | || [B.2] RUN_W0    ||
    let z0 = bank.read(0).map_err(|_| "z0 read failed".to_owned())?;                                                 // | || [B.2] RUN_R0    ||
    bank.write(4, 0xCAFE_BABE).map_err(|_| "it write failed".to_owned())?;                                           // | || [B.2] RUN_W4    ||
    aligned.write(4, 0xCAFE_BABE).map_err(|_| "aligned write failed".to_owned())?;                                   // | || [B.2] RUN_WA    ||
    let (it_val, al_val) = (                                                                                         // | || [B.2] RUN_R4A   ||
        bank.read(4).map_err(|_| "it read failed".to_owned())?,                                                      // | || [B.2] RUN_R4B   ||
        aligned.read(4).map_err(|_| "aligned read failed".to_owned())?,                                              // | || [B.2] RUN_R4C   ||
    );                                                                                                               // | || [B.2] RUN_R4D   ||
    let oob = bank.read(-14);                                                                                        // | || [B.2] RUN_OOB   ||
    println!("  RegBank={}B Aligned={}B(align={},ptr%64={aligned_mod64})",                                           // | || [B.2] PR_S3B1   ||
        core::mem::size_of::<RegBank>(), core::mem::size_of::<AlignedRegBank>(),                                     // | || [B.2] PR_S3C    ||
        core::mem::align_of::<AlignedRegBank>());                                                                    // | || [B.2] PR_S3D    ||
    println!("  Live Z0={z0} it(+4)=0x{it_val:X}/0x{al_val:X} @-14={oob:?}");                                        // | || [B.2] PR_S3B2   ||
    let sym = (1i8..=13).filter(|&k| negate_tribble(r_tab.entries[k as usize].tribble)                               // | || [B.2] RUN_SYM1  ||
        == r_tab.entries[(13 + k) as usize].tribble).count();                                                        // | || [B.2] RUN_SYM2  ||
    println!("  Tribble negation symmetry pairs verified: {sym}/13 (64B lines={})",                                  // | || [B.2] PR_SYM    ||
        RegBank::cacheline_count(64));                                                                               // | || [B.2] PR_SYM2   ||
    let faults_caught = run_fault_probes(&s_tab_raw, &s_toml_raw, &r_tab_raw, &r_toml_raw)?;                         // | || [B.2] RUN_FLT   ||
    println!("\n[5] PAIRED .TAPE / .OMNI OBJECT ENVELOPES (ALL 6 BEDROCK/OMNI FILES):");                             // | || [B.2] PR_S5     ||
    let omni_ok = verify_all_omni_envelopes(base)?;                                                                  // | || [B.2] RUN_OMN   ||
    let bank_ok = aligned_mod64 == 0 && z0 == 0                                                                      // | || [B.2] RUN_BOK1  ||
        && it_val == 0xCAFE_BABE && al_val == 0xCAFE_BABE && oob.is_err();                                           // | || [B.2] RUN_BOK2  ||
    let card = format_playtest_card(                                                                                 // | || [B.2] PR_CRD1   ||
        sents_ok, regs_ok, schemas_ok, silicon_ok, faults_caught, omni_ok,                                           // | || [B.2] PR_CRD2   ||
    );                                                                                                               // | || [B.2] PR_CRD3   ||
    println!("\n{card}");                                                                                            // | || [B.2] PR_CRD4   ||
    if dag_coh == 48 && audit_ok && ch_audit_ok && sents_ok && regs_ok && schemas_ok                                 // | || [B.2] RUN_WIN1  ||
        && fallback_ok && silicon_ok && scan_ok && bank_ok && faults_caught == 10 && omni_ok                         // | || [B.2] RUN_WIN2  ||
    {                                                                                                                // | || [B.2] RUN_WIN3  ||
        println!("TRACK0_PLAYTEST checked=10 parity=exact VERDICT: +1:PROCEED");                                     // | || [B.2] PR_WIN    ||
        Ok(())                                                                                                       // | || [B.2] RUN_OK    ||
    } else {                                                                                                         // | || [B.2] RUN_EL    ||
        Err("playtest invariant failure".to_owned())                                                                 // | || [B.2] RUN_NO    ||
    }                                                                                                                // | || [B.2] RUN_ELE   ||
}                                                                                                                    // | || [B.2] FN_RUNE   ||
fn run_fault_probes(                                                                                                 // | || [B.2] FN_FP1    ||
    s_tab: &[u8], s_toml: &[u8], r_tab: &[u8], r_toml: &[u8],                                                        // | || [B.2] FN_FP2    ||
) -> Result<usize, String> {                                                                                         // | || [B.2] FN_FP3    ||
    let mut caught = 0usize;                                                                                         // | || [B.2] FP_CNT    ||
    let mut shebang = b"#!/bin/sh\n".to_vec();                                                                       // | || [B.2] FP_T1A    ||
    shebang.extend_from_slice(s_tab);                                                                                // | || [B.2] FP_T1B    ||
    if let Err(err) = parse_sentinels_tablet_with_trace(&shebang) {                                                  // | || [B.2] FP_T1C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T1D    ||
        println!("  Trap 1 (shebang W^X)   : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T1P    ||
    }                                                                                                                // | || [B.2] FP_T1E    ||
    let mut short_s = s_tab.to_vec();                                                                                // | || [B.2] FP_T2A    ||
    short_s.remove(40);                                                                                              // | || [B.2] FP_T2B    ||
    if let Err(err) = parse_sentinels_tablet_with_trace(&short_s) {                                                  // | || [B.2] FP_T2C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T2D    ||
        println!("  Trap 2 (142-col wall)  : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T2P    ||
    }                                                                                                                // | || [B.2] FP_T2E    ||
    let s_txt = core::str::from_utf8(s_tab).map_err(|_| "bad utf8 s_tab".to_owned())?;                               // | || [B.2] FP_T3A    ||
    let bad_pil = s_txt.replacen("|| [Z:+1] METADATA ||", "|X [Z:+1] METADATA ||", 1);                               // | || [B.2] FP_T3B    ||
    if let Err(err) = parse_sentinels_tablet_with_trace(bad_pil.as_bytes()) {                                        // | || [B.2] FP_T3C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T3D    ||
        println!("  Trap 3 (pillar shift)  : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T3P    ||
    }                                                                                                                // | || [B.2] FP_T3E    ||
    let s_t_txt = core::str::from_utf8(s_toml).map_err(|_| "bad utf8 s_toml".to_owned())?;                           // | || [B.2] FP_T4A    ||
    let bad_hex = s_t_txt.replacen("byte_hex = \"0xF8\"", "byte_hex = \"0xFF\"", 1);                                 // | || [B.2] FP_T4B    ||
    if let Err(err) = parse_sentinels_toml_with_trace(bad_hex.as_bytes()) {                                          // | || [B.2] FP_T4C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T4D    ||
        println!("  Trap 4 (hex mismatch)  : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T4P    ||
    }                                                                                                                // | || [B.2] FP_T4E    ||
    let mut short_r = r_tab.to_vec();                                                                                // | || [B.2] FP_T5A    ||
    short_r.remove(40);                                                                                              // | || [B.2] FP_T5B    ||
    if let Err(err) = parse_registers_tablet_with_trace(&short_r) {                                                  // | || [B.2] FP_T5C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T5D    ||
        println!("  Trap 5 (reg 142 wall)  : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T5P    ||
    }                                                                                                                // | || [B.2] FP_T5E    ||
    let r_t_txt = core::str::from_utf8(r_toml).map_err(|_| "bad utf8 r_toml".to_owned())?;                           // | || [B.2] FP_T6A    ||
    let bad_off = r_t_txt.replacen("storage_offset_bytes = 0", "storage_offset_bytes = 999", 1);                     // | || [B.2] FP_T6B    ||
    if let Err(err) = parse_registers_toml_with_trace(bad_off.as_bytes()) {                                          // | || [B.2] FP_T6C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T6D    ||
        println!("  Trap 6 (reg off parity): {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T6P    ||
    }                                                                                                                // | || [B.2] FP_T6E    ||
    if let Err(err) = validate_ascii(&[0xFF]) {                                                                      // | || [B.2] FP_T7C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T7D    ||
        println!("  Trap 7 (NonAscii 0xFF): {err:?} -> 0x{:02X}", err.trap_sentinel());                              // | || [B.2] FP_T7P    ||
    }                                                                                                                // | || [B.2] FP_T7E    ||
    if let Err(err) = parse_u8_hex("0xZZ", 1) {                                                                      // | || [B.2] FP_T8C    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T8D    ||
        println!("  Trap 8 (InvalidHex)    : {err:?} -> 0x{:02X}", err.trap_sentinel());                             // | || [B.2] FP_T8P    ||
    }                                                                                                                // | || [B.2] FP_T8E    ||
    if classify_cacheline(48) == TIER_NULL                                                                           // | || [B.2] FP_T9A    ||
        && vault_slab_bytes(48) == 0                                                                                 // | || [B.2] FP_T9B    ||
        && regbank_stride_bytes(96) == 0                                                                             // | || [B.2] FP_T9C    ||
    {                                                                                                                // | || [B.2] FP_T9D    ||
        caught += 1;                                                                                                 // | || [B.2] FP_T9INC  ||
        println!(                                                                                                    // | || [B.2] FP_T9P1   ||
            "  Trap 9 (chassis 48B)   : TIER_NULL / slab=0 -> 0x{:02X}",                                             // | || [B.2] FP_T9P2   ||
            TIER_NULL,                                                                                               // | || [B.2] FP_T9P3   ||
        );                                                                                                           // | || [B.2] FP_T9P4   ||
    }                                                                                                                // | || [B.2] FP_T9E    ||
    if classify_simd(24) == TIER_NULL                                                                                // | || [B.2] FP_T10A   ||
        && select_view_cols(0) == VIEW_COLS_RESCUE                                                                   // | || [B.2] FP_T10B   ||
        && select_view_cols(999) == VIEW_COLS_SOVEREIGN                                                              // | || [B.2] FP_T10C   ||
    {                                                                                                                // | || [B.2] FP_T10D   ||
        caught += 1;                                                                                                 // | || [B.2] FP_T10INC ||
        println!(                                                                                                    // | || [B.2] FP_T10P1  ||
            "  Trap 10 (chassis SIMD) : TIER_NULL / clamp=[80..143] -> 0x{:02X}",                                    // | || [B.2] FP_T10P2  ||
            TIER_NULL,                                                                                               // | || [B.2] FP_T10P3  ||
        );                                                                                                           // | || [B.2] FP_T10P4  ||
    }                                                                                                                // | || [B.2] FP_T10E   ||
    Ok(caught)                                                                                                       // | || [B.2] FP_OK     ||
}                                                                                                                    // | || [B.2] FN_FPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Turns quiet tests into an open hardware + table report with 10 caught fault probes.    : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Drives zero-heap parsers from hosted CLI without intermediate allocs.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_leak=true                                                : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Playtest Card Static Pins, Self-Audit & 4-Section Tests                           || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 6 Static Pins | [A.2] Self-Audit | [A.3] Triad & Tests | [A.4] Emergence           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Checks the 62-col summary card, line-citation formatter, and view bounds before CLI run.          | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks 6 const asserts; Validation runs playtest_self_audit() + 4-section tests.       | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=check_silicon | Throw=Err(String) | Tripwire=card!=62/10 traps/const pins (+1/0/-1/NULL T4) | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=6|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|no_leak=true                                                                 | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time ChassisProbe, AlignedRegBank, Silicon & Sentinel Pins | Z=0 PINS ]---------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(core::mem::size_of::<ChassisProbe>() == 12);                                                   // | || [A.1] PIN_CP    ||
const _: () = assert!(core::mem::size_of::<AlignedRegBank>() == 256);                                                // | || [A.1] PIN_ABK   ||
const _: () = assert!(REGBANK_SRAM_6T_TRANSISTORS == 9984);                                                          // | || [A.1] PIN_6T    ||
const _: () = assert!(SENTINEL_COUNT == 13);                                                                         // | || [A.1] PIN_S13   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_SB1   ||
    (BAND_T4_COUNT + BAND_ESCAPE_COUNT                                                                               // | || [A.1] PIN_SB2   ||
        + BAND_TRAPS_COUNT + BAND_NULL_COUNT) as usize == SENTINEL_COUNT                                             // | || [A.1] PIN_SB3   ||
);                                                                                                                   // | || [A.1] PIN_SB4   ||
const _: () = assert!(bedrock_mask_is_coherent(BEDROCK_ACTIVE_MASK_RUST));                                           // | || [A.1] PIN_DAG   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory Playtest Self-Audit Probe | Z=0 AUDIT ]--------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies status card geometry (`62` chars per line), viewports, and origin formatters. */                        // | || [A.2] DOC_SA    ||
pub fn playtest_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    let card = format_playtest_card(true, true, true, true, 10, true);                                               // | || [A.2] SA_C1     ||
    if !card.lines().all(|l| l.len() == 62) { return Err("playtest self-audit: card width != 62"); }                 // | || [A.2] SA_C1W    ||
    if !card.contains("READY (+1:PROCEED)") { return Err("playtest self-audit: READY missing"); }                    // | || [A.2] SA_C1R    ||
    if check_eight_bit_dag() != Some(48) { return Err("playtest self-audit: DAG != 48"); }                           // | || [A.2] SA_DAG    ||
    let zone = omnicode_track0::scan::SourceZone::TabletInnerAndGutter;                                              // | || [A.2] SA_ZN     ||
    let orig = SourceOrigin::tablet_row(zone, 3, 3, 1, 69);                                                          // | || [A.2] SA_ORG    ||
    if fmt_origin(&orig) != "B3/R3.1:L69 [inner+gutter]" {                                                           // | || [A.2] SA_ORGC1  ||
        return Err("playtest self-audit: origin format drifted");                                                    // | || [A.2] SA_ORGC2  ||
    }                                                                                                                // | || [A.2] SA_ORGC3  ||
    if !check_silicon_resonance() { return Err("playtest self-audit: silicon bounds drifted"); }                     // | || [A.2] SA_SIL    ||
    if !check_scan_resonance() { return Err("playtest self-audit: scan hub drifted"); }                              // | || [A.2] SA_SCN    ||
    if !check_trit_resonance() { return Err("playtest self-audit: trit hub drifted"); }                              // | || [A.2] SA_TRT    ||
    if !check_sentinel_resonance(&SentinelTable::canonical()) {                                                      // | || [A.2] SA_SN1    ||
        return Err("playtest self-audit: sentinel dispatch drifted");                                                // | || [A.2] SA_SN2    ||
    }                                                                                                                // | || [A.2] SA_SN3    ||
    if BEDROCK_MODULE_ID != "omnicode.track0.bedrock" {                                                              // | || [A.2] SA_ID1    ||
        return Err("playtest self-audit: bedrock ID drifted");                                                       // | || [A.2] SA_ID2    ||
    }                                                                                                                // | || [A.2] SA_ID3    ||
    bedrock_self_audit()                                                                                             // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: [TRIAD] Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]---------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    use omnicode_track0::registers::RegError;                                                                        // | || [A.3] USE_RE    ||
    use omnicode_track0::scan::ScanError;                                                                            // | || [A.3] USE_SE    ||
    // Section 1: Always Pass (Nominal Formatting, Silicon Resonance, DAG & Trap Codes)                              // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_playtest_sec1_always_pass_formatters() {                                                                 // | || [A.3] T1_FN     ||
        let toml_orig = SourceOrigin::toml_span(120, 129);                                                           // | || [A.3] T1_O1     ||
        assert_eq!(fmt_origin(&toml_orig), "L120..L129 [section]");                                                  // | || [A.3] T1_A1     ||
        assert_eq!(RegError::OutOfBounds(-14), RegError::OutOfBounds(-14));                                          // | || [A.3] T1_A2     ||
        assert_eq!(ScanError::ParityMismatch.trap_sentinel(), 0xFB);                                                 // | || [A.3] T1_A3     ||
        assert_eq!(check_eight_bit_dag(), Some(48));                                                                 // | || [A.3] T1_A4B    ||
        assert_eq!(BEDROCK_MODULE_ID, "omnicode.track0.bedrock");                                                    // | || [A.3] T1_A4C    ||
        assert!(check_silicon_resonance());                                                                          // | || [A.3] T1_A4     ||
        assert!(check_scan_resonance());                                                                             // | || [A.3] T1_A4S    ||
        assert!(check_trit_resonance());                                                                             // | || [A.3] T1_A4T    ||
        assert!(check_sentinel_resonance(&SentinelTable::canonical()));                                              // | || [A.3] T1_A5     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Fault Inversion on Bad Cards & Non-143 Option A Envelopes)                             // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_playtest_sec2_never_fail_card_fault_and_bad_envelope() {                                                 // | || [A.3] T2_FN     ||
        let bad_card = format_playtest_card(false, true, true, true, 9, false);                                      // | || [A.3] T2_C      ||
        assert!(bad_card.contains("FAULT (-1:ROLLBACK)"));                                                           // | || [A.3] T2_A1     ||
        assert!(bad_card.lines().all(|l| l.len() == 62));                                                            // | || [A.3] T2_A2     ||
        assert!(check_five_block_envelope(b"incomplete").is_err());                                                  // | || [A.3] T2_A3     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Uniform 60-Col Card Geometry & 10/10 Trap Verdict)                                     // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_playtest_sec3_invariants_card_width_62() {                                                               // | || [A.3] T3_FN     ||
        let card = format_playtest_card(true, true, true, true, 10, true);                                           // | || [A.3] T3_C      ||
        assert!(card.is_ascii());                                                                                    // | || [A.3] T3_A1     ||
        assert!(card.contains("READY (+1:PROCEED)"));                                                                // | || [A.3] T3_A2     ||
        assert!(card.contains("13s | 27r | 7id | 10/10 traps | 6 omni"));                                            // | || [A.3] T3_A3     ||
        assert!(card.lines().all(|l| l.len() == 62));                                                                // | || [A.3] T3_A4     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_playtest_sec4_emergence_self_audit_and_readiness() {                                                     // | || [A.3] T4_FN     ||
        assert!(playtest_self_audit().is_ok());                                                                      // | || [A.3] T4_A1     ||
        assert!(is_playtest_ready());                                                                                // | || [A.3] T4_A2     ||
        assert_eq!(playtest_status(), "READY");                                                                      // | || [A.3] T4_A3     ||
        assert_eq!(PLAYTEST_MODULE_ID, "omnicode.track0.verify.playtest_abi");                                       // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Signal Triad & Dual WHY Convergence | Z=0 EMERGENCE ]-----------------------------------------+ || [A.4] Z=0 BOX   ||
// ||   + - [ Playtest Audit Emergence | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.4] SANCTUARY ||
// ||   : Verified statically across 6 pins, validated via playtest_self_audit, and enforced via 10 fault traps.        : || [A.4] EMERGE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, Live CLI Entrypoint & Exodus 15:25 Seal                                  || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness+CLI | C.2 T4 Switch | C.3 Seal | C.4 Echo                   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Launches the live playtest report and prints a clear pass/fail exit card at completion.           | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_playtest_ready(), playtest_status(), PLAYTEST_MODULE_ID & main() -> ExitCode.           | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 6 static pins, playtest_self_audit(), and 4 test sections.                 | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|no_leak=true                                                   | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe, Status Handshake & CLI Entrypoint | Z=0 PLAY ]-------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the playtest binary passes [`playtest_self_audit`]. */                                       // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_playtest_ready() -> bool { playtest_self_audit().is_ok() }                                                 // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 playtest status checks. */                                      // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn playtest_status() -> &'static str {                                                                           // | || [C.1] FN_STS1   ||
    if is_playtest_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    if !is_playtest_ready() {                                                                                        // | || [C.1] MN_CHK    ||
        eprintln!("[ERR ] playtest preflight failed");                                                               // | || [C.1] MN_ERR    ||
        return ExitCode::from(1);                                                                                    // | || [C.1] MN_EX1    ||
    }                                                                                                                // | || [C.1] MN_CHKE   ||
    let root = env::args().nth(1).map(PathBuf::from)                                                                 // | || [C.1] MN_RT1    ||
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));                                               // | || [C.1] MN_RT2    ||
    match run_live_playtest(&root) {                                                                                 // | || [C.1] MN_RUN    ||
        Ok(()) => ExitCode::from(0),                                                                                 // | || [C.1] MN_OK     ||
        Err(msg) => { eprintln!("[ERR ] {msg}"); ExitCode::from(1) }                                                 // | || [C.1] MN_FAIL   ||
    }                                                                                                                // | || [C.1] MN_RUNE   ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 256-DAG + 7 schemas + silicon + 10/10 traps + 6 omni + card green (`checked=10 ... +1:PROCEED`). | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Playtest preflight ready at t=0 waiting on operator Track 0 root argument.                       | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Triangle diff, missed trap, or silicon classifier skew returns ExitCode(1) cleanly.              | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Preflight card/origin self-audit failure locks binary before disk read.                          | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Playtest Witness Identity Seal | Z=0 SEAL ]------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 playtest witness binary. */                                                 // | || [C.3] DOC_ID    ||
pub const PLAYTEST_MODULE_ID: &str = "omnicode.track0.verify.playtest_abi";                                          // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Exodus 15:25) | Z=-1 SANCTUARY ]--------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | THERE HE TESTED THEM ] -------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Lamentations 1:12 (open:WEB) [C83.157[0++00]]                                            : || [Z:-1] 3RD KEY  ||
// ||   :   "Is it nothing to you, all you who pass by? Look, and see if there be any sorrow like my sorrow, which is   : || [Z:-1] VERSE    ||
// ||   :    brought on me, With which Yahweh has afflicted [me] in the day of his fierce anger."                       : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
