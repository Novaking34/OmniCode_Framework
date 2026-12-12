// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Leaf 2 27-Slot RegisterTable & Trace (Rust)           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/registers/table.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers.table                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 2 (27-Slot RegisterTable, Multi-ISA Labels, Trace & Prover)       | || [M.2] LAYER     ||
// || | @archetype     bedrock_module | zero_heap_nostd_leaf                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-12                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`RegisterTable` 27-slot contract)                                  | || [M.4] SYSTEM    ||
// || | @role          1:1 Rust no_std Mirror of registers/table.h (PlaneSpec, RegisterSpec, RegisterTable & Trace)     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 3 Leaf 2)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(27) compile-time canonical contract & O(27^2) symmetry/uniqueness prover with zero allocations | || [M.5] SCALE     ||
// || | @seams         in: registers/{types,bank}.rs, scan | out: registers/mod.rs, readers/, registers/table.h         | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero unsafe, zero dynamic allocations).      | || [M.6] INVAR 2   ||
// || |                3. Canonical 27-slot RegisterTable matches data/abi/registers/registers.{toml,tablet} & table.h. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Isaiah 28:21                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "For the LORD shall rise up as in mount Perazim, he shall be wroth as in the valley of Gibeon..."           : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Luke 4:22                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "All testified about him, and wondered at the gracious words which proceeded out of his mouth..."           : || [Z:-1] LIGHT    ||
// ||   : @principle     Lock 27-slot RegisterTable, multi-ISA labels, Trace provenance & 13/13 symmetry in no_std Rust : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:80eb75022fd6c0be5532e431:7e9052b2c468606e8805fe086b91a2d91d7490a4c3be9be1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Holds the complete 27-slot blueprint book of names, offsets & CPU labels cleanly.    : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Leaf 2 owning `PlaneSpec`, `RegisterSpec`, `RegisterTable`,           : || [Z:-1] ENGINE   ||
// ||   :     `RegisterTrace`, `canonical()`, and `validate_invariants()` 1:1 with `registers/table.h` and data/abi.    : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Plane, Spec, Table & Trace PODs  | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Imports | O.3 Capacities | O.4 Table & Trace PODs | O.5 Model | O.6 Gate                   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Contract | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 3 Leaf 2 `27`-slot [`RegisterTable`], [`RegisterSpec`] & [`RegisterTrace`]. */                             // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` 1:1 mirror of `include/bedrock/registers/table.h` plus provenance trace POD. */                      // | || [O.1] DOC_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Leaf 0..1 & Scan POD Intake Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] Z=0 BOX   ||
use super::bank::RegBank;                                                                                            // | || [O.2] USE_BNK   ||
use super::types::{                                                                                                  // | || [O.2] USE_T1    ||
    PLANE_COUNT, REGBANK_SIZE_BYTES, REGISTER_ADDRESS_MAX, REGISTER_ADDRESS_MIN,                                     // | || [O.2] USE_T2    ||
    REGISTER_SLOTS_TOTAL, RegisterPlane, STORED_SLOTS, WORD_BYTES, negate_tribble,                                   // | || [O.2] USE_T3    ||
};                                                                                                                   // | || [O.2] USE_TE    ||
use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};                                                  // | || [O.2] USE_SCN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Fixed Register Spec Capacity Pins | Z=0 BOUNDS ]-------------------------------------------------------+ || [O.3] Z=0 BOX   ||
/** Fixed byte capacity (`8`) for short register slot code (`"Z0"`, `"X+1"`, ...). */                                // | || [O.3] DOC_CCAP  ||
pub const REG_CODE_CAP: usize = 8;                                                                                   // | || [O.3] CCAP      ||
/** Fixed byte capacity (`16`) for register name, group & multi-ISA label fields. */                                 // | || [O.3] DOC_LCAP  ||
pub const REG_LABEL_CAP: usize = 16;                                                                                 // | || [O.3] LCAP      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Zero-Heap PlaneSpec, RegisterSpec, RegisterTable & Trace PODs | Z=0 SURFACE ]--------------------------+ || [O.4] Z=0 BOX   ||
/** Contiguous polarity plane descriptor parsed from `.toml` / `.tablet`. */                                         // | || [O.4] DOC_PSPEC ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct PlaneSpec {                                                                                               // | || [O.4] ST_PSPEC  ||
    /** Plane enum discriminator. */                                                                                 // | || [O.4] PS_PLD    ||
    pub plane: RegisterPlane,                                                                                        // | || [O.4] PS_PLANE  ||
    /** Ternary polarity (`-1`, `0`, `+1`). */                                                                       // | || [O.4] PS_POD    ||
    pub polarity: i8,                                                                                                // | || [O.4] PS_POL    ||
    /** Lowest register index belonging to this plane. */                                                            // | || [O.4] PS_MND    ||
    pub index_min: i8,                                                                                               // | || [O.4] PS_IMIN   ||
    /** Highest register index belonging to this plane. */                                                           // | || [O.4] PS_MXD    ||
    pub index_max: i8,                                                                                               // | || [O.4] PS_IMAX   ||
}                                                                                                                    // | || [O.4] PS_END    ||
/** Complete fixed-size descriptor for one architectural register (`-13..=+13`). */                                  // | || [O.4] DOC_RSPEC ||
#[repr(C)]                                                                                                           // | || [O.4] RS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] RS_DRV    ||
pub struct RegisterSpec {                                                                                            // | || [O.4] ST_RSPEC  ||
    /** Signed tribble index (`-13..=13`). */                                                                        // | || [O.4] RS_IDD    ||
    pub index: i8,                                                                                                   // | || [O.4] RS_IDX    ||
    /** Balanced 3-trit glyph representation (for example `b"00+"`, `b"000"`). */                                    // | || [O.4] RS_TRD    ||
    pub tribble: [u8; 3],                                                                                            // | || [O.4] RS_TRI    ||
    /** Short register code (`"Z0"`, `"X+1"`, `"S-1"`, `"E-9"`, etc.). */                                            // | || [O.4] RS_CDD    ||
    pub code: FixedStr<8>,                                                                                           // | || [O.4] RS_CODE   ||
    /** Canonical pronoun name (`"none"`, `"this"`, `"it"`, `"that"`, `"whose"`, ...). */                            // | || [O.4] RS_NMD    ||
    pub name: FixedStr<16>,                                                                                          // | || [O.4] RS_NAME   ||
    /** Functional hardware/systems alias (`"sink"`, `"cursor"`, `"value"`, `"rights"`, ...). */                     // | || [O.4] RS_ALD    ||
    pub alias: FixedStr<16>,                                                                                         // | || [O.4] RS_ALIAS  ||
    /** Owning polarity plane. */                                                                                    // | || [O.4] RS_PLD    ||
    pub plane: RegisterPlane,                                                                                        // | || [O.4] RS_PLN    ||
    /** Functional group tag (`"nav"`, `"pronoun"`, `"csr"`, `"ext"`, etc.). */                                      // | || [O.4] RS_GRD    ||
    pub group: FixedStr<16>,                                                                                         // | || [O.4] RS_GRP    ||
    /** Byte offset inside [`RegBank`], or `-1` for unbacked zero sink `Z0`. */                                      // | || [O.4] RS_OFD    ||
    pub storage_offset_bytes: i16,                                                                                   // | || [O.4] RS_OFF    ||
    /** Primary `x86_64` ABI mapping label. */                                                                       // | || [O.4] RS_X8D    ||
    pub x86_64: FixedStr<16>,                                                                                        // | || [O.4] RS_X86    ||
    /** Primary `ARM64` (`aarch64`) ABI mapping label. */                                                            // | || [O.4] RS_ARD    ||
    pub arm64: FixedStr<16>,                                                                                         // | || [O.4] RS_ARM    ||
    /** Primary `RISC-V` (`riscv64`) ABI mapping label. */                                                           // | || [O.4] RS_RVD    ||
    pub riscv64: FixedStr<16>,                                                                                       // | || [O.4] RS_RV     ||
}                                                                                                                    // | || [O.4] RS_END    ||
/** Full 27-slot register contract verified against `.toml` and `.tablet` files. */                                  // | || [O.4] DOC_TBL   ||
#[repr(C)]                                                                                                           // | || [O.4] TB_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] TB_DRV    ||
pub struct RegisterTable {                                                                                           // | || [O.4] ST_TBL    ||
    /** Minimum signed index (`-13`). */                                                                             // | || [O.4] TB_MND    ||
    pub address_min: i8,                                                                                             // | || [O.4] TB_AMIN   ||
    /** Maximum signed index (`+13`). */                                                                             // | || [O.4] TB_MXD    ||
    pub address_max: i8,                                                                                             // | || [O.4] TB_AMAX   ||
    /** Total architectural slots (`27`). */                                                                         // | || [O.4] TB_TTD    ||
    pub slots_total: u8,                                                                                             // | || [O.4] TB_TOT    ||
    /** Stored 64-bit slots (`26`). */                                                                               // | || [O.4] TB_STD    ||
    pub stored_slots: u8,                                                                                            // | || [O.4] TB_STOR   ||
    /** Word width in bytes (`8`). */                                                                                // | || [O.4] TB_WBD    ||
    pub word_bytes: u8,                                                                                              // | || [O.4] TB_WBYTE  ||
    /** Packed [`RegBank`] footprint in bytes (`208`). */                                                            // | || [O.4] TB_RBD    ||
    pub regbank_size_bytes: u16,                                                                                     // | || [O.4] TB_RBSZ   ||
    /** Four polarity plane definitions (`0`, `+1`, `-1`, `-1`). */                                                  // | || [O.4] TB_PLD    ||
    pub planes: [PlaneSpec; PLANE_COUNT],                                                                            // | || [O.4] TB_PLANES ||
    /** Canonical ordered 27 slots: `0`, `+1..+13`, `-1..-13`. */                                                    // | || [O.4] TB_END    ||
    pub entries: [RegisterSpec; REGISTER_SLOTS_TOTAL],                                                               // | || [O.4] TB_ENTS   ||
}                                                                                                                    // | || [O.4] TB_END_ST ||
/** Zero-heap provenance trace recording *where* every register entry loaded. */                                     // | || [O.4] DOC_TRC   ||
#[repr(C)]                                                                                                           // | || [O.4] TR_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] TR_DRV    ||
pub struct RegisterTrace {                                                                                           // | || [O.4] ST_TRC    ||
    /** Format parsed (`Toml` or `Tablet`). */                                                                       // | || [O.4] TR_FMD    ||
    pub format: SourceFormat,                                                                                        // | || [O.4] TR_FMT    ||
    /** Total source lines scanned across the input buffer. */                                                       // | || [O.4] TR_LSD    ||
    pub lines_scanned: u16,                                                                                          // | || [O.4] TR_LINES  ||
    /** Provenance span for `[layout]` / `ROOM 2.2` struct bounds. */                                                // | || [O.4] TR_HDD    ||
    pub header_origin: SourceOrigin,                                                                                 // | || [O.4] TR_HDR    ||
    /** Provenance spans for all `4` `[[planes]]` / `ROOM 2.3` rows. */                                              // | || [O.4] TR_PLD    ||
    pub plane_origins: [SourceOrigin; PLANE_COUNT],                                                                  // | || [O.4] TR_PLNS   ||
    /** Provenance spans for all `27` register slots (`0`, `+1..+13`, `-1..-13`). */                                 // | || [O.4] TR_END    ||
    pub entry_origins: [SourceOrigin; REGISTER_SLOTS_TOTAL],                                                         // | || [O.4] TR_ENTS   ||
}                                                                                                                    // | || [O.4] TR_END_ST ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Groups all 27 named register descriptors & provenance spans in fixed-size POD structs. : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap RegisterTable/Trace mirroring C registers/table.h 1:1.        : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] Z=-1 BOX ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : RegisterTable and RegisterTrace PODs aligned cleanly; entering Block 3 seed constructors & invariant prover.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Canonical Seed, Trace & Prover          | [Z:+1] BODY      || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Trace & Canonical Seed | [B.2] Invariant Symmetry Prover | WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Order & Body Cogs | Z=0 NAVIGATION MAP ]------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Canonical Constructors : `RegisterTrace::empty`, `empty_zeroed`, `canonical`.                | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   ABI & Symmetry Prover  : `validate_invariants` (208B, offsets, 4 planes & 13/13 pairs).      | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Compile-Time Canonical 27-Slot RegisterTable & Trace Seed | Z=0 COGS ]------------------------+ || [B.1] Z=0 BOX   ||
impl RegisterTrace {                                                                                                 // | || [B.1] IMPL_TRC  ||
    /** Initializes an empty zeroed trace stamped with `format`. */                                                  // | || [B.1] TRC_ED    ||
    #[inline]                                                                                                        // | || [B.1] TRC_EI    ||
    #[must_use]                                                                                                      // | || [B.1] TRC_EM    ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [B.1] TRC_E     ||
        Self {                                                                                                       // | || [B.1] TRC_E1    ||
            format,                                                                                                  // | || [B.1] TRC_E2    ||
            lines_scanned: 0,                                                                                        // | || [B.1] TRC_E3    ||
            header_origin: SourceOrigin::empty(format),                                                              // | || [B.1] TRC_E4    ||
            plane_origins: [SourceOrigin::empty(format); PLANE_COUNT],                                               // | || [B.1] TRC_E5    ||
            entry_origins: [SourceOrigin::empty(format); REGISTER_SLOTS_TOTAL],                                      // | || [B.1] TRC_E6    ||
        }                                                                                                            // | || [B.1] TRC_E7    ||
    }                                                                                                                // | || [B.1] TRC_EE    ||
}                                                                                                                    // | || [B.1] END_TRC   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.1] REG_ALLW  ||
const fn reg(                                                                                                        // | || [B.1] FN_REG    ||
    index: i8, tri: [u8; 3], code: &str, name: &str, alias: &str, plane: RegisterPlane,                              // | || [B.1] REG_P1    ||
    group: &str, storage_offset_bytes: i16, x86_64: &str, arm64: &str, riscv64: &str,                                // | || [B.1] REG_P2    ||
) -> RegisterSpec {                                                                                                  // | || [B.1] REG_RET   ||
    RegisterSpec {                                                                                                   // | || [B.1] REG_ST    ||
        index, tribble: tri, code: FixedStr::from_str_trunc(code),                                                   // | || [B.1] REG_F1A   ||
        name: FixedStr::from_str_trunc(name), alias: FixedStr::from_str_trunc(alias),                                // | || [B.1] REG_F1B   ||
        plane, group: FixedStr::from_str_trunc(group), storage_offset_bytes,                                         // | || [B.1] REG_F2    ||
        x86_64: FixedStr::from_str_trunc(x86_64), arm64: FixedStr::from_str_trunc(arm64),                            // | || [B.1] REG_F3    ||
        riscv64: FixedStr::from_str_trunc(riscv64),                                                                  // | || [B.1] REG_F4    ||
    }                                                                                                                // | || [B.1] REG_SE    ||
}                                                                                                                    // | || [B.1] FN_REGE   ||
impl RegisterTable {                                                                                                 // | || [B.1] IMPL_RT1  ||
    /** Returns an empty zeroed placeholder populated by `.toml`/`.tablet` readers. */                               // | || [B.1] RT_ZD     ||
    #[must_use]                                                                                                      // | || [B.1] RT_ZM     ||
    pub const fn empty_zeroed() -> Self {                                                                            // | || [B.1] RT_Z      ||
        let zp = PlaneSpec {                                                                                         // | || [B.1] RT_ZP1    ||
            plane: RegisterPlane::CenterEquilibrium, polarity: 0, index_min: 0, index_max: 0,                        // | || [B.1] RT_ZP2    ||
        };                                                                                                           // | || [B.1] RT_ZP3    ||
        let zr = RegisterSpec {                                                                                      // | || [B.1] RT_ZR     ||
            index: 0, tribble: *b"000", code: FixedStr::empty(), name: FixedStr::empty(),                            // | || [B.1] RT_ZR1    ||
            alias: FixedStr::empty(), plane: RegisterPlane::CenterEquilibrium,                                       // | || [B.1] RT_ZR2A   ||
            group: FixedStr::empty(), storage_offset_bytes: -1,                                                      // | || [B.1] RT_ZR2B   ||
            x86_64: FixedStr::empty(), arm64: FixedStr::empty(), riscv64: FixedStr::empty(),                         // | || [B.1] RT_ZR3    ||
        };                                                                                                           // | || [B.1] RT_ZRE    ||
        Self {                                                                                                       // | || [B.1] RT_ZS     ||
            address_min: 0, address_max: 0, slots_total: 0, stored_slots: 0, word_bytes: 0,                          // | || [B.1] RT_ZS1    ||
            regbank_size_bytes: 0, planes: [zp; PLANE_COUNT], entries: [zr; REGISTER_SLOTS_TOTAL],                   // | || [B.1] RT_ZS2    ||
        }                                                                                                            // | || [B.1] RT_ZSE    ||
    }                                                                                                                // | || [B.1] RT_ZE     ||
    /** Returns the pinned 27-slot register contract matching `data/abi/registers/registers.*`. */                   // | || [B.1] RT_CD     ||
    #[must_use]                                                                                                      // | || [B.1] RT_CM     ||
    pub const fn canonical() -> Self {                                                                               // | || [B.1] RT_C      ||
        Self {                                                                                                       // | || [B.1] RT_CS     ||
            address_min: REGISTER_ADDRESS_MIN, address_max: REGISTER_ADDRESS_MAX,                                    // | || [B.1] RT_C1     ||
            slots_total: REGISTER_SLOTS_TOTAL as u8, stored_slots: STORED_SLOTS as u8,                               // | || [B.1] RT_C2     ||
            word_bytes: WORD_BYTES as u8, regbank_size_bytes: REGBANK_SIZE_BYTES as u16,                             // | || [B.1] RT_C3     ||
            planes: [                                                                                                // | || [B.1] RT_CPL    ||
                PlaneSpec { plane: RegisterPlane::CenterEquilibrium, polarity: 0,                                    // | || [B.1] RT_CP0A   ||
                    index_min: 0, index_max: 0 },                                                                    // | || [B.1] RT_CP0B   ||
                PlaneSpec { plane: RegisterPlane::ExecPositive, polarity: 1,                                         // | || [B.1] RT_CP1A   ||
                    index_min: 1, index_max: 13 },                                                                   // | || [B.1] RT_CP1B   ||
                PlaneSpec { plane: RegisterPlane::CsrNegative, polarity: -1,                                         // | || [B.1] RT_CP2A   ||
                    index_min: -8, index_max: -1 },                                                                  // | || [B.1] RT_CP2B   ||
                PlaneSpec { plane: RegisterPlane::ExtReserved, polarity: -1,                                         // | || [B.1] RT_CP3A   ||
                    index_min: -13, index_max: -9 },                                                                 // | || [B.1] RT_CP3B   ||
            ],                                                                                                       // | || [B.1] RT_CPLE   ||
            entries: [                                                                                               // | || [B.1] RT_CEN    ||
                reg(0, *b"000", "Z0", "none", "sink", RegisterPlane::CenterEquilibrium, "zero_sink",                 // | || [B.1] RE_0A     ||
                    -1, "xor/drop", "XZR", "x0"),                                                                    // | || [B.1] RE_0B     ||
                reg(1, *b"00+", "X+1", "this", "cursor", RegisterPlane::ExecPositive, "nav", 0,                      // | || [B.1] RE_P1A    ||
                    "RBX/RIP", "X19", "s1"),                                                                         // | || [B.1] RE_P1B    ||
                reg(2, *b"0+-", "X+2", "mine", "home", RegisterPlane::ExecPositive, "nav", 8,                        // | || [B.1] RE_P2A    ||
                    "RBP", "X29/FP", "s0/fp"),                                                                       // | || [B.1] RE_P2B    ||
                reg(3, *b"0+0", "X+3", "ours", "spool", RegisterPlane::ExecPositive, "nav", 16,                      // | || [B.1] RE_P3A    ||
                    "R12", "X20", "s2"),                                                                             // | || [B.1] RE_P3B    ||
                reg(4, *b"0++", "X+4", "it", "value", RegisterPlane::ExecPositive, "value", 24,                      // | || [B.1] RE_P4A    ||
                    "RAX", "X0/X21", "a0/s3"),                                                                       // | || [B.1] RE_P4B    ||
                reg(5, *b"+--", "X+5", "i", "self", RegisterPlane::ExecPositive, "pronoun", 32,                      // | || [B.1] RE_P5A    ||
                    "RDI", "X22", "s4"),                                                                             // | || [B.1] RE_P5B    ||
                reg(6, *b"+-0", "X+6", "you", "caller", RegisterPlane::ExecPositive, "pronoun", 40,                  // | || [B.1] RE_P6A    ||
                    "RSI", "X23", "s5"),                                                                             // | || [B.1] RE_P6B    ||
                reg(7, *b"+-+", "X+7", "they", "other", RegisterPlane::ExecPositive, "pronoun", 48,                  // | || [B.1] RE_P7A    ||
                    "RDX", "X24", "s6"),                                                                             // | || [B.1] RE_P7B    ||
                reg(8, *b"+0-", "X+8", "myself", "state", RegisterPlane::ExecPositive, "state", 56,                  // | || [B.1] RE_P8A    ||
                    "RCX", "X25", "s7"),                                                                             // | || [B.1] RE_P8B    ||
                reg(9, *b"+00", "X+9", "each", "turn", RegisterPlane::ExecPositive, "state", 64,                     // | || [B.1] RE_P9A    ||
                    "R8", "X26", "s8"),                                                                              // | || [B.1] RE_P9B    ||
                reg(10, *b"+0+", "X+10", "all", "limit", RegisterPlane::ExecPositive, "state", 72,                   // | || [B.1] RE_P10A   ||
                    "R9", "X27", "s9"),                                                                              // | || [B.1] RE_P10B   ||
                reg(11, *b"++-", "X+11", "whom", "source", RegisterPlane::ExecPositive, "flow", 80,                  // | || [B.1] RE_P11A   ||
                    "R10", "X28", "s10"),                                                                            // | || [B.1] RE_P11B   ||
                reg(12, *b"++0", "X+12", "which", "target", RegisterPlane::ExecPositive, "flow", 88,                 // | || [B.1] RE_P12A   ||
                    "R11", "X9", "s11"),                                                                             // | || [B.1] RE_P12B   ||
                reg(13, *b"+++", "X+13", "we", "link", RegisterPlane::ExecPositive, "link", 96,                      // | || [B.1] RE_P13A   ||
                    "R13", "X30/LR", "ra/x1"),                                                                       // | || [B.1] RE_P13B   ||
                reg(-1, *b"00-", "S-1", "that", "ground", RegisterPlane::CsrNegative, "csr", 104,                    // | || [B.1] RE_N1A    ||
                    "CR3/ptr", "TTBR0_EL1", "satp"),                                                                 // | || [B.1] RE_N1B    ||
                reg(-2, *b"0-+", "S-2", "theirs", "domain", RegisterPlane::CsrNegative, "csr", 112,                  // | || [B.1] RE_N2A    ||
                    "CR2/GDT", "FAR/VBAR", "stval/pmp"),                                                             // | || [B.1] RE_N2B    ||
                reg(-3, *b"0-0", "S-3", "its", "local", RegisterPlane::CsrNegative, "csr", 120,                      // | || [B.1] RE_N3A    ||
                    "FS_BASE", "TPIDR_EL1", "tp/x4"),                                                                // | || [B.1] RE_N3B    ||
                reg(-4, *b"0--", "S-4", "itself", "truth", RegisterPlane::CsrNegative, "csr", 128,                   // | || [B.1] RE_N4A    ||
                    "RFLAGS/err", "NZCV/ESR", "scause"),                                                             // | || [B.1] RE_N4B    ||
                reg(-5, *b"-++", "S-5", "me", "shield", RegisterPlane::CsrNegative, "csr", 136,                      // | || [B.1] RE_N5A    ||
                    "CR0/CR4", "SCTLR_EL1", "mstatus"),                                                              // | || [B.1] RE_N5B    ||
                reg(-6, *b"-+0", "S-6", "yourself", "clock", RegisterPlane::CsrNegative, "csr", 144,                 // | || [B.1] RE_N6A    ||
                    "RDTSC", "CNTVCT_EL0", "rdcycle"),                                                               // | || [B.1] RE_N6B    ||
                reg(-7, *b"-+-", "S-7", "them", "bus", RegisterPlane::CsrNegative, "csr", 152,                       // | || [B.1] RE_N7A    ||
                    "hal_ptr", "hal_ptr", "hal_ptr"),                                                                // | || [B.1] RE_N7B    ||
                reg(-8, *b"-0+", "S-8", "whose", "rights", RegisterPlane::CsrNegative, "csr", 160,                   // | || [B.1] RE_N8A    ||
                    "cap48_u64", "cap48_u64", "cap48_u64"),                                                          // | || [B.1] RE_N8B    ||
                reg(-9, *b"-00", "E-9", "any", "irq", RegisterPlane::ExtReserved, "ext", 168,                        // | || [B.1] RE_N9A    ||
                    "IDT/tf_ptr", "ELR/tf_ptr", "sepc/tf_ptr"),                                                      // | || [B.1] RE_N9B    ||
                reg(-10, *b"-0-", "E-10", "some", "dma", RegisterPlane::ExtReserved, "ext", 176,                     // | || [B.1] RE_N10A   ||
                    "dma_ring", "dma_ring", "dma_ring"),                                                             // | || [B.1] RE_N10B   ||
                reg(-11, *b"--+", "E-11", "those", "vector", RegisterPlane::ExtReserved, "ext", 184,                 // | || [B.1] RE_N11A   ||
                    "XMM/MXCSR", "NEON/FPCR", "RVV/fcsr"),                                                           // | || [B.1] RE_N11B   ||
                reg(-12, *b"--0", "E-12", "these", "surface", RegisterPlane::ExtReserved, "ext",                     // | || [B.1] RE_N12A   ||
                    192, "gpu_vram", "gpu_vram", "gpu_vram"),                                                        // | || [B.1] RE_N12B   ||
                reg(-13, *b"---", "E-13", "us", "power", RegisterPlane::ExtReserved, "ext", 200,                     // | || [B.1] RE_N13A   ||
                    "pwr_therm", "pwr_therm", "pwr_therm"),                                                          // | || [B.1] RE_N13B   ||
            ],                                                                                                       // | || [B.1] RT_CENE   ||
        }                                                                                                            // | || [B.1] RT_CSE    ||
    }                                                                                                                // | || [B.1] RT_CE     ||
}                                                                                                                    // | || [B.1] END_RT1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} RegisterTable ABI, Multi-ISA & 13/13 Symmetry Prover | Z=0 COGS ]-----------------------------+ || [B.2] Z=0 BOX   ||
impl RegisterTable {                                                                                                 // | || [B.2] IMPL_RT2  ||
    /** Validates `208`B footprint, offsets, 4 planes, multi-ISA tags & 13/13 tribble symmetry. */                   // | || [B.2] VAL_DOC1  ||
    /** */                                                                                                           // | || [B.2] VAL_DOC2  ||
    /** # Errors */                                                                                                  // | || [B.2] VAL_DOC3  ||
    /** Returns [`ScanError::ParityMismatch`] on any ABI, plane, or symmetry breach. */                              // | || [B.2] VAL_DOC4  ||
    pub fn validate_invariants(&self) -> Result<(), ScanError> {                                                     // | || [B.2] FN_VAL    ||
        if self.address_min != REGISTER_ADDRESS_MIN                                                                  // | || [B.2] VL_H1     ||
            || self.address_max != REGISTER_ADDRESS_MAX                                                              // | || [B.2] VL_H2     ||
            || self.slots_total as usize != REGISTER_SLOTS_TOTAL                                                     // | || [B.2] VL_H3     ||
            || self.stored_slots as usize != STORED_SLOTS                                                            // | || [B.2] VL_H4     ||
            || self.word_bytes as usize != WORD_BYTES                                                                // | || [B.2] VL_H5     ||
            || self.regbank_size_bytes as usize != REGBANK_SIZE_BYTES                                                // | || [B.2] VL_H6     ||
        {                                                                                                            // | || [B.2] VL_HB     ||
            return Err(ScanError::ParityMismatch);                                                                   // | || [B.2] VL_HERR   ||
        }                                                                                                            // | || [B.2] VL_HE     ||
        for (i, p) in self.planes.iter().enumerate() {                                                               // | || [B.2] VL_PLP    ||
            let pol_ok = p.polarity == p.plane.polarity();                                                           // | || [B.2] VL_PPOL   ||
            if p.plane as usize != i || !pol_ok || p.index_min > p.index_max {                                       // | || [B.2] VL_PCHK   ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.2] VL_PERR   ||
            }                                                                                                        // | || [B.2] VL_PE     ||
        }                                                                                                            // | || [B.2] VL_PLPE   ||
        if self.entries[0].index != 0                                                                                // | || [B.2] VL_Z01    ||
            || self.entries[0].plane != RegisterPlane::CenterEquilibrium                                             // | || [B.2] VL_Z02    ||
            || self.entries[0].tribble != *b"000"                                                                    // | || [B.2] VL_Z03    ||
            || self.entries[0].storage_offset_bytes != -1                                                            // | || [B.2] VL_Z04    ||
        {                                                                                                            // | || [B.2] VL_Z0B    ||
            return Err(ScanError::ParityMismatch);                                                                   // | || [B.2] VL_ZERR   ||
        }                                                                                                            // | || [B.2] VL_Z0E    ||
        for k in 1i8..=13 {                                                                                          // | || [B.2] VL_KLP    ||
            let pos = &self.entries[k as usize];                                                                     // | || [B.2] VL_POS    ||
            let neg = &self.entries[(13 + k) as usize];                                                              // | || [B.2] VL_NEG    ||
            if pos.index != k                                                                                        // | || [B.2] VL_K1     ||
                || neg.index != -k                                                                                   // | || [B.2] VL_K2     ||
                || Self::offset_mismatch(k, pos.storage_offset_bytes)                                                // | || [B.2] VL_K3     ||
                || Self::offset_mismatch(-k, neg.storage_offset_bytes)                                               // | || [B.2] VL_K4     ||
                || negate_tribble(pos.tribble) != neg.tribble                                                        // | || [B.2] VL_K5     ||
                || negate_tribble(neg.tribble) != pos.tribble                                                        // | || [B.2] VL_K6     ||
            {                                                                                                        // | || [B.2] VL_KB     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.2] VL_KERR   ||
            }                                                                                                        // | || [B.2] VL_KE     ||
        }                                                                                                            // | || [B.2] VL_KLPE   ||
        for i in 0..REGISTER_SLOTS_TOTAL {                                                                           // | || [B.2] VL_ULP    ||
            let e = &self.entries[i];                                                                                // | || [B.2] VL_EP     ||
            if RegisterPlane::for_index(e.index) != Some(e.plane)                                                    // | || [B.2] VL_U0     ||
                || e.code.len == 0 || e.name.len == 0 || e.alias.len == 0 || e.group.len == 0                        // | || [B.2] VL_U1     ||
                || e.x86_64.len == 0 || e.arm64.len == 0 || e.riscv64.len == 0 || e.name == e.alias                  // | || [B.2] VL_U2     ||
            {                                                                                                        // | || [B.2] VL_UB     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.2] VL_UERR   ||
            }                                                                                                        // | || [B.2] VL_UE     ||
            for other in self.entries.iter().skip(i + 1) {                                                           // | || [B.2] VL_U2LP   ||
                if e.name == other.name                                                                              // | || [B.2] VL_UNQ1   ||
                    || e.alias == other.alias                                                                        // | || [B.2] VL_UNQ1B  ||
                    || e.name == other.alias                                                                         // | || [B.2] VL_UNQ1C  ||
                    || e.alias == other.name                                                                         // | || [B.2] VL_UNQ1D  ||
                    || e.code == other.code                                                                          // | || [B.2] VL_UNQ1E  ||
                {                                                                                                    // | || [B.2] VL_UNQ2B  ||
                    return Err(ScanError::ParityMismatch);                                                           // | || [B.2] VL_UNQ2   ||
                }                                                                                                    // | || [B.2] VL_UNQ3   ||
            }                                                                                                        // | || [B.2] VL_U2E    ||
        }                                                                                                            // | || [B.2] VL_ULPE   ||
        Ok(())                                                                                                       // | || [B.2] VL_OK     ||
    }                                                                                                                // | || [B.2] FN_VALE   ||
    /** Looks up a register descriptor by canonical pronoun name or functional alias token. */                       // | || [B.2] LKP_DOC   ||
    #[must_use]                                                                                                      // | || [B.2] LKP_MU    ||
    pub fn lookup_by_token(&self, token: &[u8]) -> Option<&RegisterSpec> {                                           // | || [B.2] FN_LKP    ||
        if token.is_empty() { return None; }                                                                         // | || [B.2] LKP_EMP   ||
        self.entries.iter().find(|e| {                                                                               // | || [B.2] LKP_FND   ||
            e.name.as_str().as_bytes() == token || e.alias.as_str().as_bytes() == token                              // | || [B.2] LKP_CMP   ||
        })                                                                                                           // | || [B.2] LKP_END   ||
    }                                                                                                                // | || [B.2] FN_LKPE   ||
    #[inline]                                                                                                        // | || [B.2] OM_INL    ||
    const fn offset_mismatch(index: i8, offset: i16) -> bool {                                                       // | || [B.2] FN_OM     ||
        match RegBank::storage_offset_for_index(index) {                                                             // | || [B.2] OM_BD1    ||
            Some(expected) => expected != offset,                                                                    // | || [B.2] OM_BD2    ||
            None => true,                                                                                            // | || [B.2] OM_BD3    ||
        }                                                                                                            // | || [B.2] OM_BD4    ||
    }                                                                                                                // | || [B.2] FN_OME    ||
}                                                                                                                    // | || [B.2] END_RT2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] ----------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Generates & checks all 27 register rows so disk schemas never drift from silicon code. : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 2 table verifier.    : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] -------------------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 3 Capacity Pins, Self-Audit & 4-Section Suite                  | [Z:+1] AUDIT     || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 3 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] 3 Cap/Slot Pins | [A.2] [VALIDATE] reg_table_self_audit | [A.3] 4 Unit Tests             :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Proves canonical 27-slot register blueprints verify cleanly before disk readers parse.    :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Verification locks 3 const asserts; Validation runs reg_table_self_audit & 4 tests.        :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=Valid Table | Throw=ScanError::ParityMismatch | Tripwire=self_audit (+1/0/-1)       :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=3|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time RegisterTable Slot & Capacity Pins | Z=0 PINS ]----------------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(REG_CODE_CAP == 8 && REG_LABEL_CAP == 16);                                                     // | || [A.1] PIN_CAP   ||
const _: () = assert!(RegisterTable::canonical().entries.len() == REGISTER_SLOTS_TOTAL);                             // | || [A.1] PIN_CAN   ||
const _: () = assert!(RegisterTable::canonical().planes.len() == PLANE_COUNT);                                       // | || [A.1] PIN_PLN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory RegisterTable Self-Audit | Z=0 AUDIT ]---------------------------------------+ || [A.2] Z=0 BOX   ||
/** Audits canonical [`RegisterTable`], [`RegisterTrace::empty`], and invariant rejections. */                       // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic if canonical validation or `RegisterTrace` initialization drifts. */                   // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::registers::table::reg_table_self_audit().is_ok()); */                                   // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn reg_table_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let canonical = RegisterTable::canonical();                                                                      // | || [A.2] SA_CAN    ||
    if canonical.validate_invariants().is_err() {                                                                    // | || [A.2] SA_VAL    ||
        return Err("registers::table self-audit failed: canonical table invalid");                                   // | || [A.2] SA_VERR   ||
    }                                                                                                                // | || [A.2] SA_VE     ||
    if RegisterTable::empty_zeroed().validate_invariants() != Err(ScanError::ParityMismatch) {                       // | || [A.2] SA_ZRO    ||
        return Err("registers::table self-audit failed: zeroed table accepted");                                     // | || [A.2] SA_ZERR   ||
    }                                                                                                                // | || [A.2] SA_ZE     ||
    let trace = RegisterTrace::empty(SourceFormat::Toml);                                                            // | || [A.2] SA_TRC    ||
    if trace.lines_scanned != 0 || trace.entry_origins.len() != REGISTER_SLOTS_TOTAL {                               // | || [A.2] SA_TCH    ||
        return Err("registers::table self-audit failed: RegisterTrace shape drifted");                               // | || [A.2] SA_TER    ||
    }                                                                                                                // | || [A.2] SA_TCE    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 2 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Canonical Table & Trace Constructor)                                                  // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_reg_table_sec1_always_pass_canonical_and_trace() {                                                       // | || [A.3] T1_FN     ||
        let tbl = RegisterTable::canonical();                                                                        // | || [A.3] T1_TBL    ||
        assert!(tbl.validate_invariants().is_ok());                                                                  // | || [A.3] T1_A1     ||
        assert_eq!(tbl.entries[0].name.as_str(), "none");                                                            // | || [A.3] T1_A2     ||
        assert_eq!(tbl.entries[0].alias.as_str(), "sink");                                                           // | || [A.3] T1_A2B    ||
        assert_eq!(tbl.lookup_by_token(b"rights").map(|e| e.index), Some(-8));                                       // | || [A.3] T1_A2C    ||
        assert_eq!(tbl.lookup_by_token(b"bus").map(|e| e.index), Some(-7));                                          // | || [A.3] T1_A2D    ||
        let trace = RegisterTrace::empty(SourceFormat::Tablet);                                                      // | || [A.3] T1_TRC    ||
        assert_eq!(trace.format, SourceFormat::Tablet);                                                              // | || [A.3] T1_A3     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Broken Symmetry & Plane Mismatch Rejection)                                            // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_reg_table_sec2_never_fail_broken_invariants() {                                                          // | || [A.3] T2_FN     ||
        let mut broken = RegisterTable::canonical();                                                                 // | || [A.3] T2_BRK    ||
        broken.entries[14].tribble = *b"+++";                                                                        // | || [A.3] T2_M1     ||
        assert_eq!(broken.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.3] T2_A1     ||
        let mut bad_plane = RegisterTable::canonical();                                                              // | || [A.3] T2_BP     ||
        bad_plane.entries[14].plane = RegisterPlane::ExecPositive;                                                   // | || [A.3] T2_M2     ||
        assert_eq!(bad_plane.validate_invariants(), Err(ScanError::ParityMismatch));                                 // | || [A.3] T2_A2     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (13/13 Tribble Negation Mirror & Offsets)                                               // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_reg_table_sec3_invariants_tribble_mirror() {                                                             // | || [A.3] T3_FN     ||
        let table = RegisterTable::canonical();                                                                      // | || [A.3] T3_TBL    ||
        for k in 1i8..=13 {                                                                                          // | || [A.3] T3_LP     ||
            assert_eq!(negate_tribble(table.entries[k as usize].tribble),                                            // | || [A.3] T3_NEG1   ||
                table.entries[(13 + k) as usize].tribble);                                                           // | || [A.3] T3_NEG2   ||
            assert!(!RegisterTable::offset_mismatch(                                                                 // | || [A.3] T3_OFFA   ||
                k, table.entries[k as usize].storage_offset_bytes));                                                 // | || [A.3] T3_OFF    ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 2 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_reg_table_sec4_emergence_readiness() {                                                                   // | || [A.3] T4_FN     ||
        assert!(reg_table_self_audit().is_ok());                                                                     // | || [A.3] T4_A1     ||
        assert!(is_reg_table_ready());                                                                               // | || [A.3] T4_A2     ||
        assert_eq!(reg_table_status(), "READY");                                                                     // | || [A.3] T4_A3     ||
        assert_eq!(REG_TABLE_MODULE_ID, "omnicode.track0.bedrock.registers.table");                                  // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 2 Readiness, T4 Switch Positions & Closing Seal                   | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 27 register descriptors pass canonical & 13/13 mirror checks before readers run.     | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_reg_table_ready(), reg_table_status(), REG_TABLE_MODULE_ID & T4 switches cleanly.       | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 3 static pins and reg_table_self_audit() in Block 4.                       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 2 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 3 Leaf 2 (`registers::table`) passes [`reg_table_self_audit`]. */                      // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::registers::table::is_reg_table_ready()); */                                             // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_reg_table_ready() -> bool { reg_table_self_audit().is_ok() }                                               // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 3 Leaf 2 diagnostics. */                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn reg_table_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_reg_table_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 3 static pins + self_audit green; 27-slot canonical table & trace ready for dual readers.        | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Empty placeholder table allocated cleanly awaiting .toml / .tablet schema hydration.             | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> ParityMismatch trapped cleanly on skewed plane, offset, duplicate name/code, or 13/13 asymmetry. | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Compile-time slot count or fixed capacity drift locks Floor 3 table validation pre-boot.         | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 3 Leaf 2 Module Identity Seal | Z=0 SEAL ]---------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 3 Leaf 2 (`registers::table`). */                                   // | || [C.3] DOC_ID    ||
pub const REG_TABLE_MODULE_ID: &str = "omnicode.track0.bedrock.registers.table";                                     // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS | Z=-1 SANCTUARY ]-------------------------------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | VERIFY 27-SLOT REGISTER TABLE ] ----------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key 2 Chronicles 18:6 (open:WEB) [C47.129[00+0-]]                                            : || [Z:-1] 3RD REF  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
