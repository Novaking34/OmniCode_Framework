// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Live Playtest Witness: 28 Schemas, Fl 0..4A & Traps           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, scale, directional seams & invariants.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect witness summary.        | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE ]-------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/verify/tripwires/playtest_abi.rs                   | || [M.1] FILE      ||
// || | @id            omnicode.track0.verify.playtest_abi                                                              | || [M.2] IDENTITY  ||
// || | @group         track0.verify.playtest                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 4 - Live Hardware, Silicon-Cell, Fl 0..4A & ABI Provenance Playtest Witness        | || [M.2] LAYER     ||
// || | @archetype     verification | interactive_playtest_witness                                                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <executable> [ rust_bin_verifier ] | Option A 143+1 LF = 144 B                          | || [M.2] ONTOLOGY  ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-22                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Verification Floor                                                              | || [M.4] SYSTEM    ||
// || | @role          Render Chassis DAG, 32 Schema Pairs, 10 Fault Traps, 6 Omni, 67 Floor 0..4B Hdrs & Error Shards  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD 32-Schema, Fl 0..4B & ABI Witness)                | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 Edition (std hosted binary over no_std omnicode_track0 crate)              | || [M.5] CHASSIS   ||
// || | @scale         O(N) 32-schema + 6-omni + 67-header + 14-shard read + O(256) DAG + O(1) 64B/208B/256B probes     | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @tags          domain:verify class:rust_bin wx_safe:false floor0_4b:witness                                     | || [M.5] TAGS      ||
// || | @seams         in: omnicode_track0, data/*, config/*, include/bedrock/{prelude..fs}/* | out: stdout             | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body; zero blank gutters). | || [M.6] INVAR 1   ||
// || |                2. Zero external crates (std only); zero temp writes to disk.                                    | || [M.6] INVAR 2   ||
// || |                3. Verifies 256-state DAG, 32 schemas, 13s, 27r, 10 traps, 6 omni, 67 Fl 0..4B hdrs & 435 err.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Genesis 42:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Send one of you, and let him fetch your brother, and ye shall be kept in prison, that your words           : || [Z:-1] ANCHOR   ||
// ||   :    may be proved, whether there be any truth in you: or else by the life of Pharaoh surely ye are spies."     : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Exodus 15:25                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Then he cried to Yahweh. Yahweh showed him a tree, and he threw it into the waters, and the waters         : || [Z:-1] LIGHT    ||
// ||   :    were made sweet. There he made a statute and an ordinance for them, and there he tested them;"             : || [Z:-1] LIGHT2   ||
// ||   : @principle     Live playtest witness verifies chassis DAG, 4 schemas, 8 traps, and 6 omni files               : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c280376dec49ee40aa390bbc:5251342f64ae2ff78fb3f8d1188622df5591143504f24e0e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Prints a live side-by-side playtest proving the 8-bit DAG, all 28 data schemas,      : || [Z:-1] HUMAN    ||
// ||   :     13 sentinels, 27 CPU registers, 10 fault traps, 6 omni files, 57 Fl 0..4A headers & 12-shard 375-code.    : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Proves 48/256 DAG, 28 .toml<->.tablet pairs, no_std *_with_trace,     : || [Z:-1] ENGINE   ||
// ||   :     silicon -1/0/+1/NULL classifiers, 64B-aligned 256B bank, 10/10 traps, 6 omni & 57 Fl 0..4A Rev 5 hdrs.    : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [M.9] GATE      ||
// ||   : @metadata_contract archetype=rust_metadata | modules=10 | tags=24 | seal=V2 | wx_safe=false | no_leak=true    : || [M.9] CONTRACT  ||
// ||   : Identity, 28-schema/Fl-0..4A seams & ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Hosted Imports, 28-Schema & Fl 0..4A Tables        || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Std Imports | O.2 Crate Imports | O.3 Tables+Buf | O.4 Resonance | O.5..O.6     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Hosted Witness Intake Map (class=rust_bin | O.0 -> O.1..O.6) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_bin : Hosted std CLI verifier over no_std omnicode_track0 (0 external crates; 0 temp writes).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Module Docs & Std : Dual-audience /*! */ rustdoc + minimal core/std I/O & ExitCode imports.    | || [O.0] ITEM_1    ||
// || | - [O.2]    Crate Import Firewall   : Pure omnicode_track0 bedrock, chassis, scan, trit, sentinel & reg imports. | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Tables & StackBuf : 28 schema pairs, 6 omni specs, 57 Fl 0..4A headers, 12 shards & StackBuf.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Resonance Classifiers   : Silicon, sentinel, scan & trit hub live resonance helper predicates.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Posture    : Plain human + systems model + verified class=rust_bin @intake_posture.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Hosted Standard Library Imports | Z=0 MACHINE SURFACE ]-------------------------+ || [O.1] Z=0 BOX   ||
// || | DOC: WHAT - Declares module rustdoc and minimal hosted std filesystem, arg & ExitCode imports.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps playtest_abi strictly zero-dependency without external crates or hidden heap helpers.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses single-line /*! ... */ closed before // | || and imports only core::fmt + std::fs/env/path.    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Single-Line Module Rustdoc & Hosted Standard Library Imports ]------------------------------------- | || [O.1.1] STD_USE ||
/*! Track 0 Layer 4 live playtest witness displaying chassis DAG, silicon cells, 28 schemas, */                      // | || [O.1] DOC_M1    ||
/*! 13 sentinels, 27 registers, exact provenance traces, 10 traps, 6 omni & 57 Fl 0..4A headers. */                  // | || [O.1] DOC_M2    ||
use core::fmt::{self, Write};                                                                                        // | || [O.1] USE_FMT   ||
use std::borrow::ToOwned;                                                                                            // | || [O.1] USE_OWN   ||
use std::collections::{BTreeMap, BTreeSet};                                                                          // | || [O.1] USE_COL   ||
use std::env;                                                                                                        // | || [O.1] USE_ENV   ||
use std::fs;                                                                                                         // | || [O.1] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PTH   ||
use std::process::ExitCode;                                                                                          // | || [O.1] USE_EX    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: No-Std Track 0 Crate Imports | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] Z=0 BOX   ||
// || | DOC: WHAT - Imports zero-heap omnicode_track0 bedrock, chassis, scan, trit, sentinel & register APIs.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all ABI decoding, DAG coherence & provenance tracing anchored to the no_std core crate.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports strictly public symbols from omnicode_track0 without reaching across track boundaries.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Pure No-Std omnicode_track0 Surface Imports ]------------------------------------------------------ | || [O.2.1] CRATE   ||
use omnicode_track0::readers::registers::{                                                                           // | || [O.2] USE_RR1   ||
    parse_registers_tablet_with_trace, parse_registers_toml_with_trace,                                              // | || [O.2] USE_RR2   ||
};                                                                                                                   // | || [O.2] USE_RR3   ||
use omnicode_track0::registers::{                                                                                    // | || [O.2] USE_RG1   ||
    AlignedRegBank, REG_BANK_MODULE_ID, REG_TABLE_MODULE_ID, REG_TYPES_MODULE_ID,                                    // | || [O.2] USE_RG2A  ||
    REGBANK_SRAM_6T_TRANSISTORS, REGISTERS_INTERFACE_REV, REGISTERS_MASK_ALL,                                        // | || [O.2] USE_RG2B  ||
    REGISTERS_MODULE_ID, REGISTERS_SUBMODULE_COUNT, RegBank, RegisterTable, is_reg_bank_ready,                       // | || [O.2] USE_RG2C  ||
    is_reg_table_ready, is_reg_types_ready, is_registers_ready, negate_tribble,                                      // | || [O.2] USE_RG2D  ||
    registers_mask_is_coherent, registers_self_audit, registers_status, registers_submodules_ready,                  // | || [O.2] USE_RG2E  ||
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
    SENTINEL_COUNT, SENTINELS_SUBMODULE_COUNT, SentinelCode, SentinelTable, T4State,                                 // | || [O.2] USE_SN3   ||
    is_recoverable_sentinel, is_sentinel_byte, is_tryte5_data, sentinel_band_for_byte,                               // | || [O.2] USE_SN4   ||
    sentinel_t4_state, sentinels_status,                                                                             // | || [O.2] USE_SN4B  ||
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
    BEDROCK_ACTIVE_MASK_RUST, BEDROCK_BIT_CAPABILITIES, BEDROCK_BIT_REG_READER,                                      // | || [O.2] USE_HB1B  ||
    BEDROCK_BIT_REGISTERS, BEDROCK_BIT_SCAN, BEDROCK_BIT_SENTINEL_READER, BEDROCK_BIT_SENTINELS,                     // | || [O.2] USE_HB2A  ||
    BEDROCK_BIT_TRIT, BEDROCK_MODULE_ID, TIER_IDEAL, TIER_MAX,                                                       // | || [O.2] USE_HB2   ||
    TIER_MIN, TIER_NULL, VIEW_COLS_COMPACT, VIEW_COLS_CONTENT, VIEW_COLS_RESCUE,                                     // | || [O.2] USE_HB3   ||
    VIEW_COLS_SOVEREIGN, arch_name, bedrock_mask_is_coherent, bedrock_self_audit,                                    // | || [O.2] USE_HB4   ||
    classify_cacheline, classify_simd, plat_name, probe_chassis, regbank_stride_bytes,                               // | || [O.2] USE_HB5   ||
    select_view_cols, vault_slab_bytes,                                                                              // | || [O.2] USE_HB6   ||
};                                                                                                                   // | || [O.2] USE_HBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Stack-Backed Text Formatter, 32-Schema, 6-Omni & 67-Header Tables | Z=0 BOUNDS ]-----------------------+ || [O.3] Z=0 BOX   ||
// || | DOC: WHAT - Pins card width=62, 32 schema pairs, 6 omni, 67 Fl 0..4B hdrs, 14 error shards (435) & StackBuf.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero hardcoded path scattering: all verified Track 0 data, omni & Fl 0..4B surfaces live in O.3.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Binds static arrays checked by Block 4 A.1 pins & stack-only StackBuf<N> formatting helper.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Canonical 32-Schema, 6-Omni, 67-Floor-0..4B-Header & 14-Shard Error Register Tables ]-------------- | || [O.3.1] TABLES  ||
const PLAYTEST_CARD_WIDTH: usize = 62;                                                                               // | || [O.3] CARD_W    ||
const PLAYTEST_SCHEMA_PAIRS: [(&str, &str); 43] = [                                                                  // | || [O.3] TBL_SCH1  ||
    ("data/abi/sentinels/sentinels.toml", "data/abi/sentinels/sentinels.tablet"),                                    // | || [O.3] TBL_SCH2  ||
    ("data/abi/registers/registers.toml", "data/abi/registers/registers.tablet"),                                    // | || [O.3] TBL_SCH3  ||
    ("data/registry.toml", "data/registry.tablet"),                                                                  // | || [O.3] TBL_SCH3R ||
    ("data/abi/trit/trit.toml", "data/abi/trit/trit.tablet"),                                                        // | || [O.3] TBL_SCH3B ||
    ("data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet"),                                    // | || [O.3] TBL_SCH3I ||
    ("data/abi/time/time.toml", "data/abi/time/time.tablet"),                                                        // | || [O.3] TBL_SCH3T ||
    ("data/abi/std/std.toml", "data/abi/std/std.tablet"),                                                            // | || [O.3] TBL_SCH3S ||
    ("data/abi/vault/vault.toml", "data/abi/vault/vault.tablet"),                                                    // | || [O.3] TBL_SCH3V ||
    ("data/abi/isa/isa.toml", "data/abi/isa/isa.tablet"),                                                            // | || [O.3] TBL_SCH3X ||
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
    ("data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet"),                                            // | || [O.3] TBL_SCH6  ||
    ("data/abi/scan/scan.toml", "data/abi/scan/scan.tablet"),                                                        // | || [O.3] TBL_SCH7  ||
    (                                                                                                                // | || [O.3] TBL_SCH7A ||
        "data/abi/capabilities/capabilities.toml",                                                                   // | || [O.3] TBL_SCH7B ||
        "data/abi/capabilities/capabilities.tablet",                                                                 // | || [O.3] TBL_SCH7C ||
    ),                                                                                                               // | || [O.3] TBL_SCH7D ||
    ("data/abi/fs/fs.toml", "data/abi/fs/fs.tablet"),                                                                // | || [O.3] TBL_SCH7F ||
    (                                                                                                                // | || [O.3] TBL_SCH7G1||
        "data/abi/embodiment/embodiment.toml",                                                                       // | || [O.3] TBL_SCH7G2||
        "data/abi/embodiment/embodiment.tablet",                                                                     // | || [O.3] TBL_SCH7G3||
    ),                                                                                                               // | || [O.3] TBL_SCH7G4||
    ("data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet"),                                            // | || [O.3] TBL_SCH7H ||
    (                                                                                                                // | || [O.3] TBL_SCH7I1||
        "data/abi/quarantine/quarantine.toml",                                                                       // | || [O.3] TBL_SCH7I2||
        "data/abi/quarantine/quarantine.tablet",                                                                     // | || [O.3] TBL_SCH7I3||
    ),                                                                                                               // | || [O.3] TBL_SCH7I4||
    ("data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet"),                                    // | || [O.3] TBL_SCH7E ||
    ("data/abi/readers/readers.toml", "data/abi/readers/readers.tablet"),                                            // | || [O.3] TBL_SCH7R ||
    ("data/abi/bedrock/bedrock.toml", "data/abi/bedrock/bedrock.tablet"),                                            // | || [O.3] TBL_SCH7B2||
    (                                                                                                                // | || [O.3] TBL_SCH8A ||
        "config/bedrock_config/bedrock_config.toml",                                                                 // | || [O.3] TBL_SCH8B ||
        "config/bedrock_config/bedrock_config.tablet",                                                               // | || [O.3] TBL_SCH8C ||
    ),                                                                                                               // | || [O.3] TBL_SCH8D ||
    ("data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet"),                                    // | || [O.3] TBL_SCH9A ||
    ("data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet"),                                    // | || [O.3] TBL_SCH9B ||
    (                                                                                                                // | || [O.3] TBL_SCH9C ||
        "data/abi/error_codes/sentinels.toml",                                                                       // | || [O.3] TBL_SCH9D ||
        "data/abi/error_codes/sentinels.tablet",                                                                     // | || [O.3] TBL_SCH9E ||
    ),                                                                                                               // | || [O.3] TBL_SCH9F ||
    ("data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet"),                                          // | || [O.3] TBL_SCH9G ||
    ("data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet"),                                          // | || [O.3] TBL_SCH9H ||
    (                                                                                                                // | || [O.3] TBL_SCH9I0||
        "data/abi/error_codes/integrity.toml",                                                                       // | || [O.3] TBL_SCH9I1||
        "data/abi/error_codes/integrity.tablet",                                                                     // | || [O.3] TBL_SCH9I2||
    ),                                                                                                               // | || [O.3] TBL_SCH9I3||
    ("data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet"),                                          // | || [O.3] TBL_SCH9T ||
    ("data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet"),                                            // | || [O.3] TBL_SCH9S ||
    ("data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet"),                                        // | || [O.3] TBL_SCH9V ||
    (                                                                                                                // | || [O.3] TBL_SCH9I ||
        "data/abi/error_codes/registers.toml",                                                                       // | || [O.3] TBL_SCH9J ||
        "data/abi/error_codes/registers.tablet",                                                                     // | || [O.3] TBL_SCH9K ||
    ),                                                                                                               // | || [O.3] TBL_SCH9L ||
    ("data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet"),                                            // | || [O.3] TBL_SCH9X ||
    (                                                                                                                // | || [O.3] TBL_SCH9M ||
        "data/abi/error_codes/capabilities.toml",                                                                    // | || [O.3] TBL_SCH9N ||
        "data/abi/error_codes/capabilities.tablet",                                                                  // | || [O.3] TBL_SCH9O ||
    ),                                                                                                               // | || [O.3] TBL_SCH9P ||
    ("data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet"),                                              // | || [O.3] TBL_SCH9F ||
    (                                                                                                                // | || [O.3] TBL_SCH9L1||
        "data/abi/error_codes/landmarks.toml",                                                                       // | || [O.3] TBL_SCH9L2||
        "data/abi/error_codes/landmarks.tablet",                                                                     // | || [O.3] TBL_SCH9L3||
    ),                                                                                                               // | || [O.3] TBL_SCH9L4||
    (                                                                                                                // | || [O.3] TBL_SCH9G1||
        "data/abi/error_codes/embodiment.toml",                                                                      // | || [O.3] TBL_SCH9G2||
        "data/abi/error_codes/embodiment.tablet",                                                                    // | || [O.3] TBL_SCH9G3||
    ),                                                                                                               // | || [O.3] TBL_SCH9G4||
    ("data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet"),                                    // | || [O.3] TBL_SCH9H2||
    (                                                                                                                // | || [O.3] TBL_SCH9J1||
        "data/abi/error_codes/quarantine.toml",                                                                      // | || [O.3] TBL_SCH9J2||
        "data/abi/error_codes/quarantine.tablet",                                                                    // | || [O.3] TBL_SCH9J3||
    ),                                                                                                               // | || [O.3] TBL_SCH9J4||
    ("data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet"),                                    // | || [O.3] TBL_SCH9Q ||
    ("data/abi/error_codes/bedrock.toml", "data/abi/error_codes/bedrock.tablet"),                                    // | || [O.3] TBL_SCH9R ||
];                                                                                                                   // | || [O.3] TBL_SCHE  ||
const PLAYTEST_OMNI_FILES: [&str; 6] = [                                                                             // | || [O.3] TBL_OMN1  ||
    "bedrock/omni/tablet_reader/tablet_reader.tape",                                                                 // | || [O.3] TBL_OMN2  ||
    "bedrock/omni/tablet_reader/tablet_reader.omni",                                                                 // | || [O.3] TBL_OMN3  ||
    "bedrock/omni/bedrock/bedrock.tape",                                                                             // | || [O.3] TBL_OMN4  ||
    "bedrock/omni/bedrock/bedrock.omni",                                                                             // | || [O.3] TBL_OMN5  ||
    "bedrock/omni/scan/scan.tape",                                                                                   // | || [O.3] TBL_OMN6  ||
    "bedrock/omni/scan/scan.omni",                                                                                   // | || [O.3] TBL_OMN7  ||
];                                                                                                                   // | || [O.3] TBL_OMNE  ||
const PLAYTEST_FLOOR0_HEADERS: [&str; 9] = [                                                                         // | || [O.3] TBL_F0_1  ||
    "include/bedrock/prelude/dialect.h",                                                                             // | || [O.3] TBL_F0_2  ||
    "include/bedrock/prelude/attrs.h",                                                                               // | || [O.3] TBL_F0_3  ||
    "include/bedrock/prelude/triad.h",                                                                               // | || [O.3] TBL_F0_4  ||
    "include/bedrock/prelude/width.h",                                                                               // | || [O.3] TBL_F0_5  ||
    "include/bedrock/prelude/order.h",                                                                               // | || [O.3] TBL_F0_5B ||
    "include/bedrock/prelude/bits.h",                                                                                // | || [O.3] TBL_F0_5C ||
    "include/bedrock/prelude/bytes.h",                                                                               // | || [O.3] TBL_F0_6  ||
    "include/bedrock/prelude/trit_lift.h",                                                                           // | || [O.3] TBL_F0_7  ||
    "include/bedrock/prelude.h",                                                                                     // | || [O.3] TBL_F0_8  ||
];                                                                                                                   // | || [O.3] TBL_F0_E  ||
const PLAYTEST_FLOOR1_HEADERS: [&str; 5] = [                                                                         // | || [O.3] TBL_F1_1  ||
    "include/bedrock/chassis/target.h",                                                                              // | || [O.3] TBL_F1_2  ||
    "include/bedrock/chassis/view.h",                                                                                // | || [O.3] TBL_F1_3  ||
    "include/bedrock/chassis/cells.h",                                                                               // | || [O.3] TBL_F1_4  ||
    "include/bedrock/chassis/probe.h",                                                                               // | || [O.3] TBL_F1_5  ||
    "include/bedrock/chassis/chassis.h",                                                                             // | || [O.3] TBL_F1_6  ||
];                                                                                                                   // | || [O.3] TBL_F1_E  ||
const PLAYTEST_FLOOR2A_HEADERS: [&str; 4] = [                                                                        // | || [O.3] TBL_F2A_1 ||
    "include/bedrock/sentinels/codes.h",                                                                             // | || [O.3] TBL_F2A_2 ||
    "include/bedrock/sentinels/dispatch.h",                                                                          // | || [O.3] TBL_F2A_3 ||
    "include/bedrock/sentinels/table.h",                                                                             // | || [O.3] TBL_F2A_4 ||
    "include/bedrock/sentinels/sentinels.h",                                                                         // | || [O.3] TBL_F2A_5 ||
];                                                                                                                   // | || [O.3] TBL_F2A_E ||
const PLAYTEST_FLOOR2B_HEADERS: [&str; 6] = [                                                                        // | || [O.3] TBL_F2B_1 ||
    "include/bedrock/scan/types.h",                                                                                  // | || [O.3] TBL_F2B_2 ||
    "include/bedrock/scan/parse.h",                                                                                  // | || [O.3] TBL_F2B_3 ||
    "include/bedrock/scan/vault.h",                                                                                  // | || [O.3] TBL_F2B_4 ||
    "include/bedrock/scan/identity.h",                                                                               // | || [O.3] TBL_F2B_5 ||
    "include/bedrock/scan/path.h",                                                                                   // | || [O.3] TBL_F2B_P ||
    "include/bedrock/scan/scan.h",                                                                                   // | || [O.3] TBL_F2B_6 ||
];                                                                                                                   // | || [O.3] TBL_F2B_E ||
const PLAYTEST_FLOOR2C_HEADERS: [&str; 5] = [                                                                        // | || [O.3] TBL_F2C_1 ||
    "include/bedrock/trit/types.h",                                                                                  // | || [O.3] TBL_F2C_2 ||
    "include/bedrock/trit/codec.h",                                                                                  // | || [O.3] TBL_F2C_3 ||
    "include/bedrock/trit/arith.h",                                                                                  // | || [O.3] TBL_F2C_4 ||
    "include/bedrock/trit/cube.h",                                                                                   // | || [O.3] TBL_F2C_C ||
    "include/bedrock/trit/trit.h",                                                                                   // | || [O.3] TBL_F2C_5 ||
];                                                                                                                   // | || [O.3] TBL_F2C_E ||
const PLAYTEST_FLOOR2D_HEADERS: [&str; 4] = [                                                                        // | || [O.3] TBL_F2D_1 ||
    "include/bedrock/integrity/fnv.h",                                                                               // | || [O.3] TBL_F2D_2 ||
    "include/bedrock/integrity/crc.h",                                                                               // | || [O.3] TBL_F2D_3 ||
    "include/bedrock/integrity/seal.h",                                                                              // | || [O.3] TBL_F2D_4 ||
    "include/bedrock/integrity/integrity.h",                                                                         // | || [O.3] TBL_F2D_5 ||
];                                                                                                                   // | || [O.3] TBL_F2D_E ||
const PLAYTEST_FLOOR2E_HEADERS: [&str; 4] = [                                                                        // | || [O.3] TBL_F2E_1 ||
    "include/bedrock/time/ticks.h",                                                                                  // | || [O.3] TBL_F2E_2 ||
    "include/bedrock/time/calendar.h",                                                                               // | || [O.3] TBL_F2E_3 ||
    "include/bedrock/time/pacer.h",                                                                                  // | || [O.3] TBL_F2E_4 ||
    "include/bedrock/time/time.h",                                                                                   // | || [O.3] TBL_F2E_5 ||
];                                                                                                                   // | || [O.3] TBL_F2E_E ||
const PLAYTEST_FLOOR2F_HEADERS: [&str; 4] = [                                                                        // | || [O.3] TBL_F2F_1 ||
    "include/bedrock/std/arena.h",                                                                                   // | || [O.3] TBL_F2F_2 ||
    "include/bedrock/std/ring_bitset.h",                                                                             // | || [O.3] TBL_F2F_3 ||
    "include/bedrock/std/algo_fmt.h",                                                                                // | || [O.3] TBL_F2F_4 ||
    "include/bedrock/std/std.h",                                                                                     // | || [O.3] TBL_F2F_5 ||
];                                                                                                                   // | || [O.3] TBL_F2F_E ||
const PLAYTEST_FLOOR2G_HEADERS: [&str; 7] = [                                                                        // | || [O.3] TBL_F2G_1 ||
    "include/bedrock/vault/types.h",                                                                                 // | || [O.3] TBL_F2G_2 ||
    "include/bedrock/vault/block.h",                                                                                 // | || [O.3] TBL_F2G_3 ||
    "include/bedrock/vault/signet.h",                                                                                // | || [O.3] TBL_F2G_4 ||
    "include/bedrock/vault/covenant.h",                                                                              // | || [O.3] TBL_F2G_5 ||
    "include/bedrock/vault/scripture.h",                                                                             // | || [O.3] TBL_F2G_6 ||
    "include/bedrock/vault/tablet_wire.h",                                                                           // | || [O.3] TBL_F2G_7 ||
    "include/bedrock/vault/vault.h",                                                                                 // | || [O.3] TBL_F2G_8 ||
];                                                                                                                   // | || [O.3] TBL_F2G_E ||
const PLAYTEST_FLOOR3_HEADERS: [&str; 4] = [                                                                         // | || [O.3] TBL_F3_1  ||
    "include/bedrock/registers/types.h",                                                                             // | || [O.3] TBL_F3_2  ||
    "include/bedrock/registers/bank.h",                                                                              // | || [O.3] TBL_F3_3  ||
    "include/bedrock/registers/table.h",                                                                             // | || [O.3] TBL_F3_4  ||
    "include/bedrock/registers/registers.h",                                                                         // | || [O.3] TBL_F3_5  ||
];                                                                                                                   // | || [O.3] TBL_F3_E  ||
const PLAYTEST_FLOOR3B_HEADERS: [&str; 5] = [                                                                        // | || [O.3] TBL_F3B_1 ||
    "include/bedrock/isa/opcodes.h",                                                                                 // | || [O.3] TBL_F3B_2 ||
    "include/bedrock/isa/syndrome.h",                                                                                // | || [O.3] TBL_F3B_3 ||
    "include/bedrock/isa/dar.h",                                                                                     // | || [O.3] TBL_F3B_4 ||
    "include/bedrock/isa/frame.h",                                                                                   // | || [O.3] TBL_F3B_5 ||
    "include/bedrock/isa/isa.h",                                                                                     // | || [O.3] TBL_F3B_6 ||
];                                                                                                                   // | || [O.3] TBL_F3B_E ||
const PLAYTEST_FLOOR4A_HEADERS: [&str; 5] = [                                                                        // | || [O.3] TBL_F4A_1 ||
    "include/bedrock/capabilities/types.h",                                                                          // | || [O.3] TBL_F4A_2 ||
    "include/bedrock/capabilities/envelope.h",                                                                       // | || [O.3] TBL_F4A_3 ||
    "include/bedrock/capabilities/bus.h",                                                                            // | || [O.3] TBL_F4A_4 ||
    "include/bedrock/capabilities/probe.h",                                                                          // | || [O.3] TBL_F4A_5 ||
    "include/bedrock/capabilities/capabilities.h",                                                                   // | || [O.3] TBL_F4A_6 ||
];                                                                                                                   // | || [O.3] TBL_F4A_E ||
const PLAYTEST_FLOOR4B_HEADERS: [&str; 5] = [                                                                        // | || [O.3] TBL_F4B_1 ||
    "include/bedrock/fs/types.h",                                                                                    // | || [O.3] TBL_F4B_2 ||
    "include/bedrock/fs/sector.h",                                                                                   // | || [O.3] TBL_F4B_3 ||
    "include/bedrock/fs/ofd.h",                                                                                      // | || [O.3] TBL_F4B_4 ||
    "include/bedrock/fs/zone.h",                                                                                     // | || [O.3] TBL_F4B_5 ||
    "include/bedrock/fs/fs.h",                                                                                       // | || [O.3] TBL_F4B_6 ||
];                                                                                                                   // | || [O.3] TBL_F4B_E ||
const PLAYTEST_FLOOR4C_HEADERS: [&str; 8] = [                                                                        // | || [O.3] TBL_F4C_1 ||
    "include/bedrock/landmarks/types.h",                                                                             // | || [O.3] TBL_F4C_2 ||
    "include/bedrock/landmarks/addresses.h",                                                                         // | || [O.3] TBL_F4C_3 ||
    "include/bedrock/landmarks/firmware.h",                                                                          // | || [O.3] TBL_F4C_4 ||
    "include/bedrock/landmarks/topology.h",                                                                          // | || [O.3] TBL_F4C_5 ||
    "include/bedrock/landmarks/modules.h",                                                                           // | || [O.3] TBL_F4C_6 ||
    "include/bedrock/landmarks/flight_recorder.h",                                                                   // | || [O.3] TBL_F4C_7 ||
    "include/bedrock/landmarks/handoff.h",                                                                           // | || [O.3] TBL_F4C_8 ||
    "include/bedrock/landmarks/landmarks.h",                                                                         // | || [O.3] TBL_F4C_9 ||
];                                                                                                                   // | || [O.3] TBL_F4C_E ||
const PLAYTEST_FLOOR4D_HEADERS: [&str; 3] = [                                                                        // | || [O.3] TBL_F4D_1 ||
    "include/bedrock/embodiment/sense_bridge.h",                                                                     // | || [O.3] TBL_F4D_2 ||
    "include/bedrock/embodiment/presence.h",                                                                         // | || [O.3] TBL_F4D_3 ||
    "include/bedrock/embodiment/embodiment.h",                                                                       // | || [O.3] TBL_F4D_4 ||
];                                                                                                                   // | || [O.3] TBL_F4D_E ||
const PLAYTEST_FLOOR4E_HEADERS: [&str; 3] = [                                                                        // | || [O.3] TBL_F4E_1 ||
    "include/bedrock/sabbath/lifecycle.h",                                                                           // | || [O.3] TBL_F4E_2 ||
    "include/bedrock/sabbath/quiesce.h",                                                                             // | || [O.3] TBL_F4E_3 ||
    "include/bedrock/sabbath/sabbath.h",                                                                             // | || [O.3] TBL_F4E_4 ||
];                                                                                                                   // | || [O.3] TBL_F4E_E ||
const PLAYTEST_FLOOR4F_HEADERS: [&str; 3] = [                                                                        // | || [O.3] TBL_F4F_1 ||
    "include/bedrock/quarantine/catch_all.h",                                                                        // | || [O.3] TBL_F4F_2 ||
    "include/bedrock/quarantine/choice.h",                                                                           // | || [O.3] TBL_F4F_3 ||
    "include/bedrock/quarantine/quarantine.h",                                                                       // | || [O.3] TBL_F4F_4 ||
];                                                                                                                   // | || [O.3] TBL_F4F_E ||
const PLAYTEST_FLOOR5_HEADERS: [&str; 18] = [                                                                        // | || [O.3] TBL_F5_0  ||
    "include/bedrock/readers/tablet.h",                                                                              // | || [O.3] TBL_F5_1  ||
    "include/bedrock/readers/sentinels.h",                                                                           // | || [O.3] TBL_F5_2  ||
    "include/bedrock/readers/registers.h",                                                                           // | || [O.3] TBL_F5_3  ||
    "include/bedrock/readers/trit.h",                                                                                // | || [O.3] TBL_F5_4  ||
    "include/bedrock/readers/integrity.h",                                                                           // | || [O.3] TBL_F5_5  ||
    "include/bedrock/readers/time.h",                                                                                // | || [O.3] TBL_F5_6  ||
    "include/bedrock/readers/std.h",                                                                                 // | || [O.3] TBL_F5_7  ||
    "include/bedrock/readers/vault.h",                                                                               // | || [O.3] TBL_F5_8  ||
    "include/bedrock/readers/isa.h",                                                                                 // | || [O.3] TBL_F5_9  ||
    "include/bedrock/readers/capabilities.h",                                                                        // | || [O.3] TBL_F5_10 ||
    "include/bedrock/readers/fs.h",                                                                                  // | || [O.3] TBL_F5_11 ||
    "include/bedrock/readers/landmarks.h",                                                                           // | || [O.3] TBL_F5_12 ||
    "include/bedrock/readers/embodiment.h",                                                                          // | || [O.3] TBL_F5_13 ||
    "include/bedrock/readers/sabbath.h",                                                                             // | || [O.3] TBL_F5_14 ||
    "include/bedrock/readers/quarantine.h",                                                                          // | || [O.3] TBL_F5_15 ||
    "include/bedrock/readers/config.h",                                                                              // | || [O.3] TBL_F5_16 ||
    "include/bedrock/readers/profiles.h",                                                                            // | || [O.3] TBL_F5_17 ||
    "include/bedrock/readers/readers.h",                                                                             // | || [O.3] TBL_F5_18 ||
];                                                                                                                   // | || [O.3] TBL_F5_E  ||
const PLAYTEST_FLOOR6_HEADERS: [&str; 1] = [                                                                         // | || [O.3] TBL_F6_0  ||
    "include/bedrock/bedrock.h",                                                                                     // | || [O.3] TBL_F6_1  ||
];                                                                                                                   // | || [O.3] TBL_F6_E  ||
const PLAYTEST_C_UNIT_SUITES: [&str; 19] = [                                                                         // | || [O.3] TBL_CU0   ||
    "tests/unit/bedrock/prelude/c_prelude_test.c",                                                                   // | || [O.3] TBL_CU1   ||
    "tests/unit/bedrock/chassis/c_chassis_test.c",                                                                   // | || [O.3] TBL_CU2   ||
    "tests/unit/bedrock/sentinels/c_sentinels_test.c",                                                               // | || [O.3] TBL_CU3   ||
    "tests/unit/bedrock/scan/c_scan_test.c",                                                                         // | || [O.3] TBL_CU4   ||
    "tests/unit/bedrock/trit/c_trit_test.c",                                                                         // | || [O.3] TBL_CU5   ||
    "tests/unit/bedrock/integrity/c_integrity_test.c",                                                               // | || [O.3] TBL_CU6   ||
    "tests/unit/bedrock/time/c_time_test.c",                                                                         // | || [O.3] TBL_CU6B  ||
    "tests/unit/bedrock/std/c_std_test.c",                                                                           // | || [O.3] TBL_CU6C  ||
    "tests/unit/bedrock/vault/c_vault_test.c",                                                                       // | || [O.3] TBL_CU6D  ||
    "tests/unit/bedrock/registers/c_registers_test.c",                                                               // | || [O.3] TBL_CU7   ||
    "tests/unit/bedrock/isa/c_isa_test.c",                                                                           // | || [O.3] TBL_CU7B  ||
    "tests/unit/bedrock/capabilities/c_capabilities_test.c",                                                         // | || [O.3] TBL_CU8   ||
    "tests/unit/bedrock/fs/c_fs_test.c",                                                                             // | || [O.3] TBL_CU9   ||
    "tests/unit/bedrock/landmarks/c_landmarks_test.c",                                                               // | || [O.3] TBL_CU9C  ||
    "tests/unit/bedrock/embodiment/c_embodiment_test.c",                                                             // | || [O.3] TBL_CU10  ||
    "tests/unit/bedrock/sabbath/c_sabbath_test.c",                                                                   // | || [O.3] TBL_CU11  ||
    "tests/unit/bedrock/quarantine/c_quarantine_test.c",                                                             // | || [O.3] TBL_CU12  ||
    "tests/unit/bedrock/readers/c_dual_reader_parity.c",                                                             // | || [O.3] TBL_CU13  ||
    "tests/unit/bedrock/orchestrator/c_bedrock_orchestrator_test.c",                                                 // | || [O.3] TBL_CU14  ||
];                                                                                                                   // | || [O.3] TBL_CUE   ||
const PLAYTEST_REV5_C_HEADER_TOTAL: usize = 103;                                                                     // | || [O.3] HDR_TOT   ||
const PLAYTEST_EXPECTED_ERROR_CODES: usize = 599;                                                                    // | || [O.3] ERR_TOT   ||
const PLAYTEST_EXPECTED_HEADER_WIRING: usize = 103;                                                                  // | || [O.3] ERR_WIR   ||
const PLAYTEST_ERROR_LEDGER: &str = "include/error_codes.toml";                                                      // | || [O.3] ERR_LDG   ||
const PLAYTEST_ERROR_SHARDS: [(&str, &str, usize, usize, &str); 19] = [                                              // | || [O.3] ERR_SH0   ||
    ("data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet", 9, 56, "T0.F0."),                   // | || [O.3] ERR_SH1   ||
    ("data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet", 5, 30, "T0.F1."),                   // | || [O.3] ERR_SH2   ||
    (                                                                                                                // | || [O.3] ERR_SH3A  ||
        "data/abi/error_codes/sentinels.toml",                                                                       // | || [O.3] ERR_SH3B  ||
        "data/abi/error_codes/sentinels.tablet", 4, 24, "T0.F2A.",                                                   // | || [O.3] ERR_SH3C  ||
    ),                                                                                                               // | || [O.3] ERR_SH3D  ||
    ("data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet", 6, 36, "T0.F2B."),                        // | || [O.3] ERR_SH4   ||
    ("data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet", 5, 31, "T0.F2C."),                        // | || [O.3] ERR_SH5   ||
    (                                                                                                                // | || [O.3] ERR_SH5A  ||
        "data/abi/error_codes/integrity.toml",                                                                       // | || [O.3] ERR_SH5B  ||
        "data/abi/error_codes/integrity.tablet", 4, 25, "T0.F2D.",                                                   // | || [O.3] ERR_SH5C  ||
    ),                                                                                                               // | || [O.3] ERR_SH5D  ||
    ("data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet", 4, 25, "T0.F2E."),                        // | || [O.3] ERR_SH5E  ||
    ("data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet", 4, 25, "T0.F2F."),                          // | || [O.3] ERR_SH5F  ||
    ("data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet", 7, 42, "T0.F2G."),                      // | || [O.3] ERR_SH5G  ||
    (                                                                                                                // | || [O.3] ERR_SH6A  ||
        "data/abi/error_codes/registers.toml",                                                                       // | || [O.3] ERR_SH6B  ||
        "data/abi/error_codes/registers.tablet", 4, 27, "T0.F3.",                                                    // | || [O.3] ERR_SH6C  ||
    ),                                                                                                               // | || [O.3] ERR_SH6D  ||
    ("data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet", 5, 30, "T0.F3B."),                          // | || [O.3] ERR_SH6E  ||
    (                                                                                                                // | || [O.3] ERR_SH7A  ||
        "data/abi/error_codes/capabilities.toml",                                                                    // | || [O.3] ERR_SH7B  ||
        "data/abi/error_codes/capabilities.tablet", 5, 36, "T0.F4A.",                                                // | || [O.3] ERR_SH7C  ||
    ),                                                                                                               // | || [O.3] ERR_SH7D  ||
    ("data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet", 5, 30, "T0.F4B."),                            // | || [O.3] ERR_SH7E  ||
    (                                                                                                                // | || [O.3] ERR_SH7L1 ||
        "data/abi/error_codes/landmarks.toml",                                                                       // | || [O.3] ERR_SH7L2 ||
        "data/abi/error_codes/landmarks.tablet", 8, 48, "T0.F4C.",                                                   // | || [O.3] ERR_SH7L3 ||
    ),                                                                                                               // | || [O.3] ERR_SH7L4 ||
    (                                                                                                                // | || [O.3] ERR_SH7F1 ||
        "data/abi/error_codes/embodiment.toml",                                                                      // | || [O.3] ERR_SH7F2 ||
        "data/abi/error_codes/embodiment.tablet", 3, 18, "T0.F4D.",                                                  // | || [O.3] ERR_SH7F3 ||
    ),                                                                                                               // | || [O.3] ERR_SH7F4 ||
    ("data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet", 3, 18, "T0.F4E."),                  // | || [O.3] ERR_SH7G  ||
    (                                                                                                                // | || [O.3] ERR_SH7H1 ||
        "data/abi/error_codes/quarantine.toml",                                                                      // | || [O.3] ERR_SH7H2 ||
        "data/abi/error_codes/quarantine.tablet", 3, 18, "T0.F4F.",                                                  // | || [O.3] ERR_SH7H3 ||
    ),                                                                                                               // | || [O.3] ERR_SH7H4 ||
    ("data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet", 18, 74, "T0.F5."),                  // | || [O.3] ERR_SH8   ||
    ("data/abi/error_codes/bedrock.toml", "data/abi/error_codes/bedrock.tablet", 1, 6, "T0.F6."),                    // | || [O.3] ERR_SH9   ||
];                                                                                                                   // | || [O.3] ERR_SHE   ||
// || | ---[ O.3.2: Fixed-Capacity StackBuf<N> Formatter POD ]--------------------------------------------------------- | || [O.3.2] STKBUF  ||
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
// || +---[ O.4: Silicon, Sentinel, Scan & Trit Hub Resonance Predicates | Z=0 SURFACE ]--------------------------------+ || [O.4] Z=0 BOX   ||
// || | DOC: WHAT - Declares pure helper checks for host silicon bounds, 13 sentinels, scan hub & trit hub readiness.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 3 live witness orchestration concise while testing every Floor 1..5 invariant cleanly.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates compile-time & runtime classifiers directly over omnicode_track0 no_std symbols.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Silicon, Sentinel, Scan & Trit Resonance Helpers ]------------------------------------------------- | || [O.4.1] RESON   ||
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
fn check_registers_resonance() -> bool {                                                                             // | || [O.4] FN_RGR    ||
    let coh = (0u8..=REGISTERS_MASK_ALL).filter(|&m| registers_mask_is_coherent(m)).count();                         // | || [O.4] RGR_COH   ||
    REGISTERS_INTERFACE_REV == 5                                                                                     // | || [O.4] RGR_REV   ||
        && REGISTERS_SUBMODULE_COUNT == 3                                                                            // | || [O.4] RGR_CNT   ||
        && REGISTERS_MASK_ALL == 0x07                                                                                // | || [O.4] RGR_MSK   ||
        && coh == 4                                                                                                  // | || [O.4] RGR_4OF8  ||
        && registers_submodules_ready()                                                                              // | || [O.4] RGR_ALL   ||
        && is_reg_types_ready()                                                                                      // | || [O.4] RGR_TYP   ||
        && is_reg_bank_ready()                                                                                       // | || [O.4] RGR_BNK   ||
        && is_reg_table_ready()                                                                                      // | || [O.4] RGR_TBL   ||
        && is_registers_ready()                                                                                      // | || [O.4] RGR_HUB   ||
        && registers_status() == "READY"                                                                             // | || [O.4] RGR_STS   ||
        && registers_self_audit().is_ok()                                                                            // | || [O.4] RGR_AUD   ||
        && REG_TYPES_MODULE_ID == "omnicode.track0.bedrock.registers.types"                                          // | || [O.4] RGR_ID1   ||
        && REG_BANK_MODULE_ID == "omnicode.track0.bedrock.registers.bank"                                            // | || [O.4] RGR_ID2   ||
        && REG_TABLE_MODULE_ID == "omnicode.track0.bedrock.registers.table"                                          // | || [O.4] RGR_ID3   ||
        && REGISTERS_MODULE_ID == "omnicode.track0.bedrock.registers"                                                // | || [O.4] RGR_ID4   ||
}                                                                                                                    // | || [O.4] FN_RGRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Prints silicon bounds, 28 schemas, decoded tables, 10 traps & 57 Fl 0..4A C headers.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Hosted std verifier exercising trace parsers, DAG, C headers & cards.   : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=rust_bin | wx_safe=false | zero_deps=true | zero_unsafe=true | width_ceiling=143        : || [O.6] PROMISE   ||
// ||   : @intake_posture+ record_bytes=144 | no_leak=true                                                              : || [O.6] PROMISE+  ||
// ||   : Hosted imports, 28-schema/6-omni/57-header tables & resonance helpers ready; entering Block 3 witness core.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 28-Schema, Fl 0..4A & 10-Trap Witness       | [Z:+1] BODY  || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Envelopes & Card | [B.2] Live Witness & 10 Traps | [B.3] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Playtest Witness Cogs (class=rust_bin | B.0 -> B.1..B.3) | Z=0 MAP ]--------------+ || [B.0] Z=0 BOX   ||
// || | - [class]  rust_bin  : Hosted CLI verifier (28 schemas, 6 omni, 57 Fl 0..4A hdrs, 375-code reg & 10 traps).     | || [B.0] HOST_CLS  ||
// || | - [B.1]    [Square]  : SourceOrigin, 143-Col Omni/C-Header Envelope Verifiers & 62-Col Playtest Card Renderer.  | || [B.0] COG_1     ||
// || | - [B.2]    <Triangle>: Live DAG, 28 Schemas, 13s/27r, 64B Bank, 6 Omni, 57 Headers, Error Ledger & 10 Traps.    | || [B.0] COG_2     ||
// || | - [B.3]    {Circle}  : Dual-Audience WHY & @body_contract Sanctuary yielding cleanly to Block 4 QA bench.       | || [B.0] COG_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] SourceOrigin, 5-Block Omni/C-Header Envelopes & 62-Col Card | Z=0 COGS ]----------------------+ || [B.1] Z=0 BOX   ||
// || | DOC: WHAT - Formats SourceOrigin spans, checks 143-col omni/C-header envelopes & renders the 62-col card.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all structural envelope checks & fixed-width card math pure and testable in Block 4.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 checks .omni/.tape & Floor 0+1 C hdrs; B.1.2 renders the exact 62-col witness status card.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: SourceOrigin Span Formatter & 143-Col Option A Omni / C-Header Envelope Verifiers ]---------------- | || [B.1.1] ENV     ||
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
/** Verifies a Rev 5 Option A C header envelope (`BLOCK 1..5`, V2 seal, `143`-col vault lines). */                   // | || [B.1.1] DOC_CH  ||
pub fn check_c_header_envelope(raw: &[u8]) -> Result<usize, &'static str> {                                          // | || [B.1.1] FN_CH   ||
    let text = core::str::from_utf8(raw).map_err(|_| "non-utf8 C header")?;                                          // | || [B.1.1] CH_TXT  ||
    let (mut lines, mut next_block, mut in_doc) = (0usize, 1u8, false);                                              // | || [B.1.1] CH_ST   ||
    for raw_line in text.lines() {                                                                                   // | || [B.1.1] CH_LP   ||
        lines += 1;                                                                                                  // | || [B.1.1] CH_INC  ||
        let line = raw_line.trim_end_matches('\r');                                                                  // | || [B.1.1] CH_LN   ||
        if !line.is_ascii() { return Err("non-ascii C header"); }                                                    // | || [B.1.1] CH_ASC  ||
        if line.is_empty() { continue; }                                                                             // | || [B.1.1] CH_EMP  ||
        if line == "/**" { in_doc = true; continue; }                                                                // | || [B.1.1] CH_DOC1 ||
        if in_doc {                                                                                                  // | || [B.1.1] CH_DOC2 ||
            if line.contains("*/") { in_doc = false; }                                                               // | || [B.1.1] CH_DOC3 ||
            else if line.len() <= 100 && line.starts_with(" *") { continue; }                                        // | || [B.1.1] CH_DOC4 ||
            else { return Err("C header doc line > 100 cols"); }                                                     // | || [B.1.1] CH_DOC5 ||
        }                                                                                                            // | || [B.1.1] CH_DOCE ||
        if next_block == 6 && line.starts_with("#endif /*") { continue; }                                            // | || [B.1.1] CH_ENDF ||
        if line.len() != 143 { return Err("C header line width != 143 cols"); }                                      // | || [B.1.1] CH_143  ||
        if !line.starts_with("//") && !line.ends_with("||") {                                                        // | || [B.1.1] CH_WL1  ||
            return Err("C header missing Option A rail");                                                            // | || [B.1.1] CH_WL2  ||
        }                                                                                                            // | || [B.1.1] CH_WLE  ||
        let clean = line.trim_start_matches('/').trim_start();                                                       // | || [B.1.1] CH_CL1  ||
        let inner = clean.strip_prefix("||").map(str::trim_start).unwrap_or(clean);                                  // | || [B.1.1] CH_CL2  ||
        if let Some(rest) = inner.strip_prefix("BLOCK ")                                                             // | || [B.1.1] CH_BK1  ||
            && let Some(b) = rest.as_bytes().first().copied()                                                        // | || [B.1.1] CH_BK2  ||
            && b.is_ascii_digit()                                                                                    // | || [B.1.1] CH_BK3  ||
            && rest.as_bytes().get(1) == Some(&b':')                                                                 // | || [B.1.1] CH_BK4  ||
            && (b - b'0') == next_block                                                                              // | || [B.1.1] CH_BK5  ||
        { next_block += 1; }                                                                                         // | || [B.1.1] CH_BK6  ||
    }                                                                                                                // | || [B.1.1] CH_LPE  ||
    if in_doc { return Err("unclosed C header doc comment"); }                                                       // | || [B.1.1] CH_UDOC ||
    if next_block != 6 { return Err("C header missing BLOCK 1..5"); }                                                // | || [B.1.1] CH_CHK  ||
    if !text.contains("@scripture_seal OMNI-SEAL-V2:") {                                                             // | || [B.1.1] CH_SL1  ||
        return Err("C header missing V2 @scripture_seal");                                                           // | || [B.1.1] CH_SL2  ||
    }                                                                                                                // | || [B.1.1] CH_SL3  ||
    if !text.contains("@interface_rev Rev 5") { return Err("C header missing Rev 5 pin"); }                          // | || [B.1.1] CH_RV5  ||
    Ok(lines)                                                                                                        // | || [B.1.1] CH_OK   ||
}                                                                                                                    // | || [B.1.1] FN_CHE  ||
// || | ---[ B.1.2: Fixed 62-Column Playtest Provenance Status Card Renderer ]----------------------------------------- | || [B.1.2] CARD    ||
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
    let hdrs = PLAYTEST_REV5_C_HEADER_TOTAL;                                                                         // | || [B.1] CRD_HDR   ||
    let _ = write!(sum, "13s | 27r | 40id | {faults_caught}/10 traps | 6 omni | {hdrs}hdr");                         // | || [B.1] CRD_SW    ||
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
// || +---[ B.2: <Triangle> Live DAG, 30 Schemas, 6 Omni, 62 Fl 0..4A Headers & 10 Traps | Z=0 COGS ]-------------------+ || [B.2] Z=0 BOX   ||
// || | DOC: WHAT - Runs live 256-DAG, 30-schema parity, 6 omni, 62 Fl 0..4A headers, 13 shards (405) & 10 fault traps. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 0 one end-to-end live witness verifying data, C headers, Rust crate & fault traps.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks DAG, 30 schemas, omni & Fl 0..4A hdrs; B.2.2 drives live playtest & 10 fault traps.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 8-Bit Limb DAG, 30-Schema Parity, 6-Omni, 62-Header & 13-Shard Error Register Verifiers ]---------- | || [B.2.1] VERIFY  ||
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
fn verify_twenty_schemas(base: &Path) -> Result<bool, String> {                                                      // | || [B.2] FN_SCH    ||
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
        if toml_rel == "data/abi/trit/trit.toml"                                                                     // | || [B.2] GFB_SPC1  ||
            || toml_rel == "data/abi/integrity/integrity.toml"                                                       // | || [B.2] GFB_SPC1B ||
            || toml_rel == "data/abi/time/time.toml"                                                                 // | || [B.2] GFB_SPC1C ||
            || toml_rel == "data/abi/std/std.toml"                                                                   // | || [B.2] GFB_SPC1D ||
            || toml_rel == "data/abi/vault/vault.toml"                                                               // | || [B.2] GFB_SPC1E ||
            || toml_rel == "data/abi/isa/isa.toml"                                                                   // | || [B.2] GFB_SPC1F ||
            || toml_rel == "data/abi/asm_codes/asm_codes.toml"                                                       // | || [B.2] GFB_SPC2  ||
            || toml_rel == "data/abi/capabilities/capabilities.toml"                                                 // | || [B.2] GFB_SPC3  ||
            || toml_rel == "data/abi/fs/fs.toml"                                                                     // | || [B.2] GFB_SPC3B ||
            || toml_rel == "data/abi/embodiment/embodiment.toml"                                                     // | || [B.2] GFB_SPC3C ||
            || toml_rel == "data/abi/sabbath/sabbath.toml"                                                           // | || [B.2] GFB_SPC3D ||
            || toml_rel == "data/abi/quarantine/quarantine.toml"                                                     // | || [B.2] GFB_SPC3E ||
            || toml_rel == "data/abi/landmarks/landmarks.toml"                                                       // | || [B.2] GFB_SPC4  ||
            || toml_rel == "data/abi/readers/readers.toml"                                                           // | || [B.2] GFB_SPC5  ||
            || toml_rel == "data/abi/bedrock/bedrock.toml"                                                           // | || [B.2] GFB_SPC6  ||
            || toml_rel == "data/registry.toml"                                                                      // | || [B.2] GFB_SPC7  ||
        {                                                                                                            // | || [B.2] GFB_SPC   ||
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
        let key_ok = match tm_doc.find_key(Some("schema"), "id") {                                                   // | || [B.2] GFB_KY1   ||
            Some(k1) => match tb_doc.find_key(Some("ROOM 2.1"), "id") {                                              // | || [B.2] GFB_KY2   ||
                Some(k2) => k1.value.as_str() == k2.value.as_str(),                                                  // | || [B.2] GFB_KY3   ||
                None if tb_doc.truncated => {                                                                        // | || [B.2] GFB_KY4A  ||
                    let mut matched = false;                                                                         // | || [B.2] GFB_KY4B  ||
                    let _ = parse_any_document_with_visitor(&raw_tab, |rec| {                                        // | || [B.2] GFB_KY4C  ||
                        if rec.section.as_str() == "ROOM 2.1" && rec.key.as_str() == "id" {                          // | || [B.2] GFB_KY4D  ||
                            matched = rec.value.as_str() == k1.value.as_str();                                       // | || [B.2] GFB_KY4E  ||
                            return false;                                                                            // | || [B.2] GFB_KY4F  ||
                        }                                                                                            // | || [B.2] GFB_KY4G  ||
                        true                                                                                         // | || [B.2] GFB_KY4H  ||
                    });                                                                                              // | || [B.2] GFB_KY4I  ||
                    matched                                                                                          // | || [B.2] GFB_KY4J  ||
                }                                                                                                    // | || [B.2] GFB_KY4K  ||
                None => false,                                                                                       // | || [B.2] GFB_KY5   ||
            },                                                                                                       // | || [B.2] GFB_KY6   ||
            None => false,                                                                                           // | || [B.2] GFB_KY7   ||
        };                                                                                                           // | || [B.2] GFB_EKY   ||
        let extra_ok = if toml_rel == "data/abi/asm_codes/asm_codes.toml" {                                          // | || [B.2] GFB_EX1   ||
            tm_doc                                                                                                   // | || [B.2] GFB_EX2   ||
                .find_key(Some("opening.policy"), "consumed_by_prelude")                                             // | || [B.2] GFB_EX3   ||
                .is_some_and(|r| r.value.as_str() == "false")                                                        // | || [B.2] GFB_EX4   ||
        } else if toml_rel == "data/abi/trit/trit.toml" {                                                            // | || [B.2] GFB_EX5   ||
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
fn strip_toml_cmt(line: &str) -> &str {                                                                              // | || [B.2.1] FN_SC   ||
    let (mut in_dq, mut esc) = (false, false);                                                                       // | || [B.2.1] SC_ST   ||
    for (idx, b) in line.bytes().enumerate() {                                                                       // | || [B.2.1] SC_LP   ||
        if esc { esc = false; continue; }                                                                            // | || [B.2.1] SC_ES   ||
        if in_dq {                                                                                                   // | || [B.2.1] SC_DQ   ||
            if b == b'\\' { esc = true; } else if b == b'"' { in_dq = false; }                                       // | || [B.2.1] SC_DQB  ||
            continue;                                                                                                // | || [B.2.1] SC_DQC  ||
        }                                                                                                            // | || [B.2.1] SC_DQE  ||
        if b == b'"' { in_dq = true; } else if b == b'#' { return &line[..idx]; }                                    // | || [B.2.1] SC_HT   ||
    }                                                                                                                // | || [B.2.1] SC_LE   ||
    line                                                                                                             // | || [B.2.1] SC_RT   ||
}                                                                                                                    // | || [B.2.1] FN_SCE  ||
fn parse_trunk_weights(ldg_txt: &str) -> BTreeMap<String, i8> {                                                      // | || [B.2.1] FN_TW   ||
    let mut map: BTreeMap<String, i8> = Default::default();                                                          // | || [B.2.1] TW_M    ||
    let mut in_trk = false;                                                                                          // | || [B.2.1] TW_IN   ||
    let mut hex: Option<String> = None;                                                                              // | || [B.2.1] TW_HX   ||
    let mut wgt: Option<i8> = None;                                                                                  // | || [B.2.1] TW_WG   ||
    for raw in ldg_txt.lines() {                                                                                     // | || [B.2.1] TW_LP   ||
        let clean = strip_toml_cmt(raw).trim();                                                                      // | || [B.2.1] TW_CL   ||
        if clean.is_empty() { continue; }                                                                            // | || [B.2.1] TW_EM   ||
        if clean == "[[macro_trunks]]" {                                                                             // | || [B.2.1] TW_HD   ||
            if let (Some(h), Some(w)) = (hex.take(), wgt.take()) { map.insert(h, w); }                               // | || [B.2.1] TW_FL   ||
            in_trk = true;                                                                                           // | || [B.2.1] TW_T    ||
            continue;                                                                                                // | || [B.2.1] TW_CT   ||
        }                                                                                                            // | || [B.2.1] TW_HDE  ||
        if clean.starts_with('[') {                                                                                  // | || [B.2.1] TW_OT   ||
            if let (Some(h), Some(w)) = (hex.take(), wgt.take()) { map.insert(h, w); }                               // | || [B.2.1] TW_OF   ||
            in_trk = false;                                                                                          // | || [B.2.1] TW_O2   ||
            continue;                                                                                                // | || [B.2.1] TW_O3   ||
        }                                                                                                            // | || [B.2.1] TW_OTE  ||
        if !in_trk { continue; }                                                                                     // | || [B.2.1] TW_SK   ||
        if let Some((k, v)) = clean.split_once('=') {                                                                // | || [B.2.1] TW_KV   ||
            let (key, val) = (k.trim(), v.trim().trim_matches('"'));                                                 // | || [B.2.1] TW_K    ||
            if key == "byte_hex" { hex = Some(val.to_owned()); }                                                     // | || [B.2.1] TW_K1   ||
            if key == "t4_weight" && let Ok(n) = val.parse::<i8>() { wgt = Some(n); }                                // | || [B.2.1] TW_K2   ||
        }                                                                                                            // | || [B.2.1] TW_KVE  ||
    }                                                                                                                // | || [B.2.1] TW_LE   ||
    if let (Some(h), Some(w)) = (hex.take(), wgt.take()) { map.insert(h, w); }                                       // | || [B.2.1] TW_FN   ||
    map                                                                                                              // | || [B.2.1] TW_RT   ||
}                                                                                                                    // | || [B.2.1] FN_TWE  ||
type ErrorRow = (String, String, i8, bool, String, String);                                                          // | || [B.2.1] TY_ROW  ||
fn parse_shard_toml_rows(txt: &str) -> (usize, Vec<ErrorRow>) {                                                      // | || [B.2.1] FN_ST   ||
    let mut rows: Vec<ErrorRow> = Default::default();                                                                // | || [B.2.1] ST_RS   ||
    let mut sec_cnt = 0usize;                                                                                        // | || [B.2.1] ST_SC   ||
    let mut in_ec = false;                                                                                           // | || [B.2.1] ST_IN   ||
    let (mut hex, mut trk, mut id, mut modu): (String, String, String, String) = Default::default();                 // | || [B.2.1] ST_FD   ||
    let (mut wgt, mut rec) = (99i8, false);                                                                          // | || [B.2.1] ST_WR   ||
    for raw in txt.lines() {                                                                                         // | || [B.2.1] ST_LP   ||
        if raw.starts_with("# || +---[ B.") && raw.contains("] [Square]") { sec_cnt += 1; }                          // | || [B.2.1] ST_S1   ||
        if raw.starts_with("# || +---[ B.") && raw.contains(": [Square] ") { sec_cnt += 1; }                         // | || [B.2.1] ST_S2   ||
        let clean = strip_toml_cmt(raw).trim();                                                                      // | || [B.2.1] ST_CL   ||
        if clean.is_empty() { continue; }                                                                            // | || [B.2.1] ST_EM   ||
        if clean == "[[error_codes]]" {                                                                              // | || [B.2.1] ST_HD   ||
            if in_ec && !id.is_empty() {                                                                             // | || [B.2.1] ST_FL1  ||
                rows.push((hex, trk, wgt, rec, id, modu));                                                           // | || [B.2.1] ST_FL2  ||
                (hex, trk, id, modu) = Default::default();                                                           // | || [B.2.1] ST_FL3  ||
                (wgt, rec) = (99, false);                                                                            // | || [B.2.1] ST_FL4  ||
            }                                                                                                        // | || [B.2.1] ST_FLE  ||
            in_ec = true;                                                                                            // | || [B.2.1] ST_T    ||
            continue;                                                                                                // | || [B.2.1] ST_CT   ||
        }                                                                                                            // | || [B.2.1] ST_HDE  ||
        if clean.starts_with('[') {                                                                                  // | || [B.2.1] ST_OT   ||
            if in_ec && !id.is_empty() {                                                                             // | || [B.2.1] ST_OF1  ||
                rows.push((hex, trk, wgt, rec, id, modu));                                                           // | || [B.2.1] ST_OF2  ||
                (hex, trk, id, modu) = Default::default();                                                           // | || [B.2.1] ST_OF3  ||
                (wgt, rec) = (99, false);                                                                            // | || [B.2.1] ST_OF4  ||
            }                                                                                                        // | || [B.2.1] ST_OFE  ||
            in_ec = false;                                                                                           // | || [B.2.1] ST_O2   ||
            continue;                                                                                                // | || [B.2.1] ST_O3   ||
        }                                                                                                            // | || [B.2.1] ST_OTE  ||
        if !in_ec { continue; }                                                                                      // | || [B.2.1] ST_SK   ||
        if let Some((k, v)) = clean.split_once('=') {                                                                // | || [B.2.1] ST_KV   ||
            let (key, val) = (k.trim(), v.trim().trim_matches('"'));                                                 // | || [B.2.1] ST_K    ||
            match key {                                                                                              // | || [B.2.1] ST_MT   ||
                "subcode_hex" => hex = val.to_owned(),                                                               // | || [B.2.1] ST_M1   ||
                "macro_sentinel" => trk = val.to_owned(),                                                            // | || [B.2.1] ST_M2   ||
                "t4_weight" => if let Ok(n) = val.parse::<i8>() { wgt = n; },                                        // | || [B.2.1] ST_M3   ||
                "recoverable" => if let Ok(b) = val.parse::<bool>() { rec = b; },                                    // | || [B.2.1] ST_M4   ||
                "code_id" => id = val.to_owned(),                                                                    // | || [B.2.1] ST_M5   ||
                "module" => modu = val.to_owned(),                                                                   // | || [B.2.1] ST_M6   ||
                _ => {}                                                                                              // | || [B.2.1] ST_MO   ||
            }                                                                                                        // | || [B.2.1] ST_ME   ||
        }                                                                                                            // | || [B.2.1] ST_KVE  ||
    }                                                                                                                // | || [B.2.1] ST_LE   ||
    if in_ec && !id.is_empty() { rows.push((hex, trk, wgt, rec, id, modu)); }                                        // | || [B.2.1] ST_FN   ||
    (sec_cnt, rows)                                                                                                  // | || [B.2.1] ST_RT   ||
}                                                                                                                    // | || [B.2.1] FN_STE  ||
fn parse_shard_tablet_rows(txt: &str) -> (usize, Vec<ErrorRow>) {                                                    // | || [B.2.1] FN_TB   ||
    let mut rows: Vec<ErrorRow> = Default::default();                                                                // | || [B.2.1] TB_RS   ||
    let mut room_cnt = 0usize;                                                                                       // | || [B.2.1] TB_RC   ||
    for ln in txt.lines() {                                                                                          // | || [B.2.1] TB_LP   ||
        if ln.starts_with("|| | ROOM 3.") && ln.contains("ATOMIC ERROR CODES") { room_cnt += 1; }                    // | || [B.2.1] TB_RM   ||
        if !ln.starts_with("|| | 0x") || !ln.contains("[EC ") { continue; }                                          // | || [B.2.1] TB_SK   ||
        let Some((body, _)) = ln.split_once("| || [EC ") else { continue; };                                         // | || [B.2.1] TB_SP   ||
        let inner = body.trim_start_matches("|| |").trim();                                                          // | || [B.2.1] TB_IN   ||
        let cols: Vec<&str> = inner.split('|').map(str::trim).collect();                                             // | || [B.2.1] TB_CL   ||
        if cols.len() != 7 { continue; }                                                                             // | || [B.2.1] TB_C7   ||
        let Ok(wgt) = cols[2].parse::<i8>() else { continue; };                                                      // | || [B.2.1] TB_WG   ||
        let rec = cols[4] == "yes";                                                                                  // | || [B.2.1] TB_RC2  ||
        rows.push((                                                                                                  // | || [B.2.1] TB_PS1  ||
            cols[0].to_owned(), cols[1].to_owned(), wgt, rec,                                                        // | || [B.2.1] TB_PS2A ||
            cols[5].to_owned(), cols[6].to_owned(),                                                                  // | || [B.2.1] TB_PS2B ||
        ));                                                                                                          // | || [B.2.1] TB_PS3  ||
    }                                                                                                                // | || [B.2.1] TB_LE   ||
    (room_cnt, rows)                                                                                                 // | || [B.2.1] TB_RT   ||
}                                                                                                                    // | || [B.2.1] FN_TBE  ||
type WiringRow = (String, String, usize, BTreeSet<String>, Vec<String>);                                             // | || [B.2.1] TY_WIR  ||
fn push_wiring_arr(                                                                                                  // | || [B.2.1] FN_PWA  ||
    seg: &str, mode: u8, trks: &mut BTreeSet<String>, syms: &mut Vec<String>,                                        // | || [B.2.1] PWA_ARG ||
) {                                                                                                                  // | || [B.2.1] PWA_OP  ||
    for part in seg.trim_matches(|c| c == '[' || c == ']').split(',') {                                              // | || [B.2.1] PWA_LP  ||
        let tok = part.trim().trim_matches('"');                                                                     // | || [B.2.1] PWA_TK  ||
        if tok.is_empty() { continue; }                                                                              // | || [B.2.1] PWA_EM  ||
        if mode == 1 {                                                                                               // | || [B.2.1] PWA_M1  ||
            trks.insert(tok.to_owned());                                                                             // | || [B.2.1] PWA_TR  ||
        } else {                                                                                                     // | || [B.2.1] PWA_M2  ||
            let sym = tok.rsplit_once("::").map_or(tok, |(_, s)| s);                                                 // | || [B.2.1] PWA_SY  ||
            if !sym.is_empty() { syms.push(sym.to_owned()); }                                                        // | || [B.2.1] PWA_PS  ||
        }                                                                                                            // | || [B.2.1] PWA_ME  ||
    }                                                                                                                // | || [B.2.1] PWA_LE  ||
}                                                                                                                    // | || [B.2.1] FN_PWAE ||
fn parse_header_wiring_rows(ldg_txt: &str) -> Vec<WiringRow> {                                                       // | || [B.2.1] FN_HW   ||
    let mut rows: Vec<WiringRow> = Default::default();                                                               // | || [B.2.1] HW_RS   ||
    let mut in_hw = false;                                                                                           // | || [B.2.1] HW_IN   ||
    let mut arr_mode = 0u8;                                                                                          // | || [B.2.1] HW_AM   ||
    let (mut hdr, mut band): (String, String) = Default::default();                                                  // | || [B.2.1] HW_HB   ||
    let mut cnt = 0usize;                                                                                            // | || [B.2.1] HW_CN   ||
    let mut trks: BTreeSet<String> = Default::default();                                                             // | || [B.2.1] HW_TK   ||
    let mut syms: Vec<String> = Default::default();                                                                  // | || [B.2.1] HW_SM   ||
    for raw in ldg_txt.lines() {                                                                                     // | || [B.2.1] HW_LP   ||
        let clean = strip_toml_cmt(raw).trim();                                                                      // | || [B.2.1] HW_CL   ||
        if clean.is_empty() { continue; }                                                                            // | || [B.2.1] HW_EM   ||
        if arr_mode != 0 {                                                                                           // | || [B.2.1] HW_AR1  ||
            push_wiring_arr(clean, arr_mode, &mut trks, &mut syms);                                                  // | || [B.2.1] HW_AR2  ||
            if clean.contains(']') { arr_mode = 0; }                                                                 // | || [B.2.1] HW_AR3  ||
            continue;                                                                                                // | || [B.2.1] HW_AR4  ||
        }                                                                                                            // | || [B.2.1] HW_ARE  ||
        if clean == "[[header_wiring]]" {                                                                            // | || [B.2.1] HW_HD   ||
            if in_hw && !hdr.is_empty() {                                                                            // | || [B.2.1] HW_F1   ||
                rows.push((hdr, band, cnt, trks, syms));                                                             // | || [B.2.1] HW_F2   ||
                (hdr, band, trks, syms) = Default::default();                                                        // | || [B.2.1] HW_F3   ||
                cnt = 0;                                                                                             // | || [B.2.1] HW_F4   ||
            }                                                                                                        // | || [B.2.1] HW_FE   ||
            in_hw = true;                                                                                            // | || [B.2.1] HW_T    ||
            arr_mode = 0;                                                                                            // | || [B.2.1] HW_TA   ||
            continue;                                                                                                // | || [B.2.1] HW_CT   ||
        }                                                                                                            // | || [B.2.1] HW_HDE  ||
        if clean.starts_with('[') {                                                                                  // | || [B.2.1] HW_OT   ||
            if in_hw && !hdr.is_empty() {                                                                            // | || [B.2.1] HW_O1   ||
                rows.push((hdr, band, cnt, trks, syms));                                                             // | || [B.2.1] HW_O2   ||
                (hdr, band, trks, syms) = Default::default();                                                        // | || [B.2.1] HW_O3   ||
                cnt = 0;                                                                                             // | || [B.2.1] HW_O4   ||
            }                                                                                                        // | || [B.2.1] HW_OE   ||
            in_hw = false;                                                                                           // | || [B.2.1] HW_OF   ||
            arr_mode = 0;                                                                                            // | || [B.2.1] HW_OA   ||
            continue;                                                                                                // | || [B.2.1] HW_OC   ||
        }                                                                                                            // | || [B.2.1] HW_OTE  ||
        if !in_hw { continue; }                                                                                      // | || [B.2.1] HW_SK   ||
        if let Some((k, v)) = clean.split_once('=') {                                                                // | || [B.2.1] HW_KV   ||
            let (key, val) = (k.trim(), v.trim());                                                                   // | || [B.2.1] HW_K    ||
            if key == "c_header" { hdr = val.trim_matches('"').to_owned(); }                                         // | || [B.2.1] HW_K1   ||
            if key == "subcode_band" { band = val.trim_matches('"').to_owned(); }                                    // | || [B.2.1] HW_K2   ||
            if key == "code_count" && let Ok(n) = val.parse::<usize>() { cnt = n; }                                  // | || [B.2.1] HW_K3   ||
            if key == "trunks_used" {                                                                                // | || [B.2.1] HW_K4   ||
                push_wiring_arr(val, 1, &mut trks, &mut syms);                                                       // | || [B.2.1] HW_K4A  ||
                if val.contains('[') && !val.contains(']') { arr_mode = 1; }                                         // | || [B.2.1] HW_K4B  ||
            }                                                                                                        // | || [B.2.1] HW_K4E  ||
            if key == "opening_axioms" || key == "body_functions" {                                                  // | || [B.2.1] HW_K5   ||
                push_wiring_arr(val, 2, &mut trks, &mut syms);                                                       // | || [B.2.1] HW_K5A  ||
                if val.contains('[') && !val.contains(']') { arr_mode = 2; }                                         // | || [B.2.1] HW_K5B  ||
            }                                                                                                        // | || [B.2.1] HW_K5F  ||
        }                                                                                                            // | || [B.2.1] HW_KVE  ||
    }                                                                                                                // | || [B.2.1] HW_LE   ||
    if in_hw && !hdr.is_empty() { rows.push((hdr, band, cnt, trks, syms)); }                                         // | || [B.2.1] HW_FN   ||
    rows                                                                                                             // | || [B.2.1] HW_RT   ||
}                                                                                                                    // | || [B.2.1] FN_HWE  ||
fn verify_c_dar_maps_against_codes(                                                                                  // | || [B.2.1] FN_DAR1 ||
    base: &Path,                                                                                                     // | || [B.2.1] FN_DAR2 ||
    code_trunks: &BTreeMap<String, String>,                                                                          // | || [B.2.1] FN_DAR3 ||
) -> Result<bool, String> {                                                                                          // | || [B.2.1] FN_DAR4 ||
    let mut dar_ok = true;                                                                                           // | || [B.2.1] DAR_OK  ||
    for rel in PLAYTEST_FLOOR0_HEADERS.into_iter()                                                                   // | || [B.2.1] DAR_L1  ||
        .chain(PLAYTEST_FLOOR1_HEADERS).chain(PLAYTEST_FLOOR2A_HEADERS)                                              // | || [B.2.1] DAR_L2  ||
        .chain(PLAYTEST_FLOOR2B_HEADERS).chain(PLAYTEST_FLOOR2C_HEADERS)                                             // | || [B.2.1] DAR_L3  ||
        .chain(PLAYTEST_FLOOR2D_HEADERS).chain(PLAYTEST_FLOOR2E_HEADERS)                                             // | || [B.2.1] DAR_L3B ||
        .chain(PLAYTEST_FLOOR2F_HEADERS).chain(PLAYTEST_FLOOR2G_HEADERS)                                             // | || [B.2.1] DAR_L3C ||
        .chain(PLAYTEST_FLOOR3_HEADERS).chain(PLAYTEST_FLOOR3B_HEADERS)                                              // | || [B.2.1] DAR_L4  ||
        .chain(PLAYTEST_FLOOR4A_HEADERS).chain(PLAYTEST_FLOOR4B_HEADERS)                                             // | || [B.2.1] DAR_L4A ||
        .chain(PLAYTEST_FLOOR4C_HEADERS)                                                                             // | || [B.2.1] DAR_L4E ||
        .chain(PLAYTEST_FLOOR4D_HEADERS).chain(PLAYTEST_FLOOR4E_HEADERS)                                             // | || [B.2.1] DAR_L4C ||
        .chain(PLAYTEST_FLOOR4F_HEADERS)                                                                             // | || [B.2.1] DAR_L4D ||
        .chain(PLAYTEST_FLOOR5_HEADERS).chain(PLAYTEST_FLOOR6_HEADERS)                                               // | || [B.2.1] DAR_L56 ||
        .chain(PLAYTEST_C_UNIT_SUITES)                                                                               // | || [B.2.1] DAR_L4B ||
    {                                                                                                                // | || [B.2.1] DAR_L5  ||
        let raw = read_rel(base, rel)?;                                                                              // | || [B.2.1] DAR_RD  ||
        let txt = core::str::from_utf8(&raw).map_err(|_| "bad utf8 c file".to_owned())?;                             // | || [B.2.1] DAR_U8  ||
        let mut seen = 0usize;                                                                                       // | || [B.2.1] DAR_SN  ||
        for ln in txt.lines() {                                                                                      // | || [B.2.1] DAR_LN  ||
            let is_row = ln.contains("DAR_MAP 1:") || ln.contains("DAR_MAP 2:")                                      // | || [B.2.1] DAR_SK1 ||
                || ln.contains("DAR_MAP 3:") || ln.contains("DAR_MAP 4:");                                           // | || [B.2.1] DAR_SK2 ||
            if !is_row { continue; }                                                                                 // | || [B.2.1] DAR_SK  ||
            let Some((_, rest)) = ln.split_once("code=") else { dar_ok = false; continue; };                         // | || [B.2.1] DAR_SP  ||
            let tok = rest                                                                                           // | || [B.2.1] DAR_TK1 ||
                .split(|c: char| c.is_whitespace() || c == '|' || c == '(')                                          // | || [B.2.1] DAR_TK2 ||
                .next().unwrap_or("");                                                                               // | || [B.2.1] DAR_TK3 ||
            let hex = rest.find("0xF").and_then(|i| rest.get(i..i + 4));                                             // | || [B.2.1] DAR_HX  ||
            match (code_trunks.get(tok), hex) {                                                                      // | || [B.2.1] DAR_MT  ||
                (Some(exp), Some(got)) if exp == got => {}                                                           // | || [B.2.1] DAR_OK2 ||
                _ => { dar_ok = false; }                                                                             // | || [B.2.1] DAR_CK  ||
            }                                                                                                        // | || [B.2.1] DAR_ME  ||
            seen += 1;                                                                                               // | || [B.2.1] DAR_IN  ||
        }                                                                                                            // | || [B.2.1] DAR_LE  ||
        if seen != 4 { dar_ok = false; }                                                                             // | || [B.2.1] DAR_S4  ||
    }                                                                                                                // | || [B.2.1] DAR_E   ||
    Ok(dar_ok)                                                                                                       // | || [B.2.1] DAR_RT  ||
}                                                                                                                    // | || [B.2.1] FN_DARE ||
fn verify_floor01_headers_and_ledger(base: &Path) -> Result<bool, String> {                                          // | || [B.2.1] FN_F0   ||
    let mut prov_ok = true;                                                                                          // | || [B.2.1] F0_PRV0 ||
    for rel in PLAYTEST_FLOOR0_HEADERS.into_iter()                                                                   // | || [B.2.1] F0_LP1  ||
        .chain(PLAYTEST_FLOOR1_HEADERS).chain(PLAYTEST_FLOOR2A_HEADERS)                                              // | || [B.2.1] F0_LP2  ||
        .chain(PLAYTEST_FLOOR2B_HEADERS).chain(PLAYTEST_FLOOR2C_HEADERS)                                             // | || [B.2.1] F0_LP2B ||
        .chain(PLAYTEST_FLOOR2D_HEADERS).chain(PLAYTEST_FLOOR2E_HEADERS)                                             // | || [B.2.1] F0_LP2D ||
        .chain(PLAYTEST_FLOOR2F_HEADERS).chain(PLAYTEST_FLOOR2G_HEADERS)                                             // | || [B.2.1] F0_LP2F ||
        .chain(PLAYTEST_FLOOR3_HEADERS).chain(PLAYTEST_FLOOR3B_HEADERS)                                              // | || [B.2.1] F0_LP2C ||
        .chain(PLAYTEST_FLOOR4A_HEADERS).chain(PLAYTEST_FLOOR4B_HEADERS)                                             // | || [B.2.1] F0_LP2G ||
        .chain(PLAYTEST_FLOOR4C_HEADERS)                                                                             // | || [B.2.1] F0_LP2J ||
        .chain(PLAYTEST_FLOOR4D_HEADERS).chain(PLAYTEST_FLOOR4E_HEADERS)                                             // | || [B.2.1] F0_LP2H ||
        .chain(PLAYTEST_FLOOR4F_HEADERS)                                                                             // | || [B.2.1] F0_LP2I ||
    {                                                                                                                // | || [B.2.1] F0_LP3  ||
        let raw = read_rel(base, rel)?;                                                                              // | || [B.2.1] F0_RD   ||
        let lines = check_c_header_envelope(&raw).map_err(str::to_owned)?;                                           // | || [B.2.1] F0_CHK  ||
        let txt = core::str::from_utf8(&raw).map_err(|_| "bad utf8 c hdr".to_owned())?;                              // | || [B.2.1] F0_U8   ||
        let has_seam = txt.contains("_FALLBACK_CFG") && txt.contains("_SRC_CONFIG_DATA");                            // | || [B.2.1] F0_SEM  ||
        prov_ok &= has_seam;                                                                                         // | || [B.2.1] F0_PRVA ||
        println!(                                                                                                    // | || [B.2.1] F0_PR1  ||
            "  [{}] {rel:<38} : {lines} lines | Rev 5 143-col + 2b-prov",                                            // | || [B.2.1] F0_PR2  ||
            if has_seam { "OK  " } else { "DIFF" },                                                                  // | || [B.2.1] F0_PR3  ||
        );                                                                                                           // | || [B.2.1] F0_PRE  ||
    }                                                                                                                // | || [B.2.1] F0_LPE  ||
    for rel in PLAYTEST_FLOOR5_HEADERS.into_iter().chain(PLAYTEST_FLOOR6_HEADERS) {                                  // | || [B.2.1] F56_LP  ||
        let raw = read_rel(base, rel)?;                                                                              // | || [B.2.1] F56_RD  ||
        let lines = check_c_header_envelope(&raw).map_err(str::to_owned)?;                                           // | || [B.2.1] F56_CHK ||
        let txt = core::str::from_utf8(&raw).map_err(|_| "bad utf8 f56 hdr".to_owned())?;                            // | || [B.2.1] F56_U8  ||
        let has_seam = txt.contains("_INTERFACE_REV")                                                                // | || [B.2.1] F56_S1  ||
            && (txt.contains("omni_parse_") || txt.contains("_SRC_CONFIG_DATA"));                                    // | || [B.2.1] F56_S2  ||
        prov_ok &= has_seam;                                                                                         // | || [B.2.1] F56_AND ||
        println!(                                                                                                    // | || [B.2.1] F56_PR1 ||
            "  [{}] {rel:<38} : {lines} lines | Rev 5 143-col + f56-seam",                                           // | || [B.2.1] F56_PR2 ||
            if has_seam { "OK  " } else { "DIFF" },                                                                  // | || [B.2.1] F56_PR3 ||
        );                                                                                                           // | || [B.2.1] F56_PRE ||
    }                                                                                                                // | || [B.2.1] F56_LPE ||
    let bcfg_tm = read_rel(base, "config/bedrock_config/bedrock_config.toml")?;                                      // | || [B.2.1] BC_RD1  ||
    let bcfg_tb = read_rel(base, "config/bedrock_config/bedrock_config.tablet")?;                                    // | || [B.2.1] BC_RD2  ||
    let bcfg_tm_s = core::str::from_utf8(&bcfg_tm).map_err(|_| "bad utf8 cfg toml".to_owned())?;                     // | || [B.2.1] BC_U81  ||
    let bcfg_tb_s = core::str::from_utf8(&bcfg_tb).map_err(|_| "bad utf8 cfg tab".to_owned())?;                      // | || [B.2.1] BC_U82  ||
    prov_ok &= bcfg_tm_s.contains("SRC_CONFIG_DATA=3") && bcfg_tb_s.contains("SRC_CONFIG_DATA=3");                   // | || [B.2.1] BC_PRV  ||
    let ldg_raw = read_rel(base, PLAYTEST_ERROR_LEDGER)?;                                                            // | || [B.2.1] LD_RD   ||
    let ldg_txt = core::str::from_utf8(&ldg_raw)                                                                     // | || [B.2.1] LD_TXT1 ||
        .map_err(|_| "bad utf8 error_codes.toml".to_owned())?;                                                       // | || [B.2.1] LD_TXT2 ||
    let vreg_raw = read_rel(base, "verify/registry.toml")?;                                                          // | || [B.2.1] VR_RD   ||
    let vreg_txt = core::str::from_utf8(&vreg_raw)                                                                   // | || [B.2.1] VR_U8A  ||
        .map_err(|_| "bad utf8 verify/registry.toml".to_owned())?;                                                   // | || [B.2.1] VR_U8B  ||
    let no_legacy_stale = !ldg_txt.lines().any(|l| strip_toml_cmt(l).trim() == "[stale_policy]");                    // | || [B.2.1] LD_NLS  ||
    let has_watchman_pol = vreg_txt                                                                                  // | || [B.2.1] VR_HWP1 ||
        .lines().any(|l| strip_toml_cmt(l).trim() == "[watchman_policy]");                                           // | || [B.2.1] VR_HWP2 ||
    let trunk_wgt = parse_trunk_weights(ldg_txt);                                                                    // | || [B.2.1] LD_TW   ||
    let trunks = ldg_txt.lines().filter(|l| l.starts_with("[[macro_trunks]]")).count();                              // | || [B.2.1] LD_TRK  ||
    let shards = ldg_txt.lines().filter(|l| l.starts_with("[[error_shards]]")).count();                              // | || [B.2.1] LD_SHD  ||
    let wiring_rows = parse_header_wiring_rows(ldg_txt);                                                             // | || [B.2.1] LD_WIR  ||
    let inline_cards = ldg_txt.lines().filter(|l| l.starts_with("[[error_codes]]")).count();                         // | || [B.2.1] LD_CNT  ||
    let reg_ok = ldg_txt.contains("omnicode.track0.include.error_codes")                                             // | || [B.2.1] LD_OK1  ||
        && ldg_txt.contains("@scripture_seal OMNI-SEAL-V2:")                                                         // | || [B.2.1] LD_OK2  ||
        && no_legacy_stale && has_watchman_pol                                                                       // | || [B.2.1] LD_OK2A ||
        && trunks == SENTINEL_COUNT && trunk_wgt.len() == SENTINEL_COUNT                                             // | || [B.2.1] LD_OK2B ||
        && shards == PLAYTEST_ERROR_SHARDS.len()                                                                     // | || [B.2.1] LD_OK2C ||
        && wiring_rows.len() == PLAYTEST_EXPECTED_HEADER_WIRING                                                      // | || [B.2.1] LD_OK2D ||
        && inline_cards == 0;                                                                                        // | || [B.2.1] LD_OK3  ||
    let mut total_codes = 0usize;                                                                                    // | || [B.2.1] SH_TOT  ||
    let mut total_rooms = 0usize;                                                                                    // | || [B.2.1] SH_RMS  ||
    let mut shards_ok = true;                                                                                        // | || [B.2.1] SH_OK0  ||
    let mut code_trunks: BTreeMap<String, String> = Default::default();                                              // | || [B.2.1] SH_SET  ||
    let mut mod_map: BTreeMap<String, Vec<ErrorRow>> = Default::default();                                           // | || [B.2.1] SH_MAP  ||
    for (toml_rel, tab_rel, exp_rooms, exp_cnt, pfx) in PLAYTEST_ERROR_SHARDS {                                      // | || [B.2.1] SH_LP   ||
        let raw_tm = read_rel(base, toml_rel)?;                                                                      // | || [B.2.1] SH_RD1  ||
        let raw_tb = read_rel(base, tab_rel)?;                                                                       // | || [B.2.1] SH_RD2  ||
        let tm_txt = core::str::from_utf8(&raw_tm).map_err(|_| "bad utf8 shard toml".to_owned())?;                   // | || [B.2.1] SH_U81  ||
        let tb_txt = core::str::from_utf8(&raw_tb).map_err(|_| "bad utf8 shard tablet".to_owned())?;                 // | || [B.2.1] SH_U82  ||
        let (sec_cnt, tm_rows) = parse_shard_toml_rows(tm_txt);                                                      // | || [B.2.1] SH_PTM  ||
        let (rm_cnt, tb_rows) = parse_shard_tablet_rows(tb_txt);                                                     // | || [B.2.1] SH_PTB  ||
        let mut biject_ok = tm_rows == tb_rows && sec_cnt == exp_rooms && rm_cnt == exp_rooms;                       // | || [B.2.1] SH_BJ0  ||
        for row in &tm_rows {                                                                                        // | || [B.2.1] SH_RLP  ||
            let (_, trk, wgt, rec, id, modu) = row;                                                                  // | || [B.2.1] SH_R1   ||
            let exp_w = trunk_wgt.get(trk).copied();                                                                 // | || [B.2.1] SH_R2   ||
            let row_ok = trk != "0xF6" && trk != "0xFE"                                                              // | || [B.2.1] SH_R3A  ||
                && exp_w == Some(*wgt) && *rec == (*wgt >= -1) && id.starts_with(pfx);                               // | || [B.2.1] SH_R3B  ||
            biject_ok &= row_ok && code_trunks.insert(id.clone(), trk.clone()).is_none();                            // | || [B.2.1] SH_R4   ||
            mod_map.entry(modu.clone()).or_default().push(row.clone());                                              // | || [B.2.1] SH_R5   ||
        }                                                                                                            // | || [B.2.1] SH_RLE  ||
        let ok_one = tm_txt.contains("@scripture_seal OMNI-SEAL-V2:")                                                // | || [B.2.1] SH_OK1  ||
            && tb_txt.contains("@scripture_seal OMNI-SEAL-V2:")                                                      // | || [B.2.1] SH_OK1B ||
            && tm_rows.len() == exp_cnt && biject_ok;                                                                // | || [B.2.1] SH_OK2  ||
        shards_ok &= ok_one;                                                                                         // | || [B.2.1] SH_AND  ||
        total_codes += tm_rows.len();                                                                                // | || [B.2.1] SH_ADD  ||
        total_rooms += rm_cnt;                                                                                       // | || [B.2.1] SH_RMD  ||
    }                                                                                                                // | || [B.2.1] SH_LPE  ||
    let mut wiring_ok = mod_map.len() == PLAYTEST_EXPECTED_HEADER_WIRING                                             // | || [B.2.1] WR_OK0  ||
        && total_rooms == PLAYTEST_EXPECTED_HEADER_WIRING;                                                           // | || [B.2.1] WR_OK1  ||
    for (hdr, band, cnt, trks, syms) in &wiring_rows {                                                               // | || [B.2.1] WR_LP   ||
        let Some(mrows) = mod_map.get(hdr) else { wiring_ok = false; continue; };                                    // | || [B.2.1] WR_GT   ||
        let mut seen_w: BTreeSet<i8> = Default::default();                                                           // | || [B.2.1] WR_SW   ||
        let mut seen_t: BTreeSet<String> = Default::default();                                                       // | || [B.2.1] WR_ST   ||
        for r in mrows { seen_w.insert(r.2); seen_t.insert(r.1.clone()); }                                           // | || [B.2.1] WR_FL   ||
        let mut b_buf = StackBuf::<32>::new();                                                                       // | || [B.2.1] WR_BF   ||
        let _ = write!(b_buf, "{}..{}", mrows[0].0, mrows[mrows.len() - 1].0);                                       // | || [B.2.1] WR_BN   ||
        let mut h_path = StackBuf::<192>::new();                                                                     // | || [B.2.1] WR_HP1  ||
        let _ = write!(h_path, "include/{hdr}");                                                                     // | || [B.2.1] WR_HP2  ||
        let h_raw = read_rel(base, &h_path.into_string())?;                                                          // | || [B.2.1] WR_HRD  ||
        let h_txt = core::str::from_utf8(&h_raw).map_err(|_| "bad utf8 wired hdr".to_owned())?;                      // | || [B.2.1] WR_HU8  ||
        let syms_ok = !syms.is_empty() && syms.iter().all(|s| h_txt.contains(s.as_str()));                           // | || [B.2.1] WR_SYM  ||
        let m_ok = mrows.len() == *cnt && b_buf.into_string() == *band                                               // | || [B.2.1] WR_C1   ||
            && seen_t == *trks && syms_ok                                                                            // | || [B.2.1] WR_C2A  ||
            && seen_w.contains(&-2) && seen_w.contains(&-1) && seen_w.contains(&0);                                  // | || [B.2.1] WR_C2B  ||
        wiring_ok &= m_ok;                                                                                           // | || [B.2.1] WR_AN   ||
    }                                                                                                                // | || [B.2.1] WR_LE   ||
    let dar_ok = verify_c_dar_maps_against_codes(base, &code_trunks)?;                                               // | || [B.2.1] LD_DAR  ||
    let ldg_ok = reg_ok && shards_ok && wiring_ok && dar_ok && prov_ok                                               // | || [B.2.1] LD_AL1  ||
        && total_codes == PLAYTEST_EXPECTED_ERROR_CODES;                                                             // | || [B.2.1] LD_AL2  ||
    println!(                                                                                                        // | || [B.2.1] LD_PR1  ||
        "  [{}] {:<38} : {} trunks | {} shards | {} rooms | {} codes | dar={}",                                      // | || [B.2.1] LD_PR2  ||
        if ldg_ok { "OK  " } else { "DIFF" },                                                                        // | || [B.2.1] LD_PR3A ||
        PLAYTEST_ERROR_LEDGER, trunks, shards, total_rooms, total_codes,                                             // | || [B.2.1] LD_PR3B ||
        if dar_ok { "OK" } else { "DIFF" },                                                                          // | || [B.2.1] LD_PR3C ||
    );                                                                                                               // | || [B.2.1] LD_PR4  ||
    Ok(ldg_ok)                                                                                                       // | || [B.2.1] LD_RET  ||
}                                                                                                                    // | || [B.2.1] FN_F0E  ||
// || | ---[ B.2.2: Live Track 0 Playtest Orchestrator & 10 Fault-Inversion Probes ]----------------------------------- | || [B.2.2] RUNNER  ||
fn read_rel(base: &Path, rel: &str) -> Result<Vec<u8>, String> {                                                     // | || [B.2] FN_RD     ||
    let p = base.join(rel);                                                                                          // | || [B.2] RD_P      ||
    fs::read(&p).map_err(|_| {                                                                                       // | || [B.2] RD_F      ||
        let mut msg = StackBuf::<384>::new();                                                                        // | || [B.2] RD_MSG    ||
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
    let regs_ok = r_tab == r_comp && r_toml == r_comp && r_tab == r_toml                                             // | || [B.2] RUN_ROK1  ||
        && check_registers_resonance();                                                                              // | || [B.2] RUN_ROK2  ||
    let silicon_ok = check_silicon_resonance();                                                                      // | || [B.2] RUN_SIL   ||
    let scan_ok = check_scan_resonance();                                                                            // | || [B.2] RUN_SCN   ||
    let trit_ok = check_trit_resonance();                                                                            // | || [B.2] RUN_TRT   ||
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
    println!("  SentinelsHub(0x00..0x07): leaves={SENTINELS_SUBMODULE_COUNT} | status={} | res={}",                  // | || [B.2] PR_S0SN1  ||
        sentinels_status(), if sents_ok { "OK" } else { "ERR" });                                                    // | || [B.2] PR_S0SN2  ||
    println!("  ScanHub(0x00..0x07): leaves={SCAN_SUBMODULE_COUNT} | status={} | res={}",                            // | || [B.2] PR_S0SC1  ||
        scan_status(), if scan_ok { "OK" } else { "ERR" });                                                          // | || [B.2] PR_S0SC2  ||
    println!("  TritHub(0x00..0x07): leaves={TRIT_SUBMODULE_COUNT} | status={} | res={}",                            // | || [B.2] PR_S0TR1  ||
        trit_status(), if trit_ok { "OK" } else { "ERR" });                                                          // | || [B.2] PR_S0TR2  ||
    println!("  IntegrityHub(0x00..0x07): c_leaves=3 | limb=0x0008 | c_abi=ACTIVE");                                 // | || [B.2] PR_S0IN1  ||
    println!("  TimeHub(0x00..0x07): c_leaves=3 | limb=0x0010 | c_abi=ACTIVE");                                      // | || [B.2] PR_S0TM1  ||
    println!("  StdHub(0x00..0x07): c_leaves=3 | limb=0x0020 | c_abi=ACTIVE");                                       // | || [B.2] PR_S0ST1  ||
    println!("  VaultHub(0x00..0x3F): c_leaves=6 | limb=0x0040 | c_abi=ACTIVE");                                     // | || [B.2] PR_S0VL1  ||
    println!("  RegistersHub(0x00..0x07): leaves={REGISTERS_SUBMODULE_COUNT} | status={} | res={}",                  // | || [B.2] PR_S0RG1  ||
        registers_status(), if regs_ok { "OK" } else { "ERR" });                                                     // | || [B.2] PR_S0RG2  ||
    println!("  IsaHub(0x00..0x0F): c_leaves=4 | limb=0x0100 | c_abi=ACTIVE");                                       // | || [B.2] PR_S0IS1  ||
    println!("  CapabilitiesHub(0x00..0x0F): c_leaves=4 | limb=0x{:02X} | c_abi=ACTIVE",                             // | || [B.2] PR_S0CP1  ||
        BEDROCK_BIT_CAPABILITIES);                                                                                   // | || [B.2] PR_S0CP2  ||
    println!("  FsHub(0x00..0x0F): c_leaves=4 | limb=0x0400 | c_abi=ACTIVE");                                        // | || [B.2] PR_S0FS1  ||
    println!("  LandmarksHub(0x00..0x7F): c_leaves=7 | limb=0x0800 | c_abi=ACTIVE");                                 // | || [B.2] PR_S0LM1  ||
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
    println!("  IDX | TRI | NAME     | ALIAS   | OFF | X86_64     | TABLET               | TOML");                   // | || [B.2] PR_S2H    ||
    for i in 0..r_tab.entries.len() {                                                                                // | || [B.2] PR_S2L    ||
        let e = &r_tab.entries[i];                                                                                   // | || [B.2] PR_S2E    ||
        let tri = core::str::from_utf8(&e.tribble).unwrap_or("???");                                                 // | || [B.2] PR_S2T    ||
        let eq = r_tab.entries[i] == r_toml.entries[i] && r_tab.entries[i] == r_comp.entries[i];                     // | || [B.2] PR_S2Q    ||
        println!("  {:>+3} | {} | {:<8} | {:<7} | {:>3} | {:<10} | {:<20} | {} [{}]",                                // | || [B.2] PR_S2P    ||
            e.index, tri, e.name.as_str(), e.alias.as_str(), e.storage_offset_bytes,                                 // | || [B.2] PR_S2A    ||
            e.x86_64.as_str(), fmt_origin(&r_tab_tr.entry_origins[i]),                                               // | || [B.2] PR_S2B    ||
            fmt_origin(&r_toml_tr.entry_origins[i]), if eq { "OK" } else { "DIFF" });                                // | || [B.2] PR_S2C    ||
    }                                                                                                                // | || [B.2] PR_S2LE   ||
    println!("\n[3] FORTY-SCHEMA DATA IDENTITY PARITY (.toml <-> .tablet):");                                        // | || [B.2] PR_S3     ||
    let schemas_ok = verify_twenty_schemas(base)?;                                                                   // | || [B.2] RUN_SCH   ||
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
    println!("\n[5] PAIRED .TAPE/.OMNI & FL 0..6 ENVELOPES (6 OMNI + 103 HEADERS + LEDGER):");                       // | || [B.2] PR_S5     ||
    let omni_ok = verify_all_omni_envelopes(base)?;                                                                  // | || [B.2] RUN_OMN   ||
    let headers_ok = verify_floor01_headers_and_ledger(base)?;                                                       // | || [B.2] RUN_HDR   ||
    let bank_ok = aligned_mod64 == 0 && z0 == 0                                                                      // | || [B.2] RUN_BOK1  ||
        && it_val == 0xCAFE_BABE && al_val == 0xCAFE_BABE && oob.is_err();                                           // | || [B.2] RUN_BOK2  ||
    let card = format_playtest_card(                                                                                 // | || [B.2] PR_CRD1   ||
        sents_ok, regs_ok, schemas_ok, silicon_ok, faults_caught, omni_ok && headers_ok,                             // | || [B.2] PR_CRD2   ||
    );                                                                                                               // | || [B.2] PR_CRD3   ||
    println!("\n{card}");                                                                                            // | || [B.2] PR_CRD4   ||
    if dag_coh == 48 && audit_ok && ch_audit_ok && sents_ok && regs_ok && schemas_ok                                 // | || [B.2] RUN_WIN1  ||
        && fallback_ok && silicon_ok && scan_ok && bank_ok && faults_caught == 10                                    // | || [B.2] RUN_WIN2  ||
        && trit_ok && omni_ok && headers_ok                                                                          // | || [B.2] RUN_WIN2B ||
    {                                                                                                                // | || [B.2] RUN_WIN3  ||
        println!("TRACK0_PLAYTEST checked=40 parity=exact VERDICT: +1:PROCEED");                                     // | || [B.2] PR_WIN    ||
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
// ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.3] WHY       ||
// ||   : For Everyday Builders: Turns quiet tests into an open 28-schema, 57-header & 10-trap hardware witness report. : || [B.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Drives zero-heap no_std parsers, Option A C-header envelope checks &    : || [B.3] ENGINE    ||
// ||   :   12-shard 375-code error_codes verification cleanly from a zero-dep Rust CLI without temp files.             : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_bin | archetype=operational | subsystems=2 | zero_unsafe=true | no_leak=true        : || [B.3] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Playtest 4x4 Proof Bench | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Playtest 4x4 Bench (class=rust_bin | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class]  rust_bin   : Hosted Track 0 witness DAR cell (10 static pins, self-audit, 4-section tests & DAR).    | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 10 const assertions locking 28 schemas, 57 hdrs, 11 C suites, card=62, 13s, 6T & DAG.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Pure non-destructive playtest_self_audit() checking card, DAG, origins & C envelopes.   | || [A.0] ITEM_2    ||
// || | - [A.3]    [ASSERT]   : Four-section #[cfg(test)] suite (Always Pass, Never Fail, Invariants, Emergence).       | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : 1-Layer-Up witness-to-system boundary signals & DAR_MAP 1..4 fault localization cards.  | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Proof Sheet summary (VALID + SOUND -> +1:PROCEED) prior to Block 5 CLI execution.       | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & honest @audit_contract yielding across AUDIT --> CLOSING cleanly.   | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Schema, Header, Suite, Silicon & Sentinel Pins) | PINS ]---+ || [A.1] Z=0 BOX   ||
// || | DOC: WHAT - Locks 32 schema pairs, 67 Fl 0..4B hdrs, 13 C suites, card=62, 12B/256B PODs, 6T, 13s & DAG mask.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any table drift, sentinel sum skew, or ABI size mismatch breaks compilation immediately.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 compile-time const assertions over O.2/O.3 constants and omnicode_track0 ABI types.        | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (all 10 const pins hold) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile failure)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Table, Geometry, Silicon & Sentinel Calipers ]------------------------------------ | || [A.1.1] CALIPER ||
const _: () = assert!(PLAYTEST_SCHEMA_PAIRS.len() == 43);                                                            // | || [A.1] PIN_SCH43 ||
const _: () = assert!(PLAYTEST_C_UNIT_SUITES.len() == 19);                                                           // | || [A.1] PIN_CU19  ||
const _: () = assert!(PLAYTEST_FLOOR0_HEADERS.len() == 9);                                                           // | || [A.1] PIN_HDR9  ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_H15A  ||
    PLAYTEST_FLOOR0_HEADERS.len() + PLAYTEST_FLOOR1_HEADERS.len()                                                    // | || [A.1] PIN_H15B  ||
        + PLAYTEST_FLOOR2A_HEADERS.len() + PLAYTEST_FLOOR2B_HEADERS.len()                                            // | || [A.1] PIN_H15C1 ||
        + PLAYTEST_FLOOR2C_HEADERS.len() + PLAYTEST_FLOOR2D_HEADERS.len()                                            // | || [A.1] PIN_H15C2 ||
        + PLAYTEST_FLOOR2E_HEADERS.len() + PLAYTEST_FLOOR2F_HEADERS.len()                                            // | || [A.1] PIN_H15C3 ||
        + PLAYTEST_FLOOR2G_HEADERS.len()                                                                             // | || [A.1] PIN_H15C3G||
        + PLAYTEST_FLOOR3_HEADERS.len() + PLAYTEST_FLOOR3B_HEADERS.len()                                             // | || [A.1] PIN_H15C4 ||
        + PLAYTEST_FLOOR4A_HEADERS.len() + PLAYTEST_FLOOR4B_HEADERS.len()                                            // | || [A.1] PIN_H15C4B||
        + PLAYTEST_FLOOR4C_HEADERS.len()                                                                             // | || [A.1] PIN_H15C4C||
        + PLAYTEST_FLOOR4D_HEADERS.len() + PLAYTEST_FLOOR4E_HEADERS.len()                                            // | || [A.1] PIN_H15C4D||
        + PLAYTEST_FLOOR4F_HEADERS.len()                                                                             // | || [A.1] PIN_H15C4F||
        + PLAYTEST_FLOOR5_HEADERS.len() + PLAYTEST_FLOOR6_HEADERS.len()                                              // | || [A.1] PIN_H15C56||
        == PLAYTEST_REV5_C_HEADER_TOTAL                                                                              // | || [A.1] PIN_H15C5 ||
);                                                                                                                   // | || [A.1] PIN_H15D  ||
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
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Playtest Self-Audit Probe) | Z=0 AUDIT ]------------+ || [A.2] Z=0 BOX   ||
// || | DOC: WHAT - Verifies 62-col status card, 48/256 DAG, origin format, resonance hubs & bad C-header rejection.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees preflight catches formatter, resonance, or envelope drift before reading disk files.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs playtest_self_audit() purely in memory with zero disk writes and returns Result<(), &str>.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (Ok(())) | 0=AWAIT (preflight idle) | -1=ROLLBACK (Err(msg)) | NULL=HALT (card!=62)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Pure In-Memory Preflight Self-Audit & Fault-Inversion Sensor ]------------------------------------- | || [A.2.1] SELF_AU ||
/** Verifies status card geometry (`62` chars per line), viewports, origin format & C envelopes. */                  // | || [A.2] DOC_SA    ||
pub fn playtest_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    let card = format_playtest_card(true, true, true, true, 10, true);                                               // | || [A.2] SA_C1     ||
    if !card.lines().all(|l| l.len() == PLAYTEST_CARD_WIDTH) {                                                       // | || [A.2] SA_C1W1   ||
        return Err("playtest self-audit: card width != 62");                                                         // | || [A.2] SA_C1W2   ||
    }                                                                                                                // | || [A.2] SA_C1WE   ||
    if !card.contains("READY (+1:PROCEED)") { return Err("playtest self-audit: READY missing"); }                    // | || [A.2] SA_C1R    ||
    if check_eight_bit_dag() != Some(48) { return Err("playtest self-audit: DAG != 48"); }                           // | || [A.2] SA_DAG    ||
    if check_c_header_envelope(b"not a header").is_ok() {                                                            // | || [A.2] SA_CH1    ||
        return Err("playtest self-audit: C header fault escaped");                                                   // | || [A.2] SA_CH2    ||
    }                                                                                                                // | || [A.2] SA_CHE    ||
    let zone = omnicode_track0::scan::SourceZone::TabletInnerAndGutter;                                              // | || [A.2] SA_ZN     ||
    let orig = SourceOrigin::tablet_row(zone, 3, 3, 1, 69);                                                          // | || [A.2] SA_ORG    ||
    if fmt_origin(&orig) != "B3/R3.1:L69 [inner+gutter]" {                                                           // | || [A.2] SA_ORGC1  ||
        return Err("playtest self-audit: origin format drifted");                                                    // | || [A.2] SA_ORGC2  ||
    }                                                                                                                // | || [A.2] SA_ORGC3  ||
    if !check_silicon_resonance() { return Err("playtest self-audit: silicon bounds drifted"); }                     // | || [A.2] SA_SIL    ||
    if !check_scan_resonance() { return Err("playtest self-audit: scan hub drifted"); }                              // | || [A.2] SA_SCN    ||
    if !check_trit_resonance() { return Err("playtest self-audit: trit hub drifted"); }                              // | || [A.2] SA_TRT    ||
    if !check_registers_resonance() { return Err("playtest self-audit: registers hub drifted"); }                    // | || [A.2] SA_REG    ||
    if !check_sentinel_resonance(&SentinelTable::canonical()) {                                                      // | || [A.2] SA_SN1    ||
        return Err("playtest self-audit: sentinel dispatch drifted");                                                // | || [A.2] SA_SN2    ||
    }                                                                                                                // | || [A.2] SA_SN3    ||
    if BEDROCK_MODULE_ID != "omnicode.track0.bedrock" {                                                              // | || [A.2] SA_ID1    ||
        return Err("playtest self-audit: bedrock ID drifted");                                                       // | || [A.2] SA_ID2    ||
    }                                                                                                                // | || [A.2] SA_ID3    ||
    bedrock_self_audit()                                                                                             // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Four-Section Ontological Unit Tests | AUDIT --> CLOSING ]-------------------------+ || [A.3] Z=0 BOX   ||
// || | DOC: WHAT - Runs all 4 ontological unit sections (Always Pass, Never Fail, Invariants & Emergence).             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms formatters, card width=62, 30id/62hdr summary & C-header fault rejection under cargo test. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Executes 4 #[test] functions inside #[cfg(test)] mod tests without touching workspace files.        | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4/4 tests pass) | 0=AWAIT (filtered run) | -1=ROLLBACK (assert fail) | NULL=HALT (Wire)| || [A.3] T4_COND   ||
// || | ---[ A.3.1: Four-Section Ontological Unit Test Bench (#[cfg(test)] mod tests) ]-------------------------------- | || [A.3.1] SUITE   ||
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
        assert!(check_registers_resonance());                                                                        // | || [A.3] T1_A4R    ||
        assert!(check_sentinel_resonance(&SentinelTable::canonical()));                                              // | || [A.3] T1_A5     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Fault Inversion on Bad Cards & Non-143 Omni / C-Header Envelopes)                      // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_playtest_sec2_never_fail_card_fault_and_bad_envelope() {                                                 // | || [A.3] T2_FN     ||
        let bad_card = format_playtest_card(false, true, true, true, 9, false);                                      // | || [A.3] T2_C      ||
        assert!(bad_card.contains("FAULT (-1:ROLLBACK)"));                                                           // | || [A.3] T2_A1     ||
        assert!(bad_card.lines().all(|l| l.len() == PLAYTEST_CARD_WIDTH));                                           // | || [A.3] T2_A2     ||
        assert!(check_five_block_envelope(b"incomplete").is_err());                                                  // | || [A.3] T2_A3     ||
        assert!(check_c_header_envelope(b"// BLOCK 1:\nshort\n").is_err());                                          // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Uniform 62-Col Card Geometry, 32id, 67 hdr & 10/10 Trap Verdict)                       // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_playtest_sec3_invariants_card_width_62() {                                                               // | || [A.3] T3_FN     ||
        let card = format_playtest_card(true, true, true, true, 10, true);                                           // | || [A.3] T3_C      ||
        assert!(card.is_ascii());                                                                                    // | || [A.3] T3_A1     ||
        assert!(card.contains("READY (+1:PROCEED)"));                                                                // | || [A.3] T3_A2     ||
        assert!(card.contains("13s | 27r | 40id | 10/10 traps | 6 omni | 103hdr"));                                  // | || [A.3] T3_A3     ||
        assert!(card.lines().all(|l| l.len() == PLAYTEST_CARD_WIDTH));                                               // | || [A.3] T3_A4     ||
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
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] Z=0 BOX   ||
// || | DOC: WHAT - Binds playtest_abi 1-layer-up to tests/system/bedrock/bedrock.rs & publishes DAR_MAP 1..4.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Routes schema, Fl 0..3 header, error ledger & trap regressions cleanly to Track 0 DAR trunks.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Maps 4-Signal Quad (0xF6/0xF5/0xF4/0xF3) and 4 DAR_MAP pointers across A.1..A.4 cleanly.            | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (system parity green) | 0=AWAIT (hold) | -1=ROLLBACK (0xF4 diff) | NULL=HALT (0xF3)     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/0xFB RBK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (include/error_codes.toml T0.F0..F5) ]---------------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=playtest_abi:O.3  | res=R20 | code=T0.F0.PRELUDE.ERR_TWIN_WING_SEAL | 0xF3          | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=playtest_abi:B.1  | res=R10 | code=T0.F1.CHASSIS.ERR_INCOHERENT_MASK | 0xF9         | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=playtest_abi:B.2  | res=R15 | code=T0.F0.PRELUDE.ERR_INCOHERENT_MASK | 0xF9         | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=system/bedrock.rs | res=R5  | code=T0.F1.CHASSIS.ERR_FLOOR1_SEAL_BREACH | 0xF3      | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 playtest bench outcomes into a single VALID + SOUND Proof Sheet for Block 5.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms 10 static pins, self-audit, 4 unit tests & DAR map converge before main() runs checks.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes PROOF_SHEET state bound directly to C.3 PROOF_CARD and C.1 is_playtest_ready().           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies card geometry, 28-schema tables, Fl 0..4A C envelopes & 10 traps before CLI.  : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: Hosted rust_bin DAR cell locking 10 const pins, in-memory self-audit,   : || [A.6] ENGINE    ||
// ||   :   4-section unit tests, 4-Signal Quad & DAR_MAP before AUDIT --> CLOSING clears main().                       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_bin | domain=verify | subsystems=2 | archetype=rust_qa_bench | verify=static_pins  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=4_sections | static_asserts=10 | self_audit=true | unit_tests=4 | four_sections=true: || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | signal_triad=true | signal_quad=true | t4_tripwires=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ t4_conditions=true | proof_sheet=true | dar_table=true | dar_cell=true                       : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true                                                          : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_bin | role=cli_verifier | AUDIT --> CLOSING) | Z=0 T4 PORT ]-----------------+ || [C.0] INDEX     ||
// || | - [class]   rust_bin     : Hosted Track 0 live playtest closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).       | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: is_playtest_ready(), playtest_status() & main() running 28-schema/Fl-0..4A checks.   | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD binding B.1..B.2 + A.5 Proof Sheet & PLAYTEST_MODULE_ID identity seal.    | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; ExitCode(1) on fault) & @closing_contract.            | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Lamentations 1:12 Triadic 3rd Key.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe, Status Handshake & CLI Entrypoint | Z=+1 EXECUTION ]--------------------+ || [C.1] Z=0 BOX   ||
// || | DOC: WHAT - Exposes is_playtest_ready(), playtest_status() and main() orchestrating live Track 0 verification.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives operators and tests/system/bedrock/bedrock.rs one deterministic live provenance report.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Runs preflight playtest_self_audit() before delegating to Block 3 run_live_playtest(&root).         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Readiness Probes & Audit-Gated Live CLI Entrypoint ]----------------------------------------------- | || [C.1.1] EXEC    ||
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
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] Z=0 BOX   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI CLI exit codes.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Distinguishes clean +1:PROCEED passes from 0:AWAIT holds, -1:ROLLBACK diffs & NULL:HALT aborts.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps every exit across 256-DAG, 28 schemas, 10 traps, 6 omni, 57 Fl 0..4A hdrs & 12 error shards.   | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 256-DAG + 28 schemas + 10/10 traps + 6 omni + 57 hdr + 12 shards green -> 0 )   | || [C.2] +1 OK     ||
// || | - await_0       : 0:AWAIT     ( Playtest preflight ready at t=0 waiting on operator Track 0 root argument )     | || [C.2]  0 AWAIT  ||
// || | - rollback_neg1 : -1:ROLLBACK ( Schema diff, C-header skew, or missed trap returns ExitCode(1) cleanly )        | || [C.2] -1 BRAKE  ||
// || | - halt_null     : NULL:HALT   ( Preflight self-audit failure locks binary before reading any disk path )        | || [C.2] NULL HALT ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across CLI card/exit.  | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card & Canonical Track 0 Playtest Witness Identity Seal | Z=0 RECORD ]------------------+ || [C.3] Z=0 BOX   ||
// || | DOC: WHAT - Records PROOF_CARD binding B.1..B.2 + A.5 Proof Sheet & publishes PLAYTEST_MODULE_ID identity seal. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives system tests and Track 0 registries one canonical module identity matching Block 1 @id.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Binds PROOF_CARD summary & exports PLAYTEST_MODULE_ID verified by Block 4 A.3 Section 4.            | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                                   | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | CARD=62col | BATONS=[tests/system/bedrock/bedrock.rs, verify/registry.toml]   | || [C.3] PC_BAT    ||
// || | ---[ C.3.1: Canonical Playtest Witness Module Identity Seal ]-------------------------------------------------- | || [C.3.1] SEAL    ||
/** Canonical identifier for the Track 0 playtest witness binary. */                                                 // | || [C.3] DOC_ID    ||
pub const PLAYTEST_MODULE_ID: &str = "omnicode.track0.verify.playtest_abi";                                          // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (28 schemas, 57 Fl 0..4A hdrs, 12 shards/375 err & 10 traps OK).   : || [C.4] LAW_1     ||
// ||   : @closing_contract class=rust_bin | archetype=rust_closing | role=cli_verifier | readiness_probe=true          : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ module_id=true | t4_state=+1:PROCEED | t4_positions=4 | double_rail=true                   : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ triple_rail=true | proof_bound=true | lifecycle=main_exec | commit_mode=pass_on            : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ witness_states=4 | third_key=true | no_leak=true                                           : || [C.4] CONTR_4   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Runs one clear live witness checking all 28 data schemas, 57 Fl 0..4A hdrs & 10 traps. : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Exposes is_playtest_ready(), playtest_status(), PLAYTEST_MODULE_ID &     : || [C.5] ENGINE    ||
// ||   :   main() -> ExitCode verifying 28 schemas, 6 omni, 57 Fl 0..4A Rev 5 headers & 12-shard 375-code register.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 28 schemas, 57 Fl 0..4A hdrs, 6 omni & 10 traps clear -> 0.  : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; preflight ready at t=0 awaiting Track 0 root argument.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; schema diff, envelope error, or missed trap exits 1 cleanly.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; preflight self-audit fault locks CLI prior to disk access.       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Lamentations 1:12 (open:WEB) [C83.157[0++00]]                                            : || [Z:-1] 3RD KEY  ||
// ||   :   "Is it nothing to you, all you who pass by? Look, and see if there be any sorrow like my sorrow, which is   : || [Z:-1] VERSE    ||
// ||   :    brought on me, With which Yahweh has afflicted [me] in the day of his fierce anger."                       : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
