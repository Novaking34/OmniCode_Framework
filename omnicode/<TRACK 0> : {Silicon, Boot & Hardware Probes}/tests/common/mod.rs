// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Shared 4-Tier Verification Harness: Fixtures & Probes         | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/common/mod.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track0.tests.common                                                                     | || [M.2] IDENTITY  ||
// || | @group         track0.tests.common                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 5 - Shared 4-Tier Verification Common Harness                                      | || [M.2] LAYER     ||
// || | @archetype     verification | shared_test_harness                                                               | || [M.2] KIND      ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-23                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Verification Floor                                                              | || [M.4] SYSTEM    ||
// || | @role          Centralize 40 Schema Pairs, 6 Omni Envelopes, 103-Header Registry Loader & C/C++ Probes          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Shared 4-Tier Verification Support)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only (temp-exe cleanup on return)                                      | || [M.5] CHASSIS   ||
// || | @scale         40 data schema pairs, 6 omni envelopes, 103 registry headers & PID+seq C/C++ probe cleanup       | || [M.5] SCALE     ||
// || | @seams         used_by: tests/{functional,unit,integrated,system}/main.rs                                       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Zero external test crates; strict -I include/ -Wall -Wextra -Wpedantic -Werror C/C++ builds.  | || [M.6] INVAR 2   ||
// || |                3. Enforces Option A 143-col geometry, 4 schema twins, 6 omni files & atomic probe cleanup.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv John 19:35                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "And he that saw it bare record, and his record is true: and he knoweth that he saith true, that ye might   : || [Z:-1] ANCHOR   ||
// ||   :    believe." [C110.130[00+00]]                                                                                : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Proverbs 16:13                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Righteous lips are the delight of kings. They value one who speaks the truth."                             : || [Z:-1] LIGHT    ||
// ||   : @principle     Shared test harness enforces uniform weights, 143-col envelopes, and clean C/C++ probes        : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5eda884749db89f3abebf692:dd0528351a1df377b2a688880e1e154e4f32a5dbbb8eb7f1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Gives all four Track 0 test tiers one dependable workbench for loading files,        : || [Z:-1] HUMAN    ||
// ||   :     checking 143-col blueprints, finding the playtester, and running real C/C++ compiler checks cleanly.      : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Centralizes TRACK0_DATA_SCHEMA_PAIRS, TRACK0_BEDROCK_OMNI_FILES,      : || [Z:-1] ENGINE   ||
// ||   :     strict Option A envelope calipers, and atomic PID+counter C/C++ compiler cleanup in std::env::temp_dir.   : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Imports, Schema Tables & Counter                   || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Std | O.2 Bedrock API | O.3 Tables & Counter | O.4 Harness ID | O.5 Model | O.6 Posture          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation, Lint Gate & Hosted Standard Imports | Z=0 MACHINE SURFACE ]----------------------+ || [O.1] Z=0 BOX   ||
/*! Shared helpers across Track 0 Tier-1..Tier-4 verification suites. */                                             // | || [O.1] DOC_M1    ||
#![allow(dead_code)]                                                                                                 // | || [O.1] ALLOW_DC  ||
use core::fmt::Write as _;                                                                                           // | || [O.1] USE_FMT   ||
use std::collections::BTreeSet;                                                                                      // | || [O.1] USE_BSET  ||
use std::fs;                                                                                                         // | || [O.1] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PB    ||
use std::process::{self, Command};                                                                                   // | || [O.1] USE_PROC  ||
use std::sync::atomic::{AtomicUsize, Ordering};                                                                      // | || [O.1] USE_ATOM  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Track 0 Scanner Validator Import | Z=0 FIREWALL ]------------------------------------------------------+ || [O.2] Z=0 BOX   ||
use omnicode_track0::scan::validate_ascii;                                                                           // | || [O.2] USE_SCN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Canonical Four Data Schema Pairs, Six Omni Envelopes & Probe Counter | Z=0 BOUNDS ]--------------------+ || [O.3] Z=0 BOX   ||
/** Monotonic sequence suffix preventing temporary C binary collisions. */                                           // | || [O.3] DOC_SEQ   ||
static PROBE_SEQ: AtomicUsize = AtomicUsize::new(1);                                                                 // | || [O.3] STAT_SEQ  ||
/** Default freshness reuse ceiling for out-of-source Track 0 C-probe batons. */                                     // | || [O.3] DOC_BMX   ||
const C_PROBE_BATON_MAX_REUSES: u32 = 12;                                                                            // | || [O.3] STAT_BMX  ||
const FNV64_OFF_A: u64 = 0xcbf2_9ce4_8422_2325;                                                                      // | || [O.3] FNV_OA    ||
const FNV64_OFF_B: u64 = 0x8422_2325_cbf2_9ce4;                                                                      // | || [O.3] FNV_OB    ||
const FNV64_PRIME: u64 = 0x0000_0100_0000_01b3;                                                                      // | || [O.3] FNV_PR    ||
/** All forty-three Track 0 `.toml` and `.tablet` schema pairs (`data/` and `config/`). */                           // | || [O.3] DOC_PAIRS ||
pub const TRACK0_DATA_SCHEMA_PAIRS: [(&str, &str); 43] = [                                                           // | || [O.3] PAIRS_1   ||
    ("data/registry.toml", "data/registry.tablet"),                                                                  // | || [O.3] PAIRS_0   ||
    ("data/abi/sentinels/sentinels.toml", "data/abi/sentinels/sentinels.tablet"),                                    // | || [O.3] PAIRS_2   ||
    ("data/abi/registers/registers.toml", "data/abi/registers/registers.tablet"),                                    // | || [O.3] PAIRS_3   ||
    ("data/abi/trit/trit.toml", "data/abi/trit/trit.tablet"),                                                        // | || [O.3] PAIRS_3B  ||
    ("data/abi/chassis/chassis.toml", "data/abi/chassis/chassis.tablet"),                                            // | || [O.3] PAIRS_3C  ||
    ("data/abi/asm_codes/asm_codes.toml", "data/abi/asm_codes/asm_codes.tablet"),                                    // | || [O.3] PAIRS_3D  ||
    ("data/abi/prelude/prelude.toml", "data/abi/prelude/prelude.tablet"),                                            // | || [O.3] PAIRS_3E  ||
    ("data/abi/scan/scan.toml", "data/abi/scan/scan.tablet"),                                                        // | || [O.3] PAIRS_3F  ||
    ("data/abi/integrity/integrity.toml", "data/abi/integrity/integrity.tablet"),                                    // | || [O.3] PAIRS_3FB ||
    ("data/abi/time/time.toml", "data/abi/time/time.tablet"),                                                        // | || [O.3] PAIRS_3FC ||
    ("data/abi/std/std.toml", "data/abi/std/std.tablet"),                                                            // | || [O.3] PAIRS_3FD ||
    ("data/abi/vault/vault.toml", "data/abi/vault/vault.tablet"),                                                    // | || [O.3] PAIRS_3FE ||
    ("data/abi/isa/isa.toml", "data/abi/isa/isa.tablet"),                                                            // | || [O.3] PAIRS_3FF ||
    (                                                                                                                // | || [O.3] PAIRS_3G1 ||
        "data/abi/capabilities/capabilities.toml",                                                                   // | || [O.3] PAIRS_3G2 ||
        "data/abi/capabilities/capabilities.tablet",                                                                 // | || [O.3] PAIRS_3G3 ||
    ),                                                                                                               // | || [O.3] PAIRS_3G4 ||
    ("data/abi/fs/fs.toml", "data/abi/fs/fs.tablet"),                                                                // | || [O.3] PAIRS_3G5 ||
    (                                                                                                                // | || [O.3] PAIRS_3E1 ||
        "data/abi/embodiment/embodiment.toml",                                                                       // | || [O.3] PAIRS_3E2 ||
        "data/abi/embodiment/embodiment.tablet",                                                                     // | || [O.3] PAIRS_3E3 ||
    ),                                                                                                               // | || [O.3] PAIRS_3E4 ||
    ("data/abi/sabbath/sabbath.toml", "data/abi/sabbath/sabbath.tablet"),                                            // | || [O.3] PAIRS_3SB ||
    (                                                                                                                // | || [O.3] PAIRS_3Q1 ||
        "data/abi/quarantine/quarantine.toml",                                                                       // | || [O.3] PAIRS_3Q2 ||
        "data/abi/quarantine/quarantine.tablet",                                                                     // | || [O.3] PAIRS_3Q3 ||
    ),                                                                                                               // | || [O.3] PAIRS_3Q4 ||
    ("data/abi/landmarks/landmarks.toml", "data/abi/landmarks/landmarks.tablet"),                                    // | || [O.3] PAIRS_3H  ||
    ("data/abi/readers/readers.toml", "data/abi/readers/readers.tablet"),                                            // | || [O.3] PAIRS_3I  ||
    ("data/abi/bedrock/bedrock.toml", "data/abi/bedrock/bedrock.tablet"),                                            // | || [O.3] PAIRS_3J  ||
    (                                                                                                                // | || [O.3] PAIRS_4A  ||
        "data/profiles/elasticity_tiers/elasticity_tiers.toml",                                                      // | || [O.3] PAIRS_4B  ||
        "data/profiles/elasticity_tiers/elasticity_tiers.tablet",                                                    // | || [O.3] PAIRS_4C  ||
    ),                                                                                                               // | || [O.3] PAIRS_4D  ||
    (                                                                                                                // | || [O.3] PAIRS_5A  ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.toml",                                            // | || [O.3] PAIRS_5B  ||
        "data/profiles/host_inspiron_16_5640/host_inspiron_16_5640.tablet",                                          // | || [O.3] PAIRS_5C  ||
    ),                                                                                                               // | || [O.3] PAIRS_5D  ||
    (                                                                                                                // | || [O.3] PAIRS_6A  ||
        "config/bedrock_config/bedrock_config.toml",                                                                 // | || [O.3] PAIRS_6B  ||
        "config/bedrock_config/bedrock_config.tablet",                                                               // | || [O.3] PAIRS_6C  ||
    ),                                                                                                               // | || [O.3] PAIRS_6D  ||
    ("data/abi/error_codes/prelude.toml", "data/abi/error_codes/prelude.tablet"),                                    // | || [O.3] PAIRS_7A  ||
    ("data/abi/error_codes/chassis.toml", "data/abi/error_codes/chassis.tablet"),                                    // | || [O.3] PAIRS_7B  ||
    (                                                                                                                // | || [O.3] PAIRS_7C1 ||
        "data/abi/error_codes/sentinels.toml",                                                                       // | || [O.3] PAIRS_7C2 ||
        "data/abi/error_codes/sentinels.tablet",                                                                     // | || [O.3] PAIRS_7C3 ||
    ),                                                                                                               // | || [O.3] PAIRS_7C4 ||
    ("data/abi/error_codes/scan.toml", "data/abi/error_codes/scan.tablet"),                                          // | || [O.3] PAIRS_7D  ||
    ("data/abi/error_codes/trit.toml", "data/abi/error_codes/trit.tablet"),                                          // | || [O.3] PAIRS_7E  ||
    (                                                                                                                // | || [O.3] PAIRS_7E1 ||
        "data/abi/error_codes/integrity.toml",                                                                       // | || [O.3] PAIRS_7E2 ||
        "data/abi/error_codes/integrity.tablet",                                                                     // | || [O.3] PAIRS_7E3 ||
    ),                                                                                                               // | || [O.3] PAIRS_7E4 ||
    ("data/abi/error_codes/time.toml", "data/abi/error_codes/time.tablet"),                                          // | || [O.3] PAIRS_7E5 ||
    ("data/abi/error_codes/std.toml", "data/abi/error_codes/std.tablet"),                                            // | || [O.3] PAIRS_7E6 ||
    ("data/abi/error_codes/vault.toml", "data/abi/error_codes/vault.tablet"),                                        // | || [O.3] PAIRS_7E7 ||
    (                                                                                                                // | || [O.3] PAIRS_7F1 ||
        "data/abi/error_codes/registers.toml",                                                                       // | || [O.3] PAIRS_7F2 ||
        "data/abi/error_codes/registers.tablet",                                                                     // | || [O.3] PAIRS_7F3 ||
    ),                                                                                                               // | || [O.3] PAIRS_7F4 ||
    ("data/abi/error_codes/isa.toml", "data/abi/error_codes/isa.tablet"),                                            // | || [O.3] PAIRS_7F5 ||
    (                                                                                                                // | || [O.3] PAIRS_7G1 ||
        "data/abi/error_codes/capabilities.toml",                                                                    // | || [O.3] PAIRS_7G2 ||
        "data/abi/error_codes/capabilities.tablet",                                                                  // | || [O.3] PAIRS_7G3 ||
    ),                                                                                                               // | || [O.3] PAIRS_7G4 ||
    ("data/abi/error_codes/fs.toml", "data/abi/error_codes/fs.tablet"),                                              // | || [O.3] PAIRS_7G5 ||
    (                                                                                                                // | || [O.3] PAIRS_7E8 ||
        "data/abi/error_codes/embodiment.toml",                                                                      // | || [O.3] PAIRS_7E9 ||
        "data/abi/error_codes/embodiment.tablet",                                                                    // | || [O.3] PAIRS_7EA ||
    ),                                                                                                               // | || [O.3] PAIRS_7EB ||
    ("data/abi/error_codes/sabbath.toml", "data/abi/error_codes/sabbath.tablet"),                                    // | || [O.3] PAIRS_7SB ||
    (                                                                                                                // | || [O.3] PAIRS_7Q1 ||
        "data/abi/error_codes/quarantine.toml",                                                                      // | || [O.3] PAIRS_7Q2 ||
        "data/abi/error_codes/quarantine.tablet",                                                                    // | || [O.3] PAIRS_7Q3 ||
    ),                                                                                                               // | || [O.3] PAIRS_7Q4 ||
    ("data/abi/error_codes/landmarks.toml", "data/abi/error_codes/landmarks.tablet"),                                // | || [O.3] PAIRS_7LM ||
    ("data/abi/error_codes/readers.toml", "data/abi/error_codes/readers.tablet"),                                    // | || [O.3] PAIRS_7H  ||
    ("data/abi/error_codes/bedrock.toml", "data/abi/error_codes/bedrock.tablet"),                                    // | || [O.3] PAIRS_7I  ||
];                                                                                                                   // | || [O.3] PAIRS_END ||
/** Canonical Wave-D active Track 0 header count pinned in `include/registry.toml`. */                               // | || [O.3] DOC_H103  ||
pub const EXPECTED_TRACK0_HEADER_COUNT: usize = 103;                                                                 // | || [O.3] HDR_103   ||
/** Canonical Rank-0 schema pair count pinned in `data/registry.toml`. */                                            // | || [O.3] DOC_P43   ||
pub const EXPECTED_TRACK0_SCHEMA_PAIR_COUNT: usize = 43;                                                             // | || [O.3] PAIR_43   ||
/** All six paired Option A `.tape` and `.omni` bedrock specifications under `bedrock/omni/`. */                     // | || [O.3] DOC_OMNI  ||
pub const TRACK0_BEDROCK_OMNI_FILES: [&str; 6] = [                                                                   // | || [O.3] OMNI_1    ||
    "bedrock/omni/tablet_reader/tablet_reader.tape",                                                                 // | || [O.3] OMNI_2    ||
    "bedrock/omni/tablet_reader/tablet_reader.omni",                                                                 // | || [O.3] OMNI_3    ||
    "bedrock/omni/bedrock/bedrock.tape",                                                                             // | || [O.3] OMNI_4    ||
    "bedrock/omni/bedrock/bedrock.omni",                                                                             // | || [O.3] OMNI_5    ||
    "bedrock/omni/scan/scan.tape",                                                                                   // | || [O.3] OMNI_6    ||
    "bedrock/omni/scan/scan.omni",                                                                                   // | || [O.3] OMNI_7    ||
];                                                                                                                   // | || [O.3] OMNI_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Canonical Shared Harness Identifier | Z=0 SURFACE ]----------------------------------------------------+ || [O.4] Z=0 BOX   ||
/** Canonical module identifier for Track 0 shared test helpers. */                                                  // | || [O.4] DOC_ID    ||
pub const TRACK0_TEST_COMMON_ID: &str = "omnicode.track0.tests.common";                                              // | || [O.4] COMMON_ID ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps fixture paths, 143-col envelope rules, and compiler helpers in one toolbox.      : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Exposes schema/omni constants and atomic temp-exe probe counters.       : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture hosted_std=true|zero_deps=true|temp_exe_cleanup=true                                          : || [Z:-1] PROMISE  ||
// ||   : 4 schema pairs, 6 omni paths, and atomic PID+seq counter staged; entering Block 3 verification helpers.       : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | Fixtures, 143-Col Envelopes & C/C++ Runner                  || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Paths & Disk Reads | [B.2] Envelope Calipers | [B.3] Playtest & C/C++ Probe Runner     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Shared Harness Cogs | Z=0 NAVIGATION MAP ]----------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Track Root, Header Root & Disk Byte Loaders (`track0_root`, `track0_include_dir`, `...file`) | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Shared 5-Block & Strict Option A 143-Col Omni Envelope Calipers                              | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Playtest Binary Locator & Clean Temporary GCC/G++ Parity/Orchestrator Runners                | || [B.0] COG_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Track Root Resolvers & Fixture Reader | Z=0 COGS ]--------------------------------------------+ || [B.1] Z=0 BOX   ||
/** Returns `<TRACK 0> : {Silicon, Boot & Hardware Probes}` root directory. */                                       // | || [B.1] DOC_RT    ||
pub fn track0_root() -> PathBuf {                                                                                    // | || [B.1] FN_RT     ||
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))                                                                        // | || [B.1] RT_BODY   ||
}                                                                                                                    // | || [B.1] FN_RTE    ||
/** Returns the Track 0 separated C/C++ header directory (`include/`). */                                            // | || [B.1] DOC_INC   ||
pub fn track0_include_dir() -> PathBuf {                                                                             // | || [B.1] FN_INC    ||
    track0_root().join("include")                                                                                    // | || [B.1] INC_BODY  ||
}                                                                                                                    // | || [B.1] FN_INCE   ||
/** Reads any relative file under `<TRACK 0>` into a byte vector cleanly. */                                         // | || [B.1] DOC_FL    ||
pub fn track0_file(rel: &str) -> Vec<u8> {                                                                           // | || [B.1] FN_FL     ||
    let path = track0_root().join(rel);                                                                              // | || [B.1] FL_P      ||
    fs::read(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))                             // | || [B.1] FL_RD     ||
}                                                                                                                    // | || [B.1] FN_FLE    ||
/** Parses `include/registry.toml` `[[headers]]` into `include/bedrock/`-relative paths cleanly. */                  // | || [B.1] DOC_REGH  ||
pub fn load_registry_bedrock_headers() -> BTreeSet<String> {                                                         // | || [B.1] FN_REGH   ||
    let raw = track0_file("include/registry.toml");                                                                  // | || [B.1] RGH_RD    ||
    let text = validate_ascii(&raw)                                                                                  // | || [B.1] RGH_ASC1  ||
        .unwrap_or_else(|e| panic!("include/registry.toml non-ASCII: {e:?}"));                                       // | || [B.1] RGH_ASC2  ||
    let mut in_headers = false;                                                                                      // | || [B.1] RGH_INH   ||
    let mut headers = BTreeSet::new();                                                                               // | || [B.1] RGH_SEEN  ||
    for raw_line in text.split('\n') {                                                                               // | || [B.1] RGH_LP    ||
        let code = raw_line.split('#').next().unwrap_or("").trim();                                                  // | || [B.1] RGH_COD   ||
        if code.is_empty() { continue; }                                                                             // | || [B.1] RGH_EMP   ||
        if code.starts_with('[') {                                                                                   // | || [B.1] RGH_SEC1  ||
            in_headers = code == "[[headers]]";                                                                      // | || [B.1] RGH_SEC2  ||
            continue;                                                                                                // | || [B.1] RGH_SEC3  ||
        }                                                                                                            // | || [B.1] RGH_SECE  ||
        if !in_headers { continue; }                                                                                 // | || [B.1] RGH_SKIP  ||
        if let Some(rest) = code.strip_prefix("path")                                                                // | || [B.1] RGH_P1    ||
            && let Some(val) = rest.trim_start().strip_prefix('=')                                                   // | || [B.1] RGH_P2    ||
        {                                                                                                            // | || [B.1] RGH_P3    ||
            let q = val.trim();                                                                                      // | || [B.1] RGH_Q     ||
            assert!(q.starts_with('"') && q.ends_with('"') && q.len() >= 2, "bad path: {q}");                        // | || [B.1] RGH_QA    ||
            let full = &q[1..q.len() - 1];                                                                           // | || [B.1] RGH_FUL   ||
            let rel = full.strip_prefix("bedrock/")                                                                  // | || [B.1] RGH_REL1  ||
                .unwrap_or_else(|| panic!("expected bedrock/ prefix in registry: {full}"));                          // | || [B.1] RGH_REL2  ||
            assert!(rel.ends_with(".h"), "expected .h header path in registry: {full}");                             // | || [B.1] RGH_EXT   ||
            assert!(headers.insert(rel.to_owned()), "duplicate header in registry: {full}");                         // | || [B.1] RGH_DUP   ||
        }                                                                                                            // | || [B.1] RGH_PE    ||
    }                                                                                                                // | || [B.1] RGH_LPE   ||
    assert_eq!(headers.len(), EXPECTED_TRACK0_HEADER_COUNT, "include/registry.toml header drift");                   // | || [B.1] RGH_LEN   ||
    headers                                                                                                          // | || [B.1] RGH_RET   ||
}                                                                                                                    // | || [B.1] FN_REGHE  ||
/** Parses `data/registry.toml` `[[schema_pairs]]` into `(toml, tablet)` path pairs cleanly. */                      // | || [B.1] DOC_REGP  ||
pub fn load_registry_schema_pairs() -> BTreeSet<(String, String)> {                                                  // | || [B.1] FN_REGP   ||
    let raw = track0_file("data/registry.toml");                                                                     // | || [B.1] RGP_RD    ||
    let text = validate_ascii(&raw)                                                                                  // | || [B.1] RGP_ASC1  ||
        .unwrap_or_else(|e| panic!("data/registry.toml non-ASCII: {e:?}"));                                          // | || [B.1] RGP_ASC2  ||
    let mut in_pairs = false;                                                                                        // | || [B.1] RGP_INP   ||
    let mut cur_toml: Option<String> = None;                                                                         // | || [B.1] RGP_CTM   ||
    let mut cur_tab: Option<String> = None;                                                                          // | || [B.1] RGP_CTB   ||
    let mut pairs = BTreeSet::new();                                                                                 // | || [B.1] RGP_SET   ||
    let mut flush = |tm: &mut Option<String>, tb: &mut Option<String>| {                                             // | || [B.1] RGP_FLS   ||
        if let (Some(t), Some(b)) = (tm.take(), tb.take()) {                                                         // | || [B.1] RGP_FL1   ||
            assert!(t.ends_with(".toml") && b.ends_with(".tablet"), "bad pair: {t} / {b}");                          // | || [B.1] RGP_FL2   ||
            assert!(pairs.insert((t.clone(), b.clone())), "duplicate pair in registry: {t}");                        // | || [B.1] RGP_FL3   ||
        }                                                                                                            // | || [B.1] RGP_FLE   ||
    };                                                                                                               // | || [B.1] RGP_FLC   ||
    for raw_line in text.split('\n') {                                                                               // | || [B.1] RGP_LP    ||
        let code = raw_line.split('#').next().unwrap_or("").trim();                                                  // | || [B.1] RGP_COD   ||
        if code.is_empty() { continue; }                                                                             // | || [B.1] RGP_EMP   ||
        if code.starts_with('[') {                                                                                   // | || [B.1] RGP_SEC1  ||
            if in_pairs { flush(&mut cur_toml, &mut cur_tab); }                                                      // | || [B.1] RGP_SEC2  ||
            in_pairs = code == "[[schema_pairs]]";                                                                   // | || [B.1] RGP_SEC3  ||
            continue;                                                                                                // | || [B.1] RGP_SEC4  ||
        }                                                                                                            // | || [B.1] RGP_SECE  ||
        if !in_pairs { continue; }                                                                                   // | || [B.1] RGP_SKIP  ||
        for (key, slot) in [("toml", &mut cur_toml), ("tablet", &mut cur_tab)] {                                     // | || [B.1] RGP_KV    ||
            if let Some(rest) = code.strip_prefix(key)                                                               // | || [B.1] RGP_K1    ||
                && let Some(val) = rest.trim_start().strip_prefix('=')                                               // | || [B.1] RGP_K2    ||
            {                                                                                                        // | || [B.1] RGP_K3    ||
                let q = val.trim();                                                                                  // | || [B.1] RGP_Q     ||
                assert!(q.starts_with('"') && q.ends_with('"') && q.len() >= 2, "bad val: {q}");                     // | || [B.1] RGP_QA    ||
                *slot = Some(q[1..q.len() - 1].to_owned());                                                          // | || [B.1] RGP_SETV  ||
            }                                                                                                        // | || [B.1] RGP_KE    ||
        }                                                                                                            // | || [B.1] RGP_KVE   ||
    }                                                                                                                // | || [B.1] RGP_LPE   ||
    if in_pairs { flush(&mut cur_toml, &mut cur_tab); }                                                              // | || [B.1] RGP_FLX   ||
    assert_eq!(pairs.len(), EXPECTED_TRACK0_SCHEMA_PAIR_COUNT, "data/registry.toml pair drift");                     // | || [B.1] RGP_LEN   ||
    pairs                                                                                                            // | || [B.1] RGP_RET   ||
}                                                                                                                    // | || [B.1] FN_REGPE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Shared 5-Block & Option A 143-Col Envelope Calipers | Z=0 COGS ]----------------------------+ || [B.2] Z=0 BOX   ||
// Parameterized envelope scanner shared between general and strict Option A 143-col checks.                         // | || [B.2] ENV_WHY   ||
fn scan_five_block_envelope(raw: &[u8], label: &str, strict_omni_143: bool) -> usize {                               // | || [B.2] FN_SCN    ||
    let text = validate_ascii(raw).unwrap_or_else(|e| panic!("{label} non-ASCII: {e:?}"));                           // | || [B.2] SCN_ASC   ||
    let mut next_block = 1u8;                                                                                        // | || [B.2] SCN_NB    ||
    let mut non_empty = 0usize;                                                                                      // | || [B.2] SCN_NE    ||
    for (idx, raw_line) in text.split('\n').enumerate() {                                                            // | || [B.2] SCN_LP    ||
        let line_no = idx + 1;                                                                                       // | || [B.2] SCN_LN    ||
        let line = raw_line.trim_end_matches('\r');                                                                  // | || [B.2] SCN_TR    ||
        let is_sovereign = matches!(line.len(), 140 | 143)                                                           // | || [B.2] SCN_SV1   ||
            && (line.starts_with("# +===")                                                                           // | || [B.2] SCN_SV2   ||
                || line.starts_with("# ||")                                                                          // | || [B.2] SCN_SV3   ||
                || line.starts_with("# +---")                                                                        // | || [B.2] SCN_SV4   ||
                || (line.contains("# | ||") && line.ends_with("||")));                                               // | || [B.2] SCN_SV5   ||
        if strict_omni_143 && !line.is_empty() {                                                                     // | || [B.2] SCN_ST1   ||
            non_empty += 1;                                                                                          // | || [B.2] SCN_NEI   ||
            assert_eq!(line.len(), 143, "{label}:{line_no} col={}", line.len());                                     // | || [B.2] SCN_L143  ||
            assert!(is_sovereign, "{label}:{line_no} missing Option A framing");                                     // | || [B.2] SCN_FRAM  ||
            if let Some(wing_at) = line.find("# | ||") {                                                             // | || [B.2] SCN_WNG   ||
                let code_len = line[..wing_at].trim_end().len();                                                     // | || [B.2] SCN_CLEN  ||
                assert!(code_len <= 100, "{label}:{line_no} active code > 100 cols ({code_len})");                   // | || [B.2] SCN_C100  ||
            }                                                                                                        // | || [B.2] SCN_WNGE  ||
            if line.starts_with("# ||") || line.contains("# | ||") {                                                 // | || [B.2] SCN_PIL1  ||
                assert_eq!(&line.as_bytes()[122..124], b"||", "{label}:{line_no} pillar shifted");                   // | || [B.2] SCN_PIL2  ||
            }                                                                                                        // | || [B.2] SCN_PILE  ||
        } else {                                                                                                     // | || [B.2] SCN_ELS   ||
            assert!(line.len() <= 100 || is_sovereign, "{label}:{line_no} >100 ({})", line.len());                   // | || [B.2] SCN_L100  ||
            if !is_sovereign && line.contains("====") {                                                              // | || [B.2] SCN_BN1   ||
                assert!(line.len() <= 80, "{label}:{line_no} banner > 80 cols ({})", line.len());                    // | || [B.2] SCN_BN2   ||
            }                                                                                                        // | || [B.2] SCN_BNE   ||
        }                                                                                                            // | || [B.2] SCN_STE   ||
        let after_hash = line.trim_start_matches('#').trim_start();                                                  // | || [B.2] SCN_AH    ||
        let clean = after_hash.strip_prefix("||").map(str::trim_start).unwrap_or(after_hash);                        // | || [B.2] SCN_CLN   ||
        if let Some(rest) = clean.strip_prefix("BLOCK ")                                                             // | || [B.2] SCN_BLK1  ||
            && let Some(&digit) = rest.as_bytes().first()                                                            // | || [B.2] SCN_BLK2  ||
            && digit.is_ascii_digit()                                                                                // | || [B.2] SCN_BLK3  ||
            && rest.as_bytes().get(1) == Some(&b':')                                                                 // | || [B.2] SCN_BLK4  ||
        {                                                                                                            // | || [B.2] SCN_BLK5  ||
            assert_eq!(digit - b'0', next_block, "{label}:{line_no} expected BLOCK {next_block}");                   // | || [B.2] SCN_BLK6  ||
            next_block += 1;                                                                                         // | || [B.2] SCN_BLK7  ||
        }                                                                                                            // | || [B.2] SCN_BLKE  ||
    }                                                                                                                // | || [B.2] SCN_LPE   ||
    assert_eq!(next_block, 6, "{label} missing one or more BLOCK 1..5 walls");                                       // | || [B.2] SCN_ALL   ||
    if strict_omni_143 {                                                                                             // | || [B.2] SCN_OM1   ||
        assert!(non_empty > 0, "{label} cannot be empty");                                                           // | || [B.2] SCN_OM2   ||
        let has_seal = text.contains("@scripture_seal OMNI-SEAL-V2:")                                                // | || [B.2] SCN_OM3   ||
            || text.contains("@scripture_seal OMNI-SEAL-V1:");                                                       // | || [B.2] SCN_OM3+  ||
        assert!(has_seal, "{label} missing Option A V2/V1 seal");                                                    // | || [B.2] SCN_OM3A  ||
    }                                                                                                                // | || [B.2] SCN_OME   ||
    non_empty                                                                                                        // | || [B.2] SCN_RET   ||
}                                                                                                                    // | || [B.2] FN_SCNE   ||
/** Verifies ASCII, `[80, 100]` / `140|143`-col Sovereign framing, and monotonic `BLOCK 1..5`. */                    // | || [B.2] DOC_V5B   ||
pub fn verify_five_block_code_envelope(raw: &[u8], label: &str) {                                                    // | || [B.2] FN_V5B    ||
    let _ = scan_five_block_envelope(raw, label, false);                                                             // | || [B.2] V5B_CALL  ||
}                                                                                                                    // | || [B.2] FN_V5BE   ||
/** Strictly verifies Option A `143`-col `.omni`/`.tape` walls, pillars, seal & `BLOCK 1..5`. */                     // | || [B.2] DOC_VOA   ||
pub fn verify_option_a_omni_envelope(raw: &[u8], label: &str) {                                                      // | || [B.2] FN_VOA    ||
    let _ = scan_five_block_envelope(raw, label, true);                                                              // | || [B.2] VOA_CALL  ||
}                                                                                                                    // | || [B.2] FN_VOAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Playtest Binary Locator & Clean C/C++ Probe Runner | Z=0 COGS ]-------------------------------+ || [B.3] Z=0 BOX   ||
fn bytes_to_utf8_string(raw: &[u8]) -> String {                                                                      // | || [B.3] FN_UTF8   ||
    let mut out = "".to_owned();                                                                                     // | || [B.3] U8_OUT    ||
    for chunk in raw.utf8_chunks() {                                                                                 // | || [B.3] U8_LP     ||
        out.push_str(chunk.valid());                                                                                 // | || [B.3] U8_VAL    ||
        if !chunk.invalid().is_empty() { out.push('\u{FFFD}'); }                                                     // | || [B.3] U8_INV    ||
    }                                                                                                                // | || [B.3] U8_LPE    ||
    out                                                                                                              // | || [B.3] U8_RET    ||
}                                                                                                                    // | || [B.3] FN_UTF8E  ||
/** Resolves the compiled `track0_playtest` binary path if present. */                                               // | || [B.3] DOC_RPT   ||
pub fn resolve_playtest_bin() -> Option<PathBuf> {                                                                   // | || [B.3] FN_RPT    ||
    if let Some(p) = option_env!("CARGO_BIN_EXE_track0_playtest") {                                                  // | || [B.3] RPT_ENV   ||
        let path = PathBuf::from(p);                                                                                 // | || [B.3] RPT_PTH   ||
        if path.is_file() { return Some(path); }                                                                     // | || [B.3] RPT_IS    ||
    }                                                                                                                // | || [B.3] RPT_ENVE  ||
    let omnicode_root = track0_root().parent()?.to_path_buf();                                                       // | || [B.3] RPT_RT    ||
    for profile in ["debug", "release"] {                                                                            // | || [B.3] RPT_LP    ||
        let cand = omnicode_root.join("target").join(profile).join("track0_playtest");                               // | || [B.3] RPT_CND   ||
        if cand.is_file() { return Some(cand); }                                                                     // | || [B.3] RPT_FOUND ||
    }                                                                                                                // | || [B.3] RPT_LPE   ||
    None                                                                                                             // | || [B.3] RPT_NONE  ||
}                                                                                                                    // | || [B.3] FN_RPTE   ||
fn fnv1a_pair_feed(h1: &mut u64, h2: &mut u64, b: u8) {                                                              // | || [B.3] FN_FNVF   ||
    *h1 ^= u64::from(b);                                                                                             // | || [B.3] FNV_X1    ||
    *h1 = h1.wrapping_mul(FNV64_PRIME);                                                                              // | || [B.3] FNV_M1    ||
    *h2 ^= u64::from(b.wrapping_add(0x5a));                                                                          // | || [B.3] FNV_X2    ||
    *h2 = h2.wrapping_mul(FNV64_PRIME);                                                                              // | || [B.3] FNV_M2    ||
}                                                                                                                    // | || [B.3] END_FNVF  ||
fn fnv1a_pair_bytes(h1: &mut u64, h2: &mut u64, raw: &[u8]) {                                                        // | || [B.3] FN_FNVB   ||
    for &b in raw {                                                                                                  // | || [B.3] LP_FB     ||
        fnv1a_pair_feed(h1, h2, b);                                                                                  // | || [B.3] FD_FB     ||
    }                                                                                                                // | || [B.3] END_FB    ||
}                                                                                                                    // | || [B.3] END_FNVB  ||
fn feed_c_semantic_hash(raw: &[u8], h1: &mut u64, h2: &mut u64) {                                                    // | || [B.3] FN_FSH    ||
    let n = raw.len();                                                                                               // | || [B.3] SH_N      ||
    let mut line_has_tok = false;                                                                                    // | || [B.3] SH_TOK    ||
    let mut pend_sp = false;                                                                                         // | || [B.3] SH_SP     ||
    let mut i = 0usize;                                                                                              // | || [B.3] SH_I      ||
    while i < n {                                                                                                    // | || [B.3] SH_LP     ||
        let c = raw[i];                                                                                              // | || [B.3] SH_C      ||
        if c == b'\r' {                                                                                              // | || [B.3] SH_CR     ||
            i += 1;                                                                                                  // | || [B.3] SH_CRI    ||
            continue;                                                                                                // | || [B.3] SH_CRC    ||
        }                                                                                                            // | || [B.3] SH_CRE    ||
        if c == b'\n' {                                                                                              // | || [B.3] SH_LF     ||
            pend_sp = false;                                                                                         // | || [B.3] SH_LFS    ||
            if line_has_tok {                                                                                        // | || [B.3] SH_HLN    ||
                fnv1a_pair_feed(h1, h2, b'\n');                                                                      // | || [B.3] SH_WRN    ||
                line_has_tok = false;                                                                                // | || [B.3] SH_CLR    ||
            }                                                                                                        // | || [B.3] SH_HLE    ||
            i += 1;                                                                                                  // | || [B.3] SH_LFI    ||
            continue;                                                                                                // | || [B.3] SH_LFC    ||
        }                                                                                                            // | || [B.3] SH_LFE    ||
        if c == b' ' || c == b'\t' {                                                                                 // | || [B.3] SH_WS     ||
            pend_sp = true;                                                                                          // | || [B.3] SH_WSS    ||
            i += 1;                                                                                                  // | || [B.3] SH_WSI    ||
            continue;                                                                                                // | || [B.3] SH_WSC    ||
        }                                                                                                            // | || [B.3] SH_WSE    ||
        if c == b'/' && i + 1 < n && raw[i + 1] == b'/' {                                                            // | || [B.3] SH_LC     ||
            i += 2;                                                                                                  // | || [B.3] SH_LC2    ||
            while i < n && raw[i] != b'\n' { i += 1; }                                                               // | || [B.3] SH_LCL    ||
            continue;                                                                                                // | || [B.3] SH_LCC    ||
        }                                                                                                            // | || [B.3] SH_LCE    ||
        if c == b'/' && i + 1 < n && raw[i + 1] == b'*' {                                                            // | || [B.3] SH_BC     ||
            i += 2;                                                                                                  // | || [B.3] SH_BC2    ||
            while i + 1 < n && !(raw[i] == b'*' && raw[i + 1] == b'/') {                                             // | || [B.3] SH_BCL    ||
                if raw[i] == b'\n' && line_has_tok {                                                                 // | || [B.3] SH_BNL    ||
                    fnv1a_pair_feed(h1, h2, b'\n');                                                                  // | || [B.3] SH_BWR    ||
                    line_has_tok = false;                                                                            // | || [B.3] SH_BCL2   ||
                }                                                                                                    // | || [B.3] SH_BNE    ||
                i += 1;                                                                                              // | || [B.3] SH_BCI    ||
            }                                                                                                        // | || [B.3] SH_BLE    ||
            i = if i + 1 < n { i + 2 } else { n };                                                                   // | || [B.3] SH_BCE    ||
            pend_sp = true;                                                                                          // | || [B.3] SH_BSP    ||
            continue;                                                                                                // | || [B.3] SH_BCC    ||
        }                                                                                                            // | || [B.3] SH_BEND   ||
        if pend_sp && line_has_tok { fnv1a_pair_feed(h1, h2, b' '); }                                                // | || [B.3] SH_ESP    ||
        pend_sp = false;                                                                                             // | || [B.3] SH_CSP    ||
        line_has_tok = true;                                                                                         // | || [B.3] SH_STOK   ||
        if c == b'"' || c == b'\'' {                                                                                 // | || [B.3] SH_QT     ||
            let q = c;                                                                                               // | || [B.3] SH_Q      ||
            fnv1a_pair_feed(h1, h2, q);                                                                              // | || [B.3] SH_WQ     ||
            i += 1;                                                                                                  // | || [B.3] SH_QI     ||
            while i < n {                                                                                            // | || [B.3] SH_QLP    ||
                let ch = raw[i];                                                                                     // | || [B.3] SH_QCH    ||
                fnv1a_pair_feed(h1, h2, ch);                                                                         // | || [B.3] SH_QWC    ||
                i += 1;                                                                                              // | || [B.3] SH_QCI    ||
                if ch == b'\\' && i < n { fnv1a_pair_feed(h1, h2, raw[i]); i += 1; continue; }                       // | || [B.3] SH_QES    ||
                if ch == q || ch == b'\n' { break; }                                                                 // | || [B.3] SH_QBR    ||
            }                                                                                                        // | || [B.3] SH_QLE    ||
            continue;                                                                                                // | || [B.3] SH_QCT    ||
        }                                                                                                            // | || [B.3] SH_QTE    ||
        fnv1a_pair_feed(h1, h2, c);                                                                                  // | || [B.3] SH_ACT    ||
        i += 1;                                                                                                      // | || [B.3] SH_ACI    ||
    }                                                                                                                // | || [B.3] SH_LPE    ||
    if line_has_tok { fnv1a_pair_feed(h1, h2, b'\n'); }                                                              // | || [B.3] SH_FW     ||
}                                                                                                                    // | || [B.3] END_FSH   ||
fn scan_bedrock_includes(                                                                                            // | || [B.3] FN_SBI    ||
    raw: &[u8], inc_dir: &Path, visited: &BTreeSet<PathBuf>, queue: &mut BTreeSet<PathBuf>,                          // | || [B.3] SBI_ARG   ||
) {                                                                                                                  // | || [B.3] SBI_BEG   ||
    let mut in_blk = false;                                                                                          // | || [B.3] SBI_BLK   ||
    for ln in raw.split(|&b| b == b'\n') {                                                                           // | || [B.3] SBI_LP    ||
        let mut p = 0usize;                                                                                          // | || [B.3] SBI_P     ||
        let m = ln.len();                                                                                            // | || [B.3] SBI_M     ||
        if in_blk {                                                                                                  // | || [B.3] SBI_IB    ||
            while p + 1 < m && !(ln[p] == b'*' && ln[p + 1] == b'/') { p += 1; }                                     // | || [B.3] SBI_IBL   ||
            if p + 1 < m { in_blk = false; p += 2; } else { continue; }                                              // | || [B.3] SBI_IBE   ||
        }                                                                                                            // | || [B.3] SBI_IB2   ||
        while p < m && (ln[p] == b' ' || ln[p] == b'\t' || ln[p] == b'\r') { p += 1; }                               // | || [B.3] SBI_WS1   ||
        if p + 1 < m && ln[p] == b'/' && ln[p + 1] == b'*' { in_blk = true; continue; }                              // | || [B.3] SBI_BC    ||
        if p >= m || ln[p] != b'#' { continue; }                                                                     // | || [B.3] SBI_HSH   ||
        let rest = core::str::from_utf8(&ln[p + 1..]).unwrap_or("");                                                 // | || [B.3] SBI_RST   ||
        let Some(after_inc) = rest.trim().strip_prefix("include") else { continue };                                 // | || [B.3] SBI_INC   ||
        let Some(after_qt) = after_inc.trim().strip_prefix('"') else { continue };                                   // | || [B.3] SBI_QT    ||
        let Some(end) = after_qt.find('"') else { continue };                                                        // | || [B.3] SBI_END   ||
        let rel = after_qt[..end].trim();                                                                            // | || [B.3] SBI_REL   ||
        if rel.starts_with("bedrock/") {                                                                             // | || [B.3] SBI_BR    ||
            let dep = inc_dir.join(rel);                                                                             // | || [B.3] SBI_DEP   ||
            if dep.is_file() && !visited.contains(&dep) { queue.insert(dep); }                                       // | || [B.3] SBI_INS   ||
        }                                                                                                            // | || [B.3] SBI_BRE   ||
    }                                                                                                                // | || [B.3] SBI_LPE   ||
}                                                                                                                    // | || [B.3] END_SBI   ||
fn collect_c_closure_files(src: &Path, inc_dir: &Path) -> BTreeSet<PathBuf> {                                        // | || [B.3] FN_CLS    ||
    let mut visited = BTreeSet::new();                                                                               // | || [B.3] CL_VIS    ||
    let mut queue = BTreeSet::new();                                                                                 // | || [B.3] CL_QUE    ||
    queue.insert(src.to_path_buf());                                                                                 // | || [B.3] CL_SEED   ||
    while let Some(cur) = queue.pop_first() {                                                                        // | || [B.3] CL_LP     ||
        if !visited.insert(cur.clone()) { continue; }                                                                // | || [B.3] CL_INS    ||
        let Ok(raw) = fs::read(&cur) else { continue };                                                              // | || [B.3] CL_RD     ||
        scan_bedrock_includes(&raw, inc_dir, &visited, &mut queue);                                                  // | || [B.3] CL_SCN    ||
    }                                                                                                                // | || [B.3] CL_LPE    ||
    visited                                                                                                          // | || [B.3] CL_RET    ||
}                                                                                                                    // | || [B.3] END_CLS   ||
fn fold_dir_data_raw(dir: &Path, h1: &mut u64, h2: &mut u64) {                                                       // | || [B.3] FN_FDR    ||
    if !dir.is_dir() { return; }                                                                                     // | || [B.3] FD_DIR    ||
    let mut files = BTreeSet::new();                                                                                 // | || [B.3] FD_SET    ||
    let mut stack = BTreeSet::new();                                                                                 // | || [B.3] FD_STK    ||
    stack.insert(dir.to_path_buf());                                                                                 // | || [B.3] FD_SEED   ||
    while let Some(d) = stack.pop_first() {                                                                          // | || [B.3] FD_LP     ||
        let Ok(rd) = fs::read_dir(&d) else { continue };                                                             // | || [B.3] FD_RD     ||
        for ent in rd.flatten() {                                                                                    // | || [B.3] FD_ENT    ||
            let p = ent.path();                                                                                      // | || [B.3] FD_P      ||
            if p.is_dir() {                                                                                          // | || [B.3] FD_IS_D   ||
                stack.insert(p);                                                                                     // | || [B.3] FD_PSH    ||
            } else if let Some(ext) = p.extension().and_then(|e| e.to_str())                                         // | || [B.3] FD_EXT    ||
                && matches!(ext, "toml" | "tablet" | "slate")                                                        // | || [B.3] FD_MTC    ||
            {                                                                                                        // | || [B.3] FD_OK     ||
                files.insert(p);                                                                                     // | || [B.3] FD_INS    ||
            }                                                                                                        // | || [B.3] FD_EE     ||
        }                                                                                                            // | || [B.3] FD_ENE    ||
    }                                                                                                                // | || [B.3] FD_LPE    ||
    for p in files {                                                                                                 // | || [B.3] FD_HLP    ||
        if let Ok(raw) = fs::read(&p) {                                                                              // | || [B.3] FD_HRD    ||
            fnv1a_pair_bytes(h1, h2, p.to_string_lossy().as_bytes());                                                // | || [B.3] FD_HP     ||
            fnv1a_pair_feed(h1, h2, 0);                                                                              // | || [B.3] FD_HZ     ||
            fnv1a_pair_bytes(h1, h2, &raw);                                                                          // | || [B.3] FD_HB     ||
        }                                                                                                            // | || [B.3] FD_HE     ||
    }                                                                                                                // | || [B.3] FD_HLPE   ||
}                                                                                                                    // | || [B.3] END_FDR   ||
fn resolve_probe_max_reuses() -> u32 {                                                                               // | || [B.3] FN_PMR    ||
    std::env::var("OMNI_BATON_MAX_REUSES")                                                                           // | || [B.3] PMR_ENV   ||
        .ok()                                                                                                        // | || [B.3] PMR_OK    ||
        .and_then(|s| s.trim().parse::<u32>().ok())                                                                  // | || [B.3] PMR_PRS   ||
        .filter(|&v| (1..=64).contains(&v))                                                                          // | || [B.3] PMR_FLT   ||
        .unwrap_or(C_PROBE_BATON_MAX_REUSES)                                                                         // | || [B.3] PMR_DEF   ||
}                                                                                                                    // | || [B.3] END_PMR   ||
fn c_probe_baton_path(                                                                                               // | || [B.3] FN_CBP    ||
    src_rel: &str, compiler: &str, std_flag: &str, run_args: &[&str],                                                // | || [B.3] CBP_ARGS  ||
) -> Option<PathBuf> {                                                                                               // | || [B.3] CBP_RET   ||
    if std::env::var("OMNI_FORCE_PROBES").ok().as_deref() == Some("1") { return None; }                              // | || [B.3] CBP_FRC   ||
    let parity_dir: Option<&Path> = if run_args.is_empty() {                                                         // | || [B.3] CBP_RA0   ||
        None                                                                                                         // | || [B.3] CBP_RN    ||
    } else if run_args.len() == 1                                                                                    // | || [B.3] CBP_RA1   ||
        && src_rel.contains("c_dual_reader_parity.c")                                                                // | || [B.3] CBP_PAR   ||
        && Path::new(run_args[0]).is_dir()                                                                           // | || [B.3] CBP_DIR   ||
    {                                                                                                                // | || [B.3] CBP_OK    ||
        Some(Path::new(run_args[0]))                                                                                 // | || [B.3] CBP_SOME  ||
    } else {                                                                                                         // | || [B.3] CBP_BYP   ||
        return None;                                                                                                 // | || [B.3] CBP_NO    ||
    };                                                                                                               // | || [B.3] CBP_RAE   ||
    let omnicode_root = track0_root().parent()?.to_path_buf();                                                       // | || [B.3] CBP_RT    ||
    let src = track0_root().join(src_rel);                                                                           // | || [B.3] CBP_SRC   ||
    let inc = track0_include_dir();                                                                                  // | || [B.3] CBP_INC   ||
    let mut h1 = FNV64_OFF_A;                                                                                        // | || [B.3] CBP_H1    ||
    let mut h2 = FNV64_OFF_B;                                                                                        // | || [B.3] CBP_H2    ||
    for tok in ["c_probe_baton_v1", src_rel, compiler, std_flag] {                                                   // | || [B.3] CBP_TOK   ||
        fnv1a_pair_bytes(&mut h1, &mut h2, tok.as_bytes());                                                          // | || [B.3] CBP_FT    ||
        fnv1a_pair_feed(&mut h1, &mut h2, 0xff);                                                                     // | || [B.3] CBP_FS    ||
    }                                                                                                                // | || [B.3] CBP_TKE   ||
    for arg in run_args {                                                                                            // | || [B.3] CBP_ALP   ||
        fnv1a_pair_bytes(&mut h1, &mut h2, arg.as_bytes());                                                          // | || [B.3] CBP_AF    ||
        fnv1a_pair_feed(&mut h1, &mut h2, 0xfe);                                                                     // | || [B.3] CBP_AS    ||
    }                                                                                                                // | || [B.3] CBP_ALE   ||
    for p in collect_c_closure_files(&src, &inc) {                                                                   // | || [B.3] CBP_CLP   ||
        let raw = fs::read(&p).ok()?;                                                                                // | || [B.3] CBP_CRD   ||
        fnv1a_pair_bytes(&mut h1, &mut h2, p.to_string_lossy().as_bytes());                                          // | || [B.3] CBP_CP    ||
        fnv1a_pair_feed(&mut h1, &mut h2, 0);                                                                        // | || [B.3] CBP_CZ    ||
        feed_c_semantic_hash(&raw, &mut h1, &mut h2);                                                                // | || [B.3] CBP_CS    ||
    }                                                                                                                // | || [B.3] CBP_CLE   ||
    if let Some(base) = parity_dir {                                                                                 // | || [B.3] CBP_PD    ||
        fold_dir_data_raw(&base.join("data"), &mut h1, &mut h2);                                                     // | || [B.3] CBP_PDD   ||
        fold_dir_data_raw(&base.join("config"), &mut h1, &mut h2);                                                   // | || [B.3] CBP_PDC   ||
    }                                                                                                                // | || [B.3] CBP_PDE   ||
    let mut fname = "".to_owned();                                                                                   // | || [B.3] CBP_FN    ||
    let _ = write!(fname, "{h1:016x}{h2:016x}.baton");                                                               // | || [B.3] CBP_FW    ||
    Some(omnicode_root.join("target").join("test_batons").join("c_probes").join(fname))                              // | || [B.3] CBP_OUT   ||
}                                                                                                                    // | || [B.3] END_CBP   ||
fn write_c_probe_baton(path: &Path, reuses: u32, out: &str, err: &str) {                                             // | || [B.3] FN_WPB    ||
    let Some(parent) = path.parent() else { return };                                                                // | || [B.3] WPB_PAR   ||
    if fs::create_dir_all(parent).is_err() { return; }                                                               // | || [B.3] WPB_MK    ||
    let mut buf = "".to_owned();                                                                                     // | || [B.3] WPB_BUF   ||
    let _ = writeln!(buf, "BATON_V1 {reuses} 0 {} {}", out.len(), err.len());                                        // | || [B.3] WPB_WRH   ||
    buf.push_str(out);                                                                                               // | || [B.3] WPB_BO    ||
    buf.push_str(err);                                                                                               // | || [B.3] WPB_BE    ||
    let seq = PROBE_SEQ.fetch_add(1, Ordering::Relaxed);                                                             // | || [B.3] WPB_SEQ   ||
    let mut tmp_name = "tmp_".to_owned();                                                                            // | || [B.3] WPB_TN    ||
    let _ = write!(tmp_name, "{}_{seq}.baton", process::id());                                                       // | || [B.3] WPB_TW    ||
    let tmp = parent.join(tmp_name);                                                                                 // | || [B.3] WPB_TMP   ||
    if fs::write(&tmp, buf.as_bytes()).is_ok() { let _ = fs::rename(&tmp, path); }                                   // | || [B.3] WPB_REN   ||
}                                                                                                                    // | || [B.3] END_WPB   ||
fn try_read_c_probe_baton(path: &Path) -> Option<(i32, String, String)> {                                            // | || [B.3] FN_RPB    ||
    let raw = fs::read(path).ok()?;                                                                                  // | || [B.3] RPB_RD    ||
    let nl = raw.iter().position(|&b| b == b'\n')?;                                                                  // | || [B.3] RPB_NL    ||
    let hdr = core::str::from_utf8(&raw[..nl]).ok()?;                                                                // | || [B.3] RPB_HDR   ||
    let mut parts = hdr.split_ascii_whitespace();                                                                    // | || [B.3] RPB_SPL   ||
    if parts.next()? != "BATON_V1" { return None; }                                                                  // | || [B.3] RPB_MAG   ||
    let reuses: u32 = parts.next()?.parse().ok()?;                                                                   // | || [B.3] RPB_REU   ||
    let code: i32 = parts.next()?.parse().ok()?;                                                                     // | || [B.3] RPB_COD   ||
    let out_len: usize = parts.next()?.parse().ok()?;                                                                // | || [B.3] RPB_OL    ||
    let err_len: usize = parts.next()?.parse().ok()?;                                                                // | || [B.3] RPB_EL    ||
    if code != 0 || reuses >= resolve_probe_max_reuses() { return None; }                                            // | || [B.3] RPB_LIM   ||
    let body = &raw[nl + 1..];                                                                                       // | || [B.3] RPB_BDY   ||
    if body.len() != out_len.checked_add(err_len)? { return None; }                                                  // | || [B.3] RPB_LEN   ||
    let out = bytes_to_utf8_string(&body[..out_len]);                                                                // | || [B.3] RPB_OUT   ||
    let err = bytes_to_utf8_string(&body[out_len..]);                                                                // | || [B.3] RPB_ERR   ||
    write_c_probe_baton(path, reuses.saturating_add(1), &out, &err);                                                 // | || [B.3] RPB_TCH   ||
    Some((0, out, err))                                                                                              // | || [B.3] RPB_RET   ||
}                                                                                                                    // | || [B.3] END_RPB   ||
/** Compiles and executes a freestanding C/C++ test source relative to Track 0 root. */                              // | || [B.3] DOC_CSRC1 ||
/** Passes `-Wall -Wextra -Wpedantic -Werror -I <track0_include_dir>`, cleans exe, returns tuple. */                 // | || [B.3] DOC_CSRC2 ||
pub fn compile_and_run_c_source(                                                                                     // | || [B.3] FN_CSRC1  ||
    src_rel: &str, compiler: &str, std_flag: &str, run_args: &[&str],                                                // | || [B.3] FN_CSRC2  ||
) -> (i32, String, String) {                                                                                         // | || [B.3] FN_CSRC3  ||
    let baton = c_probe_baton_path(src_rel, compiler, std_flag, run_args);                                           // | || [B.3] CSRC_BTN  ||
    if let Some(ref bp) = baton                                                                                      // | || [B.3] CSRC_BH1  ||
        && let Some(hit) = try_read_c_probe_baton(bp)                                                                // | || [B.3] CSRC_BH2  ||
    {                                                                                                                // | || [B.3] CSRC_BH3  ||
        return hit;                                                                                                  // | || [B.3] CSRC_BH4  ||
    }                                                                                                                // | || [B.3] CSRC_BHE  ||
    let seq = PROBE_SEQ.fetch_add(1, Ordering::Relaxed);                                                             // | || [B.3] CSRC_SEQ  ||
    let safe_std = std_flag.replace('+', "p");                                                                       // | || [B.3] CSRC_STD  ||
    let mut exe_name = "track0_c_probe_".to_owned();                                                                 // | || [B.3] CSRC_EN   ||
    let _ = write!(exe_name, "{safe_std}_{}_{seq}", process::id());                                                  // | || [B.3] CSRC_EW   ||
    let exe = std::env::temp_dir().join(exe_name);                                                                   // | || [B.3] CSRC_EXE  ||
    let src = track0_root().join(src_rel);                                                                           // | || [B.3] CSRC_SRC  ||
    let inc = track0_include_dir();                                                                                  // | || [B.3] CSRC_INC  ||
    let mut std_arg = "-std=".to_owned();                                                                            // | || [B.3] CSRC_SA1  ||
    std_arg.push_str(std_flag);                                                                                      // | || [B.3] CSRC_SA2  ||
    let comp = Command::new(compiler)                                                                                // | || [B.3] CSRC_CMD  ||
        .arg(&std_arg)                                                                                               // | || [B.3] CSRC_ARG1 ||
        .args(["-Wall", "-Wextra", "-Wpedantic", "-Werror", "-I"])                                                   // | || [B.3] CSRC_ARG2 ||
        .arg(&inc)                                                                                                   // | || [B.3] CSRC_ARG3 ||
        .arg(&src)                                                                                                   // | || [B.3] CSRC_ARG4 ||
        .arg("-o")                                                                                                   // | || [B.3] CSRC_ARG5 ||
        .arg(&exe)                                                                                                   // | || [B.3] CSRC_ARG6 ||
        .output()                                                                                                    // | || [B.3] CSRC_OUT  ||
        .unwrap_or_else(|e| panic!("failed spawning {compiler} -std={std_flag}: {e}"));                              // | || [B.3] CSRC_UNW  ||
    assert!(                                                                                                         // | || [B.3] CSRC_ASRT ||
        comp.status.success(),                                                                                       // | || [B.3] CSRC_OK   ||
        "{compiler} -std={std_flag} ({src_rel}) compile failed:\n{}",                                                // | || [B.3] CSRC_MSG  ||
        bytes_to_utf8_string(&comp.stderr)                                                                           // | || [B.3] CSRC_ERR  ||
    );                                                                                                               // | || [B.3] CSRC_ASE  ||
    let run = Command::new(&exe)                                                                                     // | || [B.3] CSRC_RUN  ||
        .args(run_args)                                                                                              // | || [B.3] CSRC_RA   ||
        .output()                                                                                                    // | || [B.3] CSRC_RO   ||
        .unwrap_or_else(|e| panic!("failed running {}: {e}", exe.display()));                                        // | || [B.3] CSRC_RU   ||
    let _ = fs::remove_file(&exe);                                                                                   // | || [B.3] CSRC_RM   ||
    let code = run.status.code().unwrap_or(-1);                                                                      // | || [B.3] CSRC_CD   ||
    let out_str = bytes_to_utf8_string(&run.stdout);                                                                 // | || [B.3] CSRC_OS   ||
    let err_str = bytes_to_utf8_string(&run.stderr);                                                                 // | || [B.3] CSRC_ES   ||
    if code == 0                                                                                                     // | || [B.3] CSRC_MNT1 ||
        && let Some(ref bp) = baton                                                                                  // | || [B.3] CSRC_MNT2 ||
    {                                                                                                                // | || [B.3] CSRC_MNT3 ||
        write_c_probe_baton(bp, 0, &out_str, &err_str);                                                              // | || [B.3] CSRC_MNT4 ||
    }                                                                                                                // | || [B.3] CSRC_MNTE ||
    (code, out_str, err_str)                                                                                         // | || [B.3] CSRC_RET5 ||
}                                                                                                                    // | || [B.3] FN_CSRCE  ||
/** Compiles and executes `tests/unit/bedrock/readers/c_dual_reader_parity.c` cleanly. */                            // | || [B.3] DOC_CPAR  ||
pub fn compile_and_run_c_parity(                                                                                     // | || [B.3] FN_CPAR1  ||
    compiler: &str, std_flag: &str, run_args: &[&str],                                                               // | || [B.3] FN_CPAR2  ||
) -> (i32, String, String) {                                                                                         // | || [B.3] FN_CPAR3  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CPAR4A ||
        "tests/unit/bedrock/readers/c_dual_reader_parity.c", compiler, std_flag, run_args,                           // | || [B.3] FN_CPAR4B ||
    )                                                                                                                // | || [B.3] FN_CPAR4C ||
}                                                                                                                    // | || [B.3] FN_CPARE  ||
/** Compiles and executes `tests/unit/bedrock/orchestrator/c_bedrock_orchestrator_test.c`. */                        // | || [B.3] DOC_CORC  ||
pub fn compile_and_run_c_orchestrator(compiler: &str, std_flag: &str) -> (i32, String, String) {                     // | || [B.3] FN_CORC1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CORC2  ||
        "tests/unit/bedrock/orchestrator/c_bedrock_orchestrator_test.c", compiler, std_flag, &[],                    // | || [B.3] FN_CORC3  ||
    )                                                                                                                // | || [B.3] FN_CORC4  ||
}                                                                                                                    // | || [B.3] FN_CORCE  ||
/** Compiles and executes `tests/unit/bedrock/prelude/c_prelude_test.c` cleanly. */                                  // | || [B.3] DOC_CPRE  ||
pub fn compile_and_run_c_prelude(compiler: &str, std_flag: &str) -> (i32, String, String) {                          // | || [B.3] FN_CPRE1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CPRE2  ||
        "tests/unit/bedrock/prelude/c_prelude_test.c", compiler, std_flag, &[],                                      // | || [B.3] FN_CPRE3  ||
    )                                                                                                                // | || [B.3] FN_CPRE4  ||
}                                                                                                                    // | || [B.3] FN_CPREE  ||
/** Compiles and executes `tests/unit/bedrock/chassis/c_chassis_test.c` cleanly. */                                  // | || [B.3] DOC_CCHS  ||
pub fn compile_and_run_c_chassis(compiler: &str, std_flag: &str) -> (i32, String, String) {                          // | || [B.3] FN_CCHS1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CCHS2  ||
        "tests/unit/bedrock/chassis/c_chassis_test.c", compiler, std_flag, &[],                                      // | || [B.3] FN_CCHS3  ||
    )                                                                                                                // | || [B.3] FN_CCHS4  ||
}                                                                                                                    // | || [B.3] FN_CCHSE  ||
/** Compiles and executes `tests/unit/bedrock/sentinels/c_sentinels_test.c` cleanly. */                              // | || [B.3] DOC_CSNT  ||
pub fn compile_and_run_c_sentinels(compiler: &str, std_flag: &str) -> (i32, String, String) {                        // | || [B.3] FN_CSNT1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CSNT2  ||
        "tests/unit/bedrock/sentinels/c_sentinels_test.c", compiler, std_flag, &[],                                  // | || [B.3] FN_CSNT3  ||
    )                                                                                                                // | || [B.3] FN_CSNT4  ||
}                                                                                                                    // | || [B.3] FN_CSNTE  ||
/** Compiles and executes `tests/unit/bedrock/trit/c_trit_test.c` cleanly. */                                        // | || [B.3] DOC_CTRT  ||
pub fn compile_and_run_c_trit(compiler: &str, std_flag: &str) -> (i32, String, String) {                             // | || [B.3] FN_CTRT1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CTRT2  ||
        "tests/unit/bedrock/trit/c_trit_test.c", compiler, std_flag, &[],                                            // | || [B.3] FN_CTRT3  ||
    )                                                                                                                // | || [B.3] FN_CTRT4  ||
}                                                                                                                    // | || [B.3] FN_CTRTE  ||
/** Compiles and executes `tests/unit/bedrock/scan/c_scan_test.c` cleanly. */                                        // | || [B.3] DOC_CSCN  ||
pub fn compile_and_run_c_scan(compiler: &str, std_flag: &str) -> (i32, String, String) {                             // | || [B.3] FN_CSCN1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CSCN2  ||
        "tests/unit/bedrock/scan/c_scan_test.c", compiler, std_flag, &[],                                            // | || [B.3] FN_CSCN3  ||
    )                                                                                                                // | || [B.3] FN_CSCN4  ||
}                                                                                                                    // | || [B.3] FN_CSCNE  ||
/** Compiles and executes `tests/unit/bedrock/registers/c_registers_test.c` cleanly. */                              // | || [B.3] DOC_CREG  ||
pub fn compile_and_run_c_registers(compiler: &str, std_flag: &str) -> (i32, String, String) {                        // | || [B.3] FN_CREG1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CREG2  ||
        "tests/unit/bedrock/registers/c_registers_test.c", compiler, std_flag, &[],                                  // | || [B.3] FN_CREG3  ||
    )                                                                                                                // | || [B.3] FN_CREG4  ||
}                                                                                                                    // | || [B.3] FN_CREGE  ||
/** Compiles and executes `tests/unit/bedrock/integrity/c_integrity_test.c` cleanly. */                              // | || [B.3] DOC_CINT  ||
pub fn compile_and_run_c_integrity(compiler: &str, std_flag: &str) -> (i32, String, String) {                        // | || [B.3] FN_CINT1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CINT2  ||
        "tests/unit/bedrock/integrity/c_integrity_test.c", compiler, std_flag, &[],                                  // | || [B.3] FN_CINT3  ||
    )                                                                                                                // | || [B.3] FN_CINT4  ||
}                                                                                                                    // | || [B.3] FN_CINTE  ||
/** Compiles and executes `tests/unit/bedrock/time/c_time_test.c` cleanly. */                                        // | || [B.3] DOC_CTIM  ||
pub fn compile_and_run_c_time(compiler: &str, std_flag: &str) -> (i32, String, String) {                             // | || [B.3] FN_CTIM1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CTIM2  ||
        "tests/unit/bedrock/time/c_time_test.c", compiler, std_flag, &[],                                            // | || [B.3] FN_CTIM3  ||
    )                                                                                                                // | || [B.3] FN_CTIM4  ||
}                                                                                                                    // | || [B.3] FN_CTIME  ||
/** Compiles and executes `tests/unit/bedrock/std/c_std_test.c` cleanly. */                                          // | || [B.3] DOC_CSTD  ||
pub fn compile_and_run_c_std(compiler: &str, std_flag: &str) -> (i32, String, String) {                              // | || [B.3] FN_CSTD1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CSTD2  ||
        "tests/unit/bedrock/std/c_std_test.c", compiler, std_flag, &[],                                              // | || [B.3] FN_CSTD3  ||
    )                                                                                                                // | || [B.3] FN_CSTD4  ||
}                                                                                                                    // | || [B.3] FN_CSTDE  ||
/** Compiles and executes `tests/unit/bedrock/vault/c_vault_test.c` cleanly. */                                      // | || [B.3] DOC_CVLT  ||
pub fn compile_and_run_c_vault(compiler: &str, std_flag: &str) -> (i32, String, String) {                            // | || [B.3] FN_CVLT1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CVLT2  ||
        "tests/unit/bedrock/vault/c_vault_test.c", compiler, std_flag, &[],                                          // | || [B.3] FN_CVLT3  ||
    )                                                                                                                // | || [B.3] FN_CVLT4  ||
}                                                                                                                    // | || [B.3] FN_CVLTE  ||
/** Compiles and executes `tests/unit/bedrock/isa/c_isa_test.c` cleanly. */                                          // | || [B.3] DOC_CISA  ||
pub fn compile_and_run_c_isa(compiler: &str, std_flag: &str) -> (i32, String, String) {                              // | || [B.3] FN_CISA1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CISA2  ||
        "tests/unit/bedrock/isa/c_isa_test.c", compiler, std_flag, &[],                                              // | || [B.3] FN_CISA3  ||
    )                                                                                                                // | || [B.3] FN_CISA4  ||
}                                                                                                                    // | || [B.3] FN_CISAE  ||
/** Compiles and executes `tests/unit/bedrock/capabilities/c_capabilities_test.c` cleanly. */                        // | || [B.3] DOC_CCAP  ||
pub fn compile_and_run_c_capabilities(compiler: &str, std_flag: &str) -> (i32, String, String) {                     // | || [B.3] FN_CCAP1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CCAP2  ||
        "tests/unit/bedrock/capabilities/c_capabilities_test.c", compiler, std_flag, &[],                            // | || [B.3] FN_CCAP3  ||
    )                                                                                                                // | || [B.3] FN_CCAP4  ||
}                                                                                                                    // | || [B.3] FN_CCAPE  ||
/** Compiles and executes `tests/unit/bedrock/fs/c_fs_test.c` cleanly. */                                            // | || [B.3] DOC_CFS   ||
pub fn compile_and_run_c_fs(compiler: &str, std_flag: &str) -> (i32, String, String) {                               // | || [B.3] FN_CFS1   ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CFS2   ||
        "tests/unit/bedrock/fs/c_fs_test.c", compiler, std_flag, &[],                                                // | || [B.3] FN_CFS3   ||
    )                                                                                                                // | || [B.3] FN_CFS4   ||
}                                                                                                                    // | || [B.3] FN_CFSE   ||
/** Compiles and executes `tests/unit/bedrock/embodiment/c_embodiment_test.c` cleanly. */                            // | || [B.3] DOC_CEMB  ||
pub fn compile_and_run_c_embodiment(compiler: &str, std_flag: &str) -> (i32, String, String) {                       // | || [B.3] FN_CEMB1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CEMB2  ||
        "tests/unit/bedrock/embodiment/c_embodiment_test.c", compiler, std_flag, &[],                                // | || [B.3] FN_CEMB3  ||
    )                                                                                                                // | || [B.3] FN_CEMB4  ||
}                                                                                                                    // | || [B.3] FN_CEMBE  ||
/** Compiles and executes `tests/unit/bedrock/sabbath/c_sabbath_test.c` cleanly. */                                  // | || [B.3] DOC_CSAB  ||
pub fn compile_and_run_c_sabbath(compiler: &str, std_flag: &str) -> (i32, String, String) {                          // | || [B.3] FN_CSAB1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CSAB2  ||
        "tests/unit/bedrock/sabbath/c_sabbath_test.c", compiler, std_flag, &[],                                      // | || [B.3] FN_CSAB3  ||
    )                                                                                                                // | || [B.3] FN_CSAB4  ||
}                                                                                                                    // | || [B.3] FN_CSABE  ||
/** Compiles and executes `tests/unit/bedrock/quarantine/c_quarantine_test.c` cleanly. */                            // | || [B.3] DOC_CQRN  ||
pub fn compile_and_run_c_quarantine(compiler: &str, std_flag: &str) -> (i32, String, String) {                       // | || [B.3] FN_CQRN1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CQRN2  ||
        "tests/unit/bedrock/quarantine/c_quarantine_test.c", compiler, std_flag, &[],                                // | || [B.3] FN_CQRN3  ||
    )                                                                                                                // | || [B.3] FN_CQRN4  ||
}                                                                                                                    // | || [B.3] FN_CQRNE  ||
/** Compiles and executes `tests/unit/bedrock/landmarks/c_landmarks_test.c` cleanly. */                              // | || [B.3] DOC_CLMK  ||
pub fn compile_and_run_c_landmarks(compiler: &str, std_flag: &str) -> (i32, String, String) {                        // | || [B.3] FN_CLMK1  ||
    compile_and_run_c_source(                                                                                        // | || [B.3] FN_CLMK2  ||
        "tests/unit/bedrock/landmarks/c_landmarks_test.c", compiler, std_flag, &[],                                  // | || [B.3] FN_CLMK3  ||
    )                                                                                                                // | || [B.3] FN_CLMK4  ||
}                                                                                                                    // | || [B.3] FN_CLMKE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Shared Harness Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps test fixture reading, 143-col checking, and C/C++ compiler runs in one helper.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Parameterizes envelope caliper modes cleanly and sweeps temp binaries.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_leak=true                                                : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Table Pins, Shared Disk Root Self-Audit & Tripwire Contract                     || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Self-Audit | [A.3] Signal Triad & T4                         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Verifies Track 0 header, data, and omni folders are intact before test runners use this harness.  | || [A.0] HUMAN     ||
// || | WHY Systems: Pins 43 schema pairs + 6 omni files + 103 headers statically and runs common_self_audit().         | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=temp exe sweep | Throw=Result/panic on missing root | Tripwire=pin!=43/6/103 (+1/0/-1/NULL) | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=self_audit                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=3|self_audit=true|signal_triad=true|t4_tripwires=true|no_leak=true              | || [A.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time Schema Pair & Omni File Count Pins | Z=0 PINS ]-------------------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(TRACK0_DATA_SCHEMA_PAIRS.len() == EXPECTED_TRACK0_SCHEMA_PAIR_COUNT);                          // | || [A.1] PIN_SCH43 ||
const _: () = assert!(TRACK0_BEDROCK_OMNI_FILES.len() == 6);                                                         // | || [A.1] PIN_OMN6  ||
const _: () = assert!(EXPECTED_TRACK0_HEADER_COUNT == 103);                                                          // | || [A.1] PIN_HD103 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Shared Harness Disk Root Self-Audit Probe | Z=0 AUDIT ]------------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies `include/bedrock/`, `data/abi/`, and `bedrock/omni/` roots exist cleanly on disk. */                    // | || [A.2] DOC_SA    ||
pub fn common_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    if TRACK0_TEST_COMMON_ID != "omnicode.track0.tests.common" {                                                     // | || [A.2] SA_ID     ||
        return Err("Track 0 common test ID drifted");                                                                // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_IDB    ||
    if !track0_include_dir().join("bedrock/bedrock.h").is_file()                                                     // | || [A.2] SA_H1     ||
        || !track0_include_dir().join("bedrock/prelude.h").is_file()                                                 // | || [A.2] SA_H1B    ||
        || !track0_include_dir().join("bedrock/chassis/chassis.h").is_file()                                         // | || [A.2] SA_H1C    ||
        || !track0_include_dir().join("bedrock/sentinels/sentinels.h").is_file()                                     // | || [A.2] SA_H1D    ||
        || !track0_include_dir().join("bedrock/integrity/integrity.h").is_file()                                     // | || [A.2] SA_H1E    ||
        || !track0_include_dir().join("bedrock/time/time.h").is_file()                                               // | || [A.2] SA_H1E2   ||
        || !track0_include_dir().join("bedrock/std/std.h").is_file()                                                 // | || [A.2] SA_H1E3   ||
        || !track0_include_dir().join("bedrock/vault/vault.h").is_file()                                             // | || [A.2] SA_H1E4   ||
        || !track0_include_dir().join("bedrock/isa/isa.h").is_file()                                                 // | || [A.2] SA_H1E5   ||
        || !track0_include_dir().join("bedrock/capabilities/capabilities.h").is_file()                               // | || [A.2] SA_H1F    ||
        || !track0_include_dir().join("bedrock/fs/fs.h").is_file()                                                   // | || [A.2] SA_H1G    ||
        || !track0_include_dir().join("bedrock/embodiment/embodiment.h").is_file()                                   // | || [A.2] SA_H1H    ||
        || !track0_include_dir().join("bedrock/sabbath/sabbath.h").is_file()                                         // | || [A.2] SA_H1I    ||
        || !track0_include_dir().join("bedrock/quarantine/quarantine.h").is_file()                                   // | || [A.2] SA_H1J    ||
        || !track0_include_dir().join("bedrock/landmarks/landmarks.h").is_file()                                     // | || [A.2] SA_H1K    ||
        || !track0_include_dir().join("bedrock/readers/readers.h").is_file()                                         // | || [A.2] SA_H2     ||
        || !track0_include_dir().join("bedrock/readers/tablet.h").is_file()                                          // | || [A.2] SA_H2B    ||
    {                                                                                                                // | || [A.2] SA_HB     ||
        return Err("include/bedrock/{bedrock,tablet_reader}.h missing");                                             // | || [A.2] SA_HE     ||
    }                                                                                                                // | || [A.2] SA_HBE    ||
    if !track0_root().join("data/registry.tablet").is_file()                                                         // | || [A.2] SA_D0     ||
        || !track0_root().join("data/abi/sentinels/sentinels.tablet").is_file()                                      // | || [A.2] SA_D1     ||
        || !track0_root().join("data/abi/registers/registers.tablet").is_file()                                      // | || [A.2] SA_D2     ||
        || !track0_root().join("bedrock/omni/bedrock/bedrock.omni").is_file()                                        // | || [A.2] SA_O1     ||
    {                                                                                                                // | || [A.2] SA_DB     ||
        return Err("Track 0 ABI data or bedrock/omni file missing");                                                 // | || [A.2] SA_DE     ||
    }                                                                                                                // | || [A.2] SA_DBE    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Signal Triad & Harness Guard Summary | Z=0 TRIPWIRE ]--------------------------------------------------+ || [A.3] Z=0 BOX   ||
// ||   : Catch   : Temp executables live only in temp_dir with PID+seq tags and unlink before return.                  : || [A.3] CATCH     ||
// ||   : Throw   : Missing files or failed GCC/G++ -Werror builds panic cleanly with compiler stderr context.          : || [A.3] THROW     ||
// ||   : Tripwire: 2 table pins + common_self_audit gate downstream Functional, Unit, Integrated & System crates.      : || [A.3] TRIPWIRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Shared Harness Readiness Probe, 4 T4 Positions & Proverbs 16:13 Seal                       || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms shared helpers initialized cleanly before any test binary runs downstream checks.        | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_common_ready(), common_status(), TRACK0_COMMON_MODULE_ID & T4 handoff.                  | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 static pins and common_self_audit() in Block 4.                          | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|no_leak=true                                                   | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Track 0 shared test helpers pass preflight checks. */                                        // | || [C.1] DOC_RDY   ||
pub fn is_common_ready() -> bool { common_self_audit().is_ok() }                                                     // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 test common diagnostics. */                                     // | || [C.1] DOC_STS   ||
pub fn common_status() -> &'static str {                                                                             // | || [C.1] FN_STS1   ||
    if is_common_ready() { "READY" } else { "UNAVAILABLE" }                                                          // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 table pins + common_self_audit green; 7 schemas, 6 omni & C/C++ probes ready across 4 tiers.   | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Shared test module compiled statically; waiting on test binary harness invocation.               | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Envelope fracture, missing schema/omni file, or -Werror compiler failure panics test fast.       | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Corrupted TRACK0_TEST_COMMON_ID or missing bedrock headers halts test suite preflight.           | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Shared Test Harness Identity Seal | Z=0 SEAL ]-----------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for the Track 0 shared test harness. */                                       // | || [C.3] DOC_ID    ||
pub const TRACK0_COMMON_MODULE_ID: &str = "omnicode.track0.tests.common";                                            // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Proverbs 16:13) | Z=-1 SANCTUARY ]------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | VALUE ONE WHO SPEAKS THE TRUTH ] ---------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Jeremiah 49:2 (open:WEB) [C82.207[+0+--]]                                                : || [Z:-1] 3RD KEY  ||
// ||   :   "Therefore, behold, the days come, says Yahweh, that I will cause an alarm of war to be heard against       : || [Z:-1] VERSE    ||
// ||   :    Rabbah of the children of Ammon; and it shall become a desolate heap, and her daughters shall be burned    : || [Z:-1] VERSE+   ||
// ||   :    with fire: then shall Israel possess those who did possess him, says Yahweh."                              : || [Z:-1] VERSE++  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
