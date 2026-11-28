// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 4 Dual Readers Sub-Orchestrator Hub (Rust)              | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/readers/mod.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.readers                                                                  | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4 Dual Sentinels & Registers Reader Hub (`sentinels`, `registers`)       | || [M.2] LAYER     ||
// || | @archetype     bedrock_module | facade_sub_orchestrator                                                         | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI Dual Schema & Generic Fallback Readers (`SentinelTable`/`RegTable`) | || [M.4] SYSTEM    ||
// || | @role          1:1 Rust no_std Mirror of readers.h (Mounts sentinels/registers/tablet & Locks 0x07 Coherence)   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 4 Sub-Orchestrator)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) 3-bit Floor 4 limb coherence (`0x00..=0x07`, 8 of 8) & composite self-audit                 | || [M.5] SCALE     ||
// || | @seams         in: readers/{sentinels,registers,tablet}.rs | out: lib.rs, include/bedrock/readers/readers.h     | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero unsafe, zero heap allocations).         | || [M.6] INVAR 2   ||
// || |                3. Enforces 8-of-8 independent 3-limb coherence (`sentinels | registers | tablet`).              | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Amos 7:13                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "But prophesy not again any more at Bethel: for it is the king's chapel,                                    : || [Z:-1] ANCHOR   ||
// ||   :    and it is the king's court."                                                                               : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Luke 4:44                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "He was preaching in the synagogues of Galilee."                                                            : || [Z:-1] LIGHT    ||
// ||   : @principle     Coordinate dual sentinel and register readers cleanly on Floor 4 without heap                  : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:65b2206334ae309a2a8d5175:b1138eef8f0449aa3fe44c5fffe403133897edb587b6482a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: One clean Floor 4 doorway uniting sentinel and register file readers in Rust.        : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Pure facade_umbrella mirror of readers.h mounting sentinels &         : || [M.8] ENGINE    ||
// ||   :     registers, re-exporting public parsers cleanly with 0x00..=0x03 coherence and readers_self_audit().       : || [M.8] ENGINE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Floor 4 Mounts, Exports & Bits   | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Mods | O.2 Firewall/Exports | O.3 2-Bit Stage Pins | O.4 OMIT | O.5 Model | O.6 Gate             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Submodule Mounts | Z=0 MACHINE SURFACE ]----------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 4 dual `.toml`/`.tablet` readers (`sentinels`, `registers`, and generic `tablet`). */                      // | || [O.1] DOC_M1    ||
/*! */                                                                                                               // | || [O.1] DOC_M2    ||
/*! # Examples */                                                                                                    // | || [O.1] DOC_M3    ||
/*! */                                                                                                               // | || [O.1] DOC_M4    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M5    ||
/*! use omnicode_track0::readers::{readers_mask_is_coherent, readers_self_audit}; */                                 // | || [O.1] DOC_M6    ||
/*! assert!(readers_mask_is_coherent(0x07)); */                                                                      // | || [O.1] DOC_M7    ||
/*! assert!(readers_self_audit().is_ok()); */                                                                        // | || [O.1] DOC_M8    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M9    ||
/** Floor 4 Limb 0 dual `.toml` and `.tablet` [`crate::sentinels::SentinelTable`] reader. */                         // | || [O.1] DOC_SNT   ||
pub mod sentinels;                                                                                                   // | || [O.1] MOD_SNT   ||
/** Floor 4 Limb 1 dual `.toml` and `.tablet` [`crate::registers::RegisterTable`] reader. */                         // | || [O.1] DOC_REG   ||
pub mod registers;                                                                                                   // | || [O.1] MOD_REG   ||
/** Floor 4 Limb 2 generic `.toml` and `.tablet` fallback reader when specialists decline. */                        // | || [O.1] DOC_TAB   ||
pub mod tablet;                                                                                                      // | || [O.1] MOD_TAB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std Firewall & Clean Flat Re-Exports | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] Z=0 BOX   ||
pub use registers::{                                                                                                 // | || [O.2] EXP_RG1   ||
    REGISTER_READER_MODULE_ID, is_register_reader_ready, parse_registers_tablet,                                     // | || [O.2] EXP_RG2   ||
    parse_registers_tablet_with_trace, parse_registers_toml, parse_registers_toml_with_trace,                        // | || [O.2] EXP_RG3   ||
    register_reader_self_audit, register_reader_status,                                                              // | || [O.2] EXP_RG4   ||
};                                                                                                                   // | || [O.2] EXP_RGE   ||
pub use sentinels::{                                                                                                 // | || [O.2] EXP_SN1   ||
    SENTINEL_READER_MODULE_ID, is_sentinel_reader_ready, parse_sentinels_tablet,                                     // | || [O.2] EXP_SN2   ||
    parse_sentinels_tablet_with_trace, parse_sentinels_toml, parse_sentinels_toml_with_trace,                        // | || [O.2] EXP_SN3   ||
    sentinel_reader_self_audit, sentinel_reader_status,                                                              // | || [O.2] EXP_SN4   ||
};                                                                                                                   // | || [O.2] EXP_SNE   ||
pub use tablet::{                                                                                                    // | || [O.2] EXP_TB1   ||
    GenericRecord, GenericRecordKind, GenericTabletDoc, TABLET_READER_MODULE_ID,                                     // | || [O.2] EXP_TB2   ||
    detect_document_format, is_tablet_reader_ready, parse_any_document,                                              // | || [O.2] EXP_TB3   ||
    parse_any_document_with_visitor, parse_generic_tablet, parse_generic_tablet_with_visitor,                        // | || [O.2] EXP_TB4   ||
    parse_generic_toml, parse_generic_toml_with_visitor, tablet_reader_self_audit,                                   // | || [O.2] EXP_TB5   ||
    tablet_reader_status,                                                                                            // | || [O.2] EXP_TB6   ||
};                                                                                                                   // | || [O.2] EXP_TBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Orthogonal 3-Bit Stage Pins & 0x07 Ceiling | Z=0 PINS ]------------------------------------------------+ || [O.3] Z=0 BOX   ||
/** Track 0 Floor 4 readers orchestrator interface revision pinned to `Rev 5`. */                                    // | || [O.3] DOC_REV   ||
pub const READERS_INTERFACE_REV: u32 = 5;                                                                            // | || [O.3] IF_REV    ||
/** Number of discrete Floor 4 reader limbs under `bedrock::readers` (`3`). */                                       // | || [O.3] DOC_SC    ||
pub const READERS_SUBMODULE_COUNT: usize = 3;                                                                        // | || [O.3] SUB_CNT   ||
/** Stage bit `0x01`: `sentinels` dual reader (`readers/sentinels.h`). */                                            // | || [O.3] DOC_BS    ||
pub const READERS_BIT_SENTINELS: u8 = 0x01;                                                                          // | || [O.3] BIT_S     ||
/** Stage bit `0x02`: `registers` dual reader (`readers/registers.h`). */                                            // | || [O.3] DOC_BR    ||
pub const READERS_BIT_REGISTERS: u8 = 0x02;                                                                          // | || [O.3] BIT_R     ||
/** Stage bit `0x04`: `tablet` generic fallback reader (`readers/tablet.h`). */                                      // | || [O.3] DOC_BT    ||
pub const READERS_BIT_TABLET: u8 = 0x04;                                                                             // | || [O.3] BIT_T     ||
/** Empty Floor 4 readers mask (`0x00`). */                                                                          // | || [O.3] DOC_M0    ||
pub const READERS_MASK_NONE: u8 = 0x00;                                                                              // | || [O.3] MSK_0     ||
/** Sentinels-only Floor 4 limb mask (`0x01`). */                                                                    // | || [O.3] DOC_M1    ||
pub const READERS_MASK_SENTINELS: u8 = 0x01;                                                                         // | || [O.3] MSK_1     ||
/** Registers-only Floor 4 limb mask (`0x02`). */                                                                    // | || [O.3] DOC_M2    ||
pub const READERS_MASK_REGISTERS: u8 = 0x02;                                                                         // | || [O.3] MSK_2     ||
/** Tablet fallback-only Floor 4 limb mask (`0x04`). */                                                              // | || [O.3] DOC_M4    ||
pub const READERS_MASK_TABLET: u8 = 0x04;                                                                            // | || [O.3] MSK_4     ||
/** Full 3-limb Floor 4 readers mask (`sentinels | registers | tablet = 0x07`). */                                   // | || [O.3] DOC_M7    ||
pub const READERS_MASK_ALL: u8 = 0x07;                                                                               // | || [O.3] MSK_7     ||
/** Compiled Floor 4 mask in safe pure Rust (`0x07`). */                                                             // | || [O.3] DOC_ACT   ||
pub const READERS_ACTIVE_MASK_RUST: u8 = READERS_MASK_ALL;                                                           // | || [O.3] ACT_MSK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: [OMITTED] Parser PODs Owned by Submodules | Z=0 OMITTED ]----------------------------------------------+ || [O.4] Z=0 BOX   ||
// || | NOTE: Sentinel readers live in sentinels.rs, register in registers.rs, generic fallback in tablet.rs.           | || [O.4] NOTE      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Groups both TOML/tablet readers cleanly on Floor 4 matching C readers.h 1:1.           : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure core hub pinning 0x00..=0x03 independent limbs with 0 unsafe.      : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|zero_unsafe=true                                    : || [O.6] PROMISE   ||
// ||   : Both Floor 4 Rust reader limbs mounted and re-exported cleanly; entering Block 3 coherence gate.              : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Submodule Readiness & Cohesion Hub       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Nav Map | [B.1] Mask Coherence Rule | [B.2] Orchestrator Health | WHY & @body_contract          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Readers Hub Cogs | Z=0 NAVIGATION MAP ]-------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Mask Coherence : `readers_mask_is_coherent` mirroring C `omni_readers_mask_is_coherent`.     | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Hub Health     : `readers_all_leaves_ready` verifying both Floor 4 limbs end-to-end.         | || [B.0] COG_2     ||
// || |  For Everyday Builders: Rejects unknown stage bits and checks both schema readers together before boot.         | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Zero-heap pure core facade_umbrella mirror of readers.h 0x00..=0x07 limb rules.       | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure 3-Bit Floor 4 Independent Limb Coherence Rule | Z=0 COGS ]-------------------------------+ || [B.1] Z=0 BOX   ||
/** Mirrors C `omni_readers_mask_is_coherent()` across 3 limbs (`0x00..=0x07`, `8` of `8`). */                       // | || [B.1] D_MK      ||
/** */                                                                                                               // | || [B.1] D_MK2     ||
/** # Examples */                                                                                                    // | || [B.1] D_MKEX    ||
/** ``` */                                                                                                           // | || [B.1] D_MK3     ||
/** use omnicode_track0::readers::readers_mask_is_coherent; */                                                       // | || [B.1] D_MK4     ||
/** assert!(readers_mask_is_coherent(0x01) && readers_mask_is_coherent(0x07)); */                                    // | || [B.1] D_MK5     ||
/** assert!(!readers_mask_is_coherent(0x08)); */                                                                     // | || [B.1] D_MK6     ||
/** ``` */                                                                                                           // | || [B.1] D_MK7     ||
#[inline] #[must_use]                                                                                                // | || [B.1] MK_AT     ||
pub const fn readers_mask_is_coherent(mask: u8) -> bool {                                                            // | || [B.1] FN_MK     ||
    (mask & !READERS_MASK_ALL) == 0                                                                                  // | || [B.1] MK_B      ||
}                                                                                                                    // | || [B.1] FN_MKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} Three-Limb Readers Orchestrator Health Helper | Z=0 COGS ]------------------------------------+ || [B.2] Z=0 BOX   ||
/** Returns `true` when `sentinels`, `registers` and `tablet` readers all report ready cleanly. */                   // | || [B.2] D_SR      ||
/** */                                                                                                               // | || [B.2] D_SR2     ||
/** # Examples */                                                                                                    // | || [B.2] D_SREX    ||
/** ``` */                                                                                                           // | || [B.2] D_SR3     ||
/** assert!(omnicode_track0::readers::readers_all_leaves_ready()); */                                                // | || [B.2] D_SR4     ||
/** ``` */                                                                                                           // | || [B.2] D_SR5     ||
#[must_use]                                                                                                          // | || [B.2] SR_AT     ||
pub fn readers_all_leaves_ready() -> bool {                                                                          // | || [B.2] FN_SR     ||
    sentinels::is_sentinel_reader_ready()                                                                            // | || [B.2] SR_B1     ||
        && registers::is_register_reader_ready()                                                                     // | || [B.2] SR_B2     ||
        && tablet::is_tablet_reader_ready()                                                                          // | || [B.2] SR_B3     ||
}                                                                                                                    // | || [B.2] FN_SRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] ----------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms sentinel, register & fallback parsers compose inside Track 0 bedrock.         : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure hub over 3 Floor 4 limbs. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] -------------------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true                                  : || [Z:-1] PROMISE  ||
// ||   : @body_contract+ zero_unsafe=true|no_leak=true                                                                 : || [Z:-1] PROMISE+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 2 Static Hub Pins, Composite Self-Audit & 4-Section Suite       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 2 Static Pins | [A.2] Composite Self-Audit | [A.3] 4-Section Coherence Suite       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] Hub/Bitmask Pins | [A.2] [VALIDATE] readers_self_audit | [A.3] 4 DAR Hub Unit Tests      :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Confirms both readers agree with compiled defaults before higher OS layers wake up.       :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Verification locks 2 hub const asserts; Validation runs readers_self_audit & tests.        :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=0x00..0x07 | Throw=Result<(), &'static str> | Tripwire=READERS_MASK_ALL (+1/0)      :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=2|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Floor 4 Hub Bitmask & Submodule Pins | Z=0 PINS ]--------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(READERS_SUBMODULE_COUNT == 3 && READERS_INTERFACE_REV == 5);                                   // | || [A.1] PIN_CNT   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_MSKA  ||
    (READERS_BIT_SENTINELS | READERS_BIT_REGISTERS | READERS_BIT_TABLET) == READERS_MASK_ALL                         // | || [A.1] PIN_MSKB1 ||
        && READERS_MASK_ALL == 0x07                                                                                  // | || [A.1] PIN_MSKB2 ||
);                                                                                                                   // | || [A.1] PIN_MSK   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Composite Floor 4 Readers Orchestrator Self-Audit | Z=0 AUDIT ]-----------------------------+ || [A.2] Z=0 BOX   ||
/** Audits `sentinels`, `registers`, `tablet` & `0x00..=0x07` limb coherence cleanly. */                             // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic if any Floor 4 limb or `0x00..=0x07` invariant drifts. */                              // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::readers::readers_self_audit().is_ok()); */                                              // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn readers_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    if !readers_mask_is_coherent(0x00) || !readers_mask_is_coherent(0x01)                                            // | || [A.2] SA_M01    ||
        || !readers_mask_is_coherent(0x02) || !readers_mask_is_coherent(0x04)                                        // | || [A.2] SA_M24    ||
        || !readers_mask_is_coherent(0x07) || readers_mask_is_coherent(0x08)                                         // | || [A.2] SA_MBAD   ||
    {                                                                                                                // | || [A.2] SA_MB     ||
        return Err("readers self-audit failed: limb coherence gate drifted");                                        // | || [A.2] SA_MERR   ||
    }                                                                                                                // | || [A.2] SA_ME     ||
    sentinels::sentinel_reader_self_audit()?;                                                                        // | || [A.2] SA_SNT    ||
    registers::register_reader_self_audit()?;                                                                        // | || [A.2] SA_REG    ||
    tablet::tablet_reader_self_audit()?;                                                                             // | || [A.2] SA_TAB    ||
    if sentinels::SENTINEL_READER_MODULE_ID.is_empty()                                                               // | || [A.2] SA_ID1    ||
        || registers::REGISTER_READER_MODULE_ID.is_empty()                                                           // | || [A.2] SA_ID2    ||
        || tablet::TABLET_READER_MODULE_ID.is_empty()                                                                // | || [A.2] SA_ID3    ||
    {                                                                                                                // | || [A.2] SA_IDB    ||
        return Err("readers self-audit failed: limb module ID empty");                                               // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_IDE2   ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Floor 4 Hub Test Suite | Z=0 SUITE ]------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Re-Exported Surface & 8 Coherent Limb States)                                         // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_readers_sec1_always_pass_coherent_masks() {                                                              // | || [A.3] T1_FN     ||
        for m in [                                                                                                   // | || [A.3] T1_LP1    ||
            READERS_MASK_NONE, READERS_MASK_SENTINELS,                                                               // | || [A.3] T1_LP2    ||
            READERS_MASK_REGISTERS, READERS_MASK_TABLET, READERS_MASK_ALL,                                           // | || [A.3] T1_LP3    ||
        ] {                                                                                                          // | || [A.3] T1_LP     ||
            assert!(readers_mask_is_coherent(m));                                                                    // | || [A.3] T1_A1     ||
        }                                                                                                            // | || [A.3] T1_LPE    ||
        assert!(parse_sentinels_toml(b"").is_err());                                                                 // | || [A.3] T1_SN     ||
        assert!(parse_registers_toml(b"").is_err());                                                                 // | || [A.3] T1_RG     ||
        assert!(parse_any_document(b"").is_err());                                                                   // | || [A.3] T1_TB     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Out-of-Range High-Bit Mask Rejections)                                                 // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_readers_sec2_never_fail_invalid_mask_bits() {                                                            // | || [A.3] T2_FN     ||
        for bad in [0x08u8, 0x10, 0x40, 0x80, 0xFF] {                                                                // | || [A.3] T2_LP     ||
            assert!(!readers_mask_is_coherent(bad));                                                                 // | || [A.3] T2_A1     ||
        }                                                                                                            // | || [A.3] T2_LPE    ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Exact 8-of-8 Exhaustive Count & 0x07 Union)                                            // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_readers_sec3_invariants_exact_eight_of_eight() {                                                         // | || [A.3] T3_FN     ||
        let valid = (0u8..8).filter(|&m| readers_mask_is_coherent(m)).count();                                       // | || [A.3] T3_CNT    ||
        assert_eq!(valid, 8);                                                                                        // | || [A.3] T3_A1     ||
        assert_eq!(READERS_ACTIVE_MASK_RUST, 0x07);                                                                  // | || [A.3] T3_A2     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Composite Self-Audit & Hub Readiness)                                                   // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_readers_sec4_emergence_self_audit_and_readiness() {                                                      // | || [A.3] T4_FN     ||
        assert!(readers_self_audit().is_ok());                                                                       // | || [A.3] T4_A1     ||
        assert!(readers_all_leaves_ready());                                                                         // | || [A.3] T4_A2     ||
        assert!(is_readers_ready());                                                                                 // | || [A.3] T4_A3     ||
        assert_eq!(readers_status(), "READY");                                                                       // | || [A.3] T4_A4     ||
        assert_eq!(READERS_MODULE_ID, "omnicode.track0.bedrock.readers");                                            // | || [A.3] T4_A5     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Luke 4:44 Seal                                   || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms both TOML/.tablet readers pass preflight cleanly before higher OS layers wake up.        | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_readers_ready(), readers_status(), READERS_MODULE_ID & 4 T4 switch states.              | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 2 hub static asserts, readers_self_audit(), and 4 test sections.           | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PORT ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when all 3 Floor 4 readers pass [`readers_self_audit`]. */                                        // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_readers_ready() -> bool { readers_self_audit().is_ok() }                                                   // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 4 readers queries. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn readers_status() -> &'static str {                                                                            // | || [C.1] FN_STS1   ||
    if is_readers_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 2 hub pins + composite self_audit + 4 test sections green; 3 Floor 4 readers live.               | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Partial limb staged cleanly awaiting companion `.toml`, `.tablet`, or fallback mount.            | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Out-of-range limb bits, wall fracture, or TOML/tablet mismatch snaps transaction back.           | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Submodule ID drift or W^X shebang halts reader intake ahead of Track 1 dispatch.                 | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Readers Module Identity Seal | Z=0 SEAL ]--------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 Floor 4 readers orchestrator module. */                                     // | || [C.3] DOC_ID    ||
pub const READERS_MODULE_ID: &str = "omnicode.track0.bedrock.readers";                                               // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Luke 4:44) | Z=-1 SANCTUARY ]-----------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | PREACHING IN THE SYNAGOGUES OF GALILEE ] -------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Ecclesiastes 8:3 (open:WEB) [C71.212[+0+0+]]                                             : || [Z:-1] 3RD KEY  ||
// ||   :   "Don't be hasty to go out of his presence. Don't persist in an evil thing, for he does whatever pleases"    : || [Z:-1] VERSE    ||
// ||   :   "him,"                                                                                                      : || [Z:-1] VERSE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
