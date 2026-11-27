// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Signed Tribble Register Bank (-13..0..+13) & Cache-Aligned ABI| [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/registers/mod.rs                           | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers                                                                | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Signed Tribble Registers)                                 | || [M.2] LAYER     ||
// || | @archetype     bedrock | signed_tribble_regbank_abi                                                             | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`RegBank` / `AlignedRegBank` / `omnicode_regbank_t`)               | || [M.4] SYSTEM    ||
// || | @role          Pin 208B 27-Slot Register ABI, 256B AlignedRegBank, Parity Table & Invariants                    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP 208B/256B Stride)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std pure core | C registers.h ABI parity                                | || [M.5] CHASSIS   ||
// || | @scale         O(1) slot R/W; 208B RegBank (< half 512B sector), 256B (4x64B) SMP stride                        | || [M.5] SCALE     ||
// || | @seams         in: data/abi/registers.{toml,tablet} | peers: include/bedrock/registers/ | out: lib.rs           | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. 27 signed tribble slots (-13..0..+13); 26 stored x 8B = 208B; Z0 drops writes.                | || [M.6] INVAR 2   ||
// || |                3. AlignedRegBank (256B, 64B-aligned) avoids false sharing across L1/L2 cache lines.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Exodus 30:34                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD said unto Moses, Take unto thee sweet spices, stacte, and onycha, and galbanum;               : || [Z:-1] ANCHOR   ||
// ||   :    these sweet spices with pure frankincense: of each shall there be a like weight:"                          : || [Z:-1] ANCHOR2  ||
// ||   : @scripture_web Exodus 26:2                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "The length of each curtain shall be twenty-eight cubits, and the breadth of each curtain                   : || [Z:-1] LIGHT    ||
// ||   :    four cubits: all the curtains shall have one measure."                                                     : || [Z:-1] LIGHT2   ||
// ||   : @principle     Signed tribble register bank balances 27 hardware slots across 208B and 256B cache strides     : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4093ec7bc10592c7b7fd65db:acd683a1c5f802c2cbc52d96277859f83f43479c21bd1343      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Gives the CPU 27 clearly named fast slots balanced around zero (`discard`):          : || [Z:-1] HUMAN    ||
// ||   :     positive slots mirror human pronouns (`head`, `home`, `it`, `self`, `other`) while negative track truth.  : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Pins 208B #[repr(C)] RegBank, 256B align(64) AlignedRegBank,          : || [Z:-1] ENGINE   ||
// ||   :     multi-ISA table parity (x86_64/ARM64/RISC-V), and 13/13 balanced tribble negation symmetry.               : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual Reader, Silicon Bounds & ABI PODs             || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs/Mod | O.2 Imports | O.3 Silicon/ABI Consts | O.4 POD Types | O.5 Model | O.6 Posture             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Submodule Mount | Z=0 MACHINE SURFACE ]-----------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Signed tribble register bank (`-13..=13`, `208` B [`RegBank`], */                                                // | || [O.1] DOC_M1A   ||
/*! `256` B [`crate::registers::AlignedRegBank`]) and dual `.toml`/`.tablet` readers. */                             // | || [O.1] DOC_M1B   ||
/*! */                                                                                                               // | || [O.1] DOC_M3    ||
/*! # Examples */                                                                                                    // | || [O.1] DOC_M4    ||
/*! */                                                                                                               // | || [O.1] DOC_M5    ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M6    ||
/*! use omnicode_track0::registers::{AlignedRegBank, RegBank, RegisterTable}; */                                     // | || [O.1] DOC_M7    ||
/*! let mut aligned = AlignedRegBank::zeroed(); */                                                                   // | || [O.1] DOC_M8    ||
/*! aligned.write(4, 0xCAFE_BABE).unwrap(); */                                                                       // | || [O.1] DOC_M9    ||
/*! assert_eq!(aligned.read(4), Ok(0xCAFE_BABE)); */                                                                 // | || [O.1] DOC_M10   ||
/*! assert_eq!(core::mem::size_of::<RegBank>(), 208); */                                                             // | || [O.1] DOC_M11   ||
/*! assert_eq!(core::mem::size_of::<AlignedRegBank>(), 256); */                                                      // | || [O.1] DOC_M12   ||
/*! assert!(RegisterTable::canonical().validate_invariants().is_ok()); */                                            // | || [O.1] DOC_M13   ||
/*! ``` */                                                                                                           // | || [O.1] DOC_M14   ||
/** Dual zero-heap `.toml` and `.tablet` register table parser submodule. */                                         // | || [O.1] DOC_RDR   ||
pub mod reader;                                                                                                      // | || [O.1] MOD_RDR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Pure Core Imports & Sibling Bedrock Anchors | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] Z=0 BOX   ||
use core::mem::{align_of, offset_of, size_of};                                                                       // | || [O.2] CORE_MEM  ||
use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};                                                  // | || [O.2] USE_SCN   ||
use crate::{CACHELINE_BYTES, CACHELINE_BYTES_MAX, CACHELINE_BYTES_MIN, REGBANK_STRIDE_BYTES};                        // | || [O.2] USE_CL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Architectural Bounds, Header Parity & Silicon-Cell Strides | Z=0 BOUNDS ]------------------------------+ || [O.3] Z=0 BOX   ||
/** Minimum signed tribble register address (`-13` / `E-13` / `---`). */                                             // | || [O.3] DOC_AMIN  ||
pub const REGISTER_ADDRESS_MIN: i8 = -13;                                                                            // | || [O.3] ADDR_MIN  ||
/** Maximum signed tribble register address (`+13` / `X+13` / `+++`). */                                             // | || [O.3] DOC_AMAX  ||
pub const REGISTER_ADDRESS_MAX: i8 = 13;                                                                             // | || [O.3] ADDR_MAX  ||
/** Total architectural tribble slots (`-13..0..+13` = `27`). */                                                     // | || [O.3] DOC_TOT   ||
pub const REGISTER_SLOTS_TOTAL: usize = 27;                                                                          // | || [O.3] SLOTS_TOT ||
/** Stored RAM-backed 64-bit slots inside [`RegBank`] (`26`, excluding `Z0`). */                                     // | || [O.3] DOC_STOR  ||
pub const STORED_SLOTS: usize = 26;                                                                                  // | || [O.3] STORED    ||
/** Architectural index of the unbacked center equilibrium zero sink (`discard`). */                                 // | || [O.3] DOC_ZSINK ||
pub const ZERO_SINK_INDEX: i8 = 0;                                                                                   // | || [O.3] ZERO_SINK ||
/** Number of positive execution & pronoun register slots (`+1..=+13` = `13`). */                                    // | || [O.3] DOC_ECNT  ||
pub const EXEC_SLOT_COUNT: usize = 13;                                                                               // | || [O.3] EXEC_CNT  ||
/** Number of negative silicon CSR register slots (`-1..=-8` = `8`). */                                              // | || [O.3] DOC_CCNT  ||
pub const CSR_SLOT_COUNT: usize = 8;                                                                                 // | || [O.3] CSR_CNT   ||
/** Number of negative reserved extension lanes (`-9..=-13` = `5`). */                                               // | || [O.3] DOC_XCNT  ||
pub const EXT_SLOT_COUNT: usize = 5;                                                                                 // | || [O.3] EXT_CNT   ||
/** Bit width of every stored register word (`64`). */                                                               // | || [O.3] DOC_WBITS ||
pub const WORD_BITS: u8 = 64;                                                                                        // | || [O.3] WORD_BITS ||
/** Byte width of every stored register word (`8`). */                                                               // | || [O.3] DOC_WBYTE ||
pub const WORD_BYTES: usize = 8;                                                                                     // | || [O.3] WORD_BYTE ||
/** Exact C/Rust ABI size of [`RegBank`] (`26 * 8 = 208` bytes). */                                                  // | || [O.3] DOC_RBSZ  ||
pub const REGBANK_SIZE_BYTES: usize = 208;                                                                           // | || [O.3] RB_SIZE   ||
/** Byte offset of positive execution plane (`+1..=+13`) inside [`RegBank`]. */                                      // | || [O.3] DOC_EXOFF ||
pub const EXEC_PLANE_OFFSET: usize = 0;                                                                              // | || [O.3] EXEC_OFF  ||
/** Byte size of positive execution plane inside [`RegBank`] (`13 * 8 = 104`). */                                    // | || [O.3] DOC_EXSZ  ||
pub const EXEC_PLANE_SIZE_BYTES: usize = 104;                                                                        // | || [O.3] EXEC_SIZE ||
/** Byte offset of negative hardware CSR plane (`-1..=-8`) inside [`RegBank`]. */                                    // | || [O.3] DOC_CROFF ||
pub const CSR_PLANE_OFFSET: usize = 104;                                                                             // | || [O.3] CSR_OFF   ||
/** Byte size of negative hardware CSR plane inside [`RegBank`] (`8 * 8 = 64`). */                                   // | || [O.3] DOC_CRSZ  ||
pub const CSR_PLANE_SIZE_BYTES: usize = 64;                                                                          // | || [O.3] CSR_SIZE  ||
/** Byte offset of reserved extension lanes (`-9..=-13`) inside [`RegBank`]. */                                      // | || [O.3] DOC_ETOFF ||
pub const EXT_PLANE_OFFSET: usize = 168;                                                                             // | || [O.3] EXT_OFF   ||
/** Byte size of negative extension plane inside [`RegBank`] (`5 * 8 = 40`). */                                      // | || [O.3] DOC_ETSZ  ||
pub const EXT_PLANE_SIZE_BYTES: usize = 40;                                                                          // | || [O.3] EXT_SIZE  ||
/** Combined byte size of negative CSR + extension planes (`104` B). */                                              // | || [O.3] DOC_NEGSZ ||
pub const NEG_PLANES_SIZE_BYTES: usize = 104;                                                                        // | || [O.3] NEG_SIZE  ||
/** Standard sector alignment size (`512` bytes) for FaithNet/storage checks. */                                     // | || [O.3] DOC_SECT  ||
pub const SECTOR_SIZE_BYTES: usize = 512;                                                                            // | || [O.3] SECTOR    ||
/** Number of symmetric register polarity planes (`center`, `+exec`, `-csr`, `-ext`). */                             // | || [O.3] DOC_PLCNT ||
pub const PLANE_COUNT: usize = 4;                                                                                    // | || [O.3] PLANES    ||
/** Canonical OmniCode register addressing prefix sigil (`'@'`, `OMNI_REG_ADDR_PREFIX`). */                          // | || [O.3] DOC_APFX  ||
pub const REG_ADDR_PREFIX: char = '@';                                                                               // | || [O.3] ADDR_PFX  ||
/** Retired ratio sigil (`'%'`, `OMNI_REG_RETIRED_PREFIX`) kept disjoint from `@`. */                                // | || [O.3] DOC_RPFX  ||
pub const REG_RETIRED_PREFIX: char = '%';                                                                            // | || [O.3] RET_PFX   ||
/** Minimum 32B cache lines spanning one `208`B [`RegBank`] (`7` lines -> `224` B). */                               // | || [O.3] DOC_CLMN  ||
pub const REGBANK_CACHELINES_MIN: usize = 7;                                                                         // | || [O.3] RB_CL7    ||
/** Ideal 64B cache lines spanning one `208`B [`RegBank`] (`4` lines -> `256` B). */                                 // | || [O.3] DOC_CLID  ||
pub const REGBANK_CACHELINES_IDEAL: usize = 4;                                                                       // | || [O.3] RB_CL4    ||
/** Maximum 128B cache lines spanning one `208`B [`RegBank`] (`2` lines -> `256` B). */                              // | || [O.3] DOC_CLMX  ||
pub const REGBANK_CACHELINES_MAX: usize = 2;                                                                         // | || [O.3] RB_CL2    ||
/** Minimum aligned [`RegBank`] cache stride at `32`B lines (`224` B). */                                            // | || [O.3] DOC_STMIN ||
pub const REGBANK_STRIDE_MIN_BYTES: usize = 224;                                                                     // | || [O.3] RB_ST224  ||
/** Ideal aligned [`RegBank`] cache stride at `64`/`128`B lines (`256` B). */                                        // | || [O.3] DOC_STID  ||
pub const REGBANK_STRIDE_IDEAL_BYTES: usize = 256;                                                                   // | || [O.3] RB_ST256  ||
/** Trailing cache-line pad bytes between `208`B [`RegBank`] and `256`B stride (`48` B). */                          // | || [O.3] DOC_PAD   ||
pub const REGBANK_PAD_IDEAL_BYTES: usize = 48;                                                                       // | || [O.3] RB_PAD48  ||
/** Physical 6T CMOS SRAM transistors holding one `208`B [`RegBank`] (`9984`). */                                    // | || [O.3] DOC_6T    ||
pub const REGBANK_SRAM_6T_TRANSISTORS: usize = 9984;                                                                 // | || [O.3] SRAM_9984 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Polarity Enums, Errors, 208B RegBank, 256B AlignedRegBank & Schema PODs | Z=0 SURFACE ]----------------+ || [O.4] Z=0 BOX   ||
/** Symmetric polarity partition of the 27-slot register bank. */                                                    // | || [O.4] DOC_PLANE ||
#[repr(u8)]                                                                                                          // | || [O.4] RP_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] RP_DRV    ||
pub enum RegisterPlane {                                                                                             // | || [O.4] EN_PLANE  ||
    /** Center equilibrium zero sink (`0` / `Z0`). */                                                                // | || [O.4] PL_CDOC   ||
    CenterEquilibrium = 0,                                                                                           // | || [O.4] PL_CENTER ||
    /** Positive execution & pronoun plane (`+1..=+13`). */                                                          // | || [O.4] PL_EDOC   ||
    ExecPositive = 1,                                                                                                // | || [O.4] PL_EXEC   ||
    /** Negative silicon CSR plane (`-1..=-8`). */                                                                   // | || [O.4] PL_SDOC   ||
    CsrNegative = 2,                                                                                                 // | || [O.4] PL_CSR    ||
    /** Reserved hardware extension lanes (`-9..=-13`). */                                                           // | || [O.4] PL_XDOC   ||
    ExtReserved = 3,                                                                                                 // | || [O.4] PL_EXT    ||
}                                                                                                                    // | || [O.4] EN_PL_END ||
/** Out-of-range tribble register index access error. */                                                             // | || [O.4] DOC_RERR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] RE_DRV    ||
pub enum RegError {                                                                                                  // | || [O.4] EN_RERR   ||
    /** Register index outside signed tribble bounds `-13..=+13`. */                                                 // | || [O.4] RE_OOBD   ||
    OutOfBounds(i8),                                                                                                 // | || [O.4] RE_OOB    ||
}                                                                                                                    // | || [O.4] EN_RE_END ||
/** Packed `208`-byte C-compatible register snapshot storing all `26` non-zero slots. */                             // | || [O.4] DOC_BANK  ||
/** */                                                                                                               // | || [O.4] DOC_BANK2 ||
/** Matches C `omnicode_regbank_t` layout byte for byte (`ALLOC_ZERO_HEAP`, */                                       // | || [O.4] DOC_BANK3 ||
/** fitting in well under half of one `512`-byte disk/FaithNet sector). */                                           // | || [O.4] DOC_BANK4 ||
#[repr(C)]                                                                                                           // | || [O.4] BK_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] BK_DRV    ||
pub struct RegBank {                                                                                                 // | || [O.4] ST_BANK   ||
    /** Positive execution & pronoun slots `+1..=+13` (`13 * 8 = 104` bytes). */                                     // | || [O.4] BK_EXD    ||
    pub exec: [u64; 13],                                                                                             // | || [O.4] BK_EXEC   ||
    /** Negative silicon CSR snapshot slots `-1..=-8` (`8 * 8 = 64` bytes). */                                       // | || [O.4] BK_CRD    ||
    pub csr: [u64; 8],                                                                                               // | || [O.4] BK_CSR    ||
    /** Negative reserved extension lanes `-9..=-13` (`5 * 8 = 40` bytes). */                                        // | || [O.4] BK_ETD    ||
    pub ext: [u64; 5],                                                                                               // | || [O.4] BK_EXT    ||
}                                                                                                                    // | || [O.4] BK_END    ||
/** Cache-line-isolated `256`-byte (`4 * 64`B) SMP wrapper around [`RegBank`]. */                                    // | || [O.4] DOC_ABK   ||
#[repr(C, align(64))]                                                                                                // | || [O.4] ABK_REPR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]                                                                // | || [O.4] ABK_DRV   ||
pub struct AlignedRegBank {                                                                                          // | || [O.4] ST_ABK    ||
    /** Inner `208`-byte C/Rust ABI register snapshot padded to `256`B (`4` cache lines). */                         // | || [O.4] ABK_BD    ||
    pub bank: RegBank,                                                                                               // | || [O.4] ABK_BANK  ||
}                                                                                                                    // | || [O.4] ABK_END   ||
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
    /** Canonical human/speech name (`"discard"`, `"head"`, `"it"`, `"root"`, ...). */                               // | || [O.4] RS_NMD    ||
    pub name: FixedStr<16>,                                                                                          // | || [O.4] RS_NAME   ||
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
// ||   : For Everyday Builders: Every core gets 27 named storage pockets aligned cleanly around Z0 (`discard`).        : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: RegBank packs into 208B (< 512B/2); AlignedRegBank pads to 256B.        : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : Bounds, 11 physical silicon stride pins, and C-compatible POD layouts aligned cleanly; entering Block 3.      : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | RegBank Ops, Canonical Seed & Invariant Prover              || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] RegBank, AlignedRegBank & Tribble | [B.2] Canonical Table | [B.3] Invariant Prover     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & Body Cogs | Z=0 NAVIGATION MAP ]--------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Planes, RegBank, AlignedRegBank, Cache Strides & Balanced Tribble Polarity Ops               | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Compile-Time Pinned 27-Slot Canonical RegisterTable & Zeroed Constructors                    | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Standalone 208B Footprint, Offset, Polarity & 13/13 Tribble Symmetry Prover                  | || [B.0] COG_3     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] RegisterPlane, RegBank, AlignedRegBank & Tribble Helpers | Z=0 COGS ]-------------------------+ || [B.1] Z=0 BOX   ||
impl RegisterPlane {                                                                                                 // | || [B.1] IMPL_RP   ||
    /** Parses a schema plane identifier (`"center_equilibrium"`, etc.). */                                          // | || [B.1] RP_FID_D  ||
    #[inline]                                                                                                        // | || [B.1] RP_FID_I  ||
    #[must_use]                                                                                                      // | || [B.1] RP_FID_M  ||
    pub fn from_id(id: &str) -> Option<Self> {                                                                       // | || [B.1] RP_FID    ||
        match id.trim() {                                                                                            // | || [B.1] RP_FID_MT ||
            "center_equilibrium" => Some(Self::CenterEquilibrium),                                                   // | || [B.1] RP_FID_0  ||
            "exec_positive" => Some(Self::ExecPositive),                                                             // | || [B.1] RP_FID_1  ||
            "csr_negative" => Some(Self::CsrNegative),                                                               // | || [B.1] RP_FID_2  ||
            "ext_reserved" => Some(Self::ExtReserved),                                                               // | || [B.1] RP_FID_3  ||
            _ => None,                                                                                               // | || [B.1] RP_FID_NO ||
        }                                                                                                            // | || [B.1] RP_FID_ME ||
    }                                                                                                                // | || [B.1] RP_FID_E  ||
    /** Maps a `BLOCK 3` room minor coordinate (`3.1..3.4`) in `registers.tablet`. */                                // | || [B.1] RP_FRM_D  ||
    #[inline]                                                                                                        // | || [B.1] RP_FRM_I  ||
    #[must_use]                                                                                                      // | || [B.1] RP_FRM_M  ||
    pub const fn from_body_room(room_minor: u8) -> Option<Self> {                                                    // | || [B.1] RP_FRM    ||
        match room_minor {                                                                                           // | || [B.1] RP_FRM_MT ||
            1 => Some(Self::CenterEquilibrium),                                                                      // | || [B.1] RP_FRM_1  ||
            2 => Some(Self::ExecPositive),                                                                           // | || [B.1] RP_FRM_2  ||
            3 => Some(Self::CsrNegative),                                                                            // | || [B.1] RP_FRM_3  ||
            4 => Some(Self::ExtReserved),                                                                            // | || [B.1] RP_FRM_4  ||
            _ => None,                                                                                               // | || [B.1] RP_FRM_NO ||
        }                                                                                                            // | || [B.1] RP_FRM_ME ||
    }                                                                                                                // | || [B.1] RP_FRM_E  ||
    /** Maps signed register index (`-13..=+13`) to its owning [`RegisterPlane`]. */                                 // | || [B.1] RP_FIDX_D ||
    /** */                                                                                                           // | || [B.1] RP_FIDX_2 ||
    /** # Examples */                                                                                                // | || [B.1] RP_FIDX_3 ||
    /** ``` */                                                                                                       // | || [B.1] RP_FIDX_4 ||
    /** use omnicode_track0::registers::RegisterPlane; */                                                            // | || [B.1] RP_FIDX_5 ||
    /** assert_eq!(RegisterPlane::for_index(0), Some(RegisterPlane::CenterEquilibrium)); */                          // | || [B.1] RP_FIDX_6 ||
    /** assert_eq!(RegisterPlane::for_index(-1), Some(RegisterPlane::CsrNegative)); */                               // | || [B.1] RP_FIDX_7 ||
    /** assert_eq!(RegisterPlane::for_index(-14), None); */                                                          // | || [B.1] RP_FIDX_8 ||
    /** ``` */                                                                                                       // | || [B.1] RP_FIDX_9 ||
    #[inline]                                                                                                        // | || [B.1] RP_FIDX_I ||
    #[must_use]                                                                                                      // | || [B.1] RP_FIDX_M ||
    pub const fn for_index(index: i8) -> Option<Self> {                                                              // | || [B.1] RP_FIDX   ||
        match index {                                                                                                // | || [B.1] RP_FIDX_T ||
            0 => Some(Self::CenterEquilibrium),                                                                      // | || [B.1] RP_FIDX_0 ||
            1..=13 => Some(Self::ExecPositive),                                                                      // | || [B.1] RP_FIDX_P ||
            -8..=-1 => Some(Self::CsrNegative),                                                                      // | || [B.1] RP_FIDX_C ||
            -13..=-9 => Some(Self::ExtReserved),                                                                     // | || [B.1] RP_FIDX_X ||
            _ => None,                                                                                               // | || [B.1] RP_FIDX_N ||
        }                                                                                                            // | || [B.1] RP_FIDX_S ||
    }                                                                                                                // | || [B.1] RP_FIDX_E ||
    /** Returns ternary plane polarity (`0`, `+1`, or `-1`). */                                                      // | || [B.1] RP_POL_D  ||
    #[inline]                                                                                                        // | || [B.1] RP_POL_I  ||
    #[must_use]                                                                                                      // | || [B.1] RP_POL_M  ||
    pub const fn polarity(self) -> i8 {                                                                              // | || [B.1] RP_POL    ||
        match self {                                                                                                 // | || [B.1] RP_POL_MT ||
            Self::CenterEquilibrium => 0,                                                                            // | || [B.1] RP_POL_0  ||
            Self::ExecPositive => 1,                                                                                 // | || [B.1] RP_POL_1  ||
            Self::CsrNegative | Self::ExtReserved => -1,                                                             // | || [B.1] RP_POL_N  ||
        }                                                                                                            // | || [B.1] RP_POL_ME ||
    }                                                                                                                // | || [B.1] RP_POL_E  ||
}                                                                                                                    // | || [B.1] END_RP    ||
impl RegBank {                                                                                                       // | || [B.1] IMPL_RB   ||
    /** Returns a zero-initialized `208`-byte register bank. */                                                      // | || [B.1] RB_ZR_D   ||
    #[inline]                                                                                                        // | || [B.1] RB_ZR_I   ||
    #[must_use]                                                                                                      // | || [B.1] RB_ZR_M   ||
    pub const fn zeroed() -> Self {                                                                                  // | || [B.1] RB_ZR     ||
        Self { exec: [0u64; 13], csr: [0u64; 8], ext: [0u64; 5] }                                                    // | || [B.1] RB_ZR_BD  ||
    }                                                                                                                // | || [B.1] RB_ZR_E   ||
    /** Reads slot `index` (`-13..=+13`). Slot `0` (`discard`) always returns `0`. */                                // | || [B.1] RB_RD_D1  ||
    /** */                                                                                                           // | || [B.1] RB_RD_D2  ||
    /** # Errors */                                                                                                  // | || [B.1] RB_RD_D3  ||
    /** Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`. */                                       // | || [B.1] RB_RD_D4  ||
    #[inline]                                                                                                        // | || [B.1] RB_RD_I   ||
    pub const fn read(&self, index: i8) -> Result<u64, RegError> {                                                   // | || [B.1] RB_RD     ||
        match index {                                                                                                // | || [B.1] RB_RD_MT  ||
            0 => Ok(0),                                                                                              // | || [B.1] RB_RD_0   ||
            1..=13 => Ok(self.exec[(index - 1) as usize]),                                                           // | || [B.1] RB_RD_EX  ||
            -8..=-1 => Ok(self.csr[((-index) - 1) as usize]),                                                        // | || [B.1] RB_RD_CS  ||
            -13..=-9 => Ok(self.ext[((-index) - 9) as usize]),                                                       // | || [B.1] RB_RD_XT  ||
            _ => Err(RegError::OutOfBounds(index)),                                                                  // | || [B.1] RB_RD_ER  ||
        }                                                                                                            // | || [B.1] RB_RD_ME  ||
    }                                                                                                                // | || [B.1] RB_RD_E   ||
    /** Writes `value` into slot `index`. Writes to `0` (`discard`) drop silently. */                                // | || [B.1] RB_WR_D1  ||
    /** */                                                                                                           // | || [B.1] RB_WR_D2  ||
    /** # Errors */                                                                                                  // | || [B.1] RB_WR_D3  ||
    /** Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`. */                                       // | || [B.1] RB_WR_D4  ||
    #[inline]                                                                                                        // | || [B.1] RB_WR_I   ||
    pub fn write(&mut self, index: i8, value: u64) -> Result<(), RegError> {                                         // | || [B.1] RB_WR     ||
        match index {                                                                                                // | || [B.1] RB_WR_MT  ||
            0 => Ok(()),                                                                                             // | || [B.1] RB_WR_0   ||
            1..=13 => { self.exec[(index - 1) as usize] = value; Ok(()) }                                            // | || [B.1] RB_WR_EX  ||
            -8..=-1 => { self.csr[((-index) - 1) as usize] = value; Ok(()) }                                         // | || [B.1] RB_WR_CS  ||
            -13..=-9 => { self.ext[((-index) - 9) as usize] = value; Ok(()) }                                        // | || [B.1] RB_WR_XT  ||
            _ => Err(RegError::OutOfBounds(index)),                                                                  // | || [B.1] RB_WR_ER  ||
        }                                                                                                            // | || [B.1] RB_WR_ME  ||
    }                                                                                                                // | || [B.1] RB_WR_E   ||
    /** Exact [`RegBank`] byte offset (`-1` for `Z0`, `0..=200` for `-13..=13`). */                                  // | || [B.1] RB_SO_D   ||
    #[inline]                                                                                                        // | || [B.1] RB_SO_I   ||
    #[must_use]                                                                                                      // | || [B.1] RB_SO_M   ||
    pub const fn storage_offset_for_index(index: i8) -> Option<i16> {                                                // | || [B.1] RB_SO     ||
        match index {                                                                                                // | || [B.1] RB_SO_MT  ||
            0 => Some(-1),                                                                                           // | || [B.1] RB_SO_0   ||
            1..=13 => Some(((index - 1) as i16) * 8),                                                                // | || [B.1] RB_SO_EX  ||
            -13..=-1 => Some(104 + (((-index) - 1) as i16) * 8),                                                     // | || [B.1] RB_SO_NG  ||
            _ => None,                                                                                               // | || [B.1] RB_SO_NO  ||
        }                                                                                                            // | || [B.1] RB_SO_ME  ||
    }                                                                                                                // | || [B.1] RB_SO_E   ||
    /** Cache-aligned byte stride (`224` at `32`B, `256` at `64`/`128`B) or `0` if invalid. */                       // | || [B.1] RB_AS_D1  ||
    /** */                                                                                                           // | || [B.1] RB_AS_D2  ||
    /** # Examples */                                                                                                // | || [B.1] RB_AS_D3  ||
    /** ``` */                                                                                                       // | || [B.1] RB_AS_D4  ||
    /** use omnicode_track0::registers::RegBank; */                                                                  // | || [B.1] RB_AS_D5  ||
    /** assert_eq!(RegBank::aligned_stride(32), 224); */                                                             // | || [B.1] RB_AS_D6  ||
    /** assert_eq!(RegBank::aligned_stride(64), 256); */                                                             // | || [B.1] RB_AS_D7  ||
    /** assert_eq!(RegBank::aligned_stride(96), 0); */                                                               // | || [B.1] RB_AS_D8  ||
    /** ``` */                                                                                                       // | || [B.1] RB_AS_D9  ||
    #[inline]                                                                                                        // | || [B.1] RB_AS_I   ||
    #[must_use]                                                                                                      // | || [B.1] RB_AS_M   ||
    pub const fn aligned_stride(cacheline_bytes: u16) -> u16 {                                                       // | || [B.1] RB_AS     ||
        match cacheline_bytes {                                                                                      // | || [B.1] RB_AS_MT  ||
            CACHELINE_BYTES_MIN => REGBANK_STRIDE_MIN_BYTES as u16,                                                  // | || [B.1] RB_AS_32  ||
            CACHELINE_BYTES | CACHELINE_BYTES_MAX => REGBANK_STRIDE_IDEAL_BYTES as u16,                              // | || [B.1] RB_AS_64  ||
            _ => 0,                                                                                                  // | || [B.1] RB_AS_0   ||
        }                                                                                                            // | || [B.1] RB_AS_ME  ||
    }                                                                                                                // | || [B.1] RB_AS_E   ||
    /** Cache line count spanning `208`B [`RegBank`] (`7` at `32`B, `4` at `64`B, `2` at `128`B). */                 // | || [B.1] RB_CL_D1  ||
    /** */                                                                                                           // | || [B.1] RB_CL_D2  ||
    /** # Examples */                                                                                                // | || [B.1] RB_CL_D3  ||
    /** ``` */                                                                                                       // | || [B.1] RB_CL_D4  ||
    /** use omnicode_track0::registers::RegBank; */                                                                  // | || [B.1] RB_CL_D5  ||
    /** assert_eq!(RegBank::cacheline_count(32), 7); */                                                              // | || [B.1] RB_CL_D6  ||
    /** assert_eq!(RegBank::cacheline_count(64), 4); */                                                              // | || [B.1] RB_CL_D7  ||
    /** assert_eq!(RegBank::cacheline_count(128), 2); */                                                             // | || [B.1] RB_CL_D8  ||
    /** assert_eq!(RegBank::cacheline_count(48), 0); */                                                              // | || [B.1] RB_CL_D9  ||
    /** ``` */                                                                                                       // | || [B.1] RB_CL_D10 ||
    #[inline]                                                                                                        // | || [B.1] RB_CL_I   ||
    #[must_use]                                                                                                      // | || [B.1] RB_CL_M   ||
    pub const fn cacheline_count(cacheline_bytes: u16) -> u8 {                                                       // | || [B.1] RB_CL     ||
        match cacheline_bytes {                                                                                      // | || [B.1] RB_CL_MT  ||
            CACHELINE_BYTES_MIN => REGBANK_CACHELINES_MIN as u8,                                                     // | || [B.1] RB_CL_32  ||
            CACHELINE_BYTES => REGBANK_CACHELINES_IDEAL as u8,                                                       // | || [B.1] RB_CL_64  ||
            CACHELINE_BYTES_MAX => REGBANK_CACHELINES_MAX as u8,                                                     // | || [B.1] RB_CL_128 ||
            _ => 0,                                                                                                  // | || [B.1] RB_CL_0   ||
        }                                                                                                            // | || [B.1] RB_CL_ME  ||
    }                                                                                                                // | || [B.1] RB_CL_E   ||
}                                                                                                                    // | || [B.1] END_RB    ||
impl Default for RegBank {                                                                                           // | || [B.1] DEF_RB    ||
    #[inline]                                                                                                        // | || [B.1] DEF_RB_I  ||
    fn default() -> Self { Self::zeroed() }                                                                          // | || [B.1] DEF_RB_B  ||
}                                                                                                                    // | || [B.1] DEF_RB_E  ||
impl AlignedRegBank {                                                                                                // | || [B.1] IMPL_ARB  ||
    /** Returns a zeroed `256`-byte `64`-byte-aligned register bank wrapper. */                                      // | || [B.1] ARB_ZR_D  ||
    #[inline]                                                                                                        // | || [B.1] ARB_ZR_I  ||
    #[must_use]                                                                                                      // | || [B.1] ARB_ZR_M  ||
    pub const fn zeroed() -> Self { Self { bank: RegBank::zeroed() } }                                               // | || [B.1] ARB_ZR    ||
    /** Reads slot `index` (`-13..=+13`) from the inner cache-aligned [`RegBank`]. */                                // | || [B.1] ARB_RD_D1 ||
    /** */                                                                                                           // | || [B.1] ARB_RD_D2 ||
    /** # Errors */                                                                                                  // | || [B.1] ARB_RD_D3 ||
    /** Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`. */                                       // | || [B.1] ARB_RD_D4 ||
    #[inline]                                                                                                        // | || [B.1] ARB_RD_I  ||
    pub const fn read(&self, index: i8) -> Result<u64, RegError> { self.bank.read(index) }                           // | || [B.1] ARB_RD    ||
    /** Writes `value` into slot `index` of the cache-aligned [`RegBank`]. */                                        // | || [B.1] ARB_WR_D1 ||
    /** */                                                                                                           // | || [B.1] ARB_WR_D2 ||
    /** # Errors */                                                                                                  // | || [B.1] ARB_WR_D3 ||
    /** Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`. */                                       // | || [B.1] ARB_WR_D4 ||
    #[inline]                                                                                                        // | || [B.1] ARB_WR_I  ||
    pub fn write(&mut self, index: i8, value: u64) -> Result<(), RegError> {                                         // | || [B.1] ARB_WR    ||
        self.bank.write(index, value)                                                                                // | || [B.1] ARB_WR_B  ||
    }                                                                                                                // | || [B.1] ARB_WR_E  ||
}                                                                                                                    // | || [B.1] END_ARB   ||
/** Maps signed register index (`-13..=+13`) to canonical slot index (`0..=26`). */                                  // | || [B.1] DOC_CSL   ||
#[inline]                                                                                                            // | || [B.1] CSL_INL   ||
#[must_use]                                                                                                          // | || [B.1] CSL_MU    ||
pub const fn canonical_slot(index: i8) -> Option<usize> {                                                            // | || [B.1] FN_CSL    ||
    match index {                                                                                                    // | || [B.1] CSL_MT    ||
        0 => Some(0),                                                                                                // | || [B.1] CSL_0     ||
        1..=13 => Some(index as usize),                                                                              // | || [B.1] CSL_P     ||
        -13..=-1 => Some(13 + (-index) as usize),                                                                    // | || [B.1] CSL_N     ||
        _ => None,                                                                                                   // | || [B.1] CSL_X     ||
    }                                                                                                                // | || [B.1] CSL_ME    ||
}                                                                                                                    // | || [B.1] FN_CSLE   ||
/** Flips a 3-trit balanced tribble (`'+' <-> '-'`, `'0' -> '0'`). */                                                // | || [B.1] DOC_NEG1  ||
/** */                                                                                                               // | || [B.1] DOC_NEG2  ||
/** # Examples */                                                                                                    // | || [B.1] DOC_NEG3  ||
/** ``` */                                                                                                           // | || [B.1] DOC_NEG4  ||
/** use omnicode_track0::registers::negate_tribble; */                                                               // | || [B.1] DOC_NEG5  ||
/** assert_eq!(negate_tribble(*b"0+-"), *b"0-+"); */                                                                 // | || [B.1] DOC_NEG6  ||
/** ``` */                                                                                                           // | || [B.1] DOC_NEG7  ||
#[inline]                                                                                                            // | || [B.1] NEG_INL   ||
#[must_use]                                                                                                          // | || [B.1] NEG_MU    ||
pub const fn negate_tribble(tri: [u8; 3]) -> [u8; 3] {                                                               // | || [B.1] FN_NEG    ||
    let mut out = [b'0'; 3];                                                                                         // | || [B.1] NEG_OUT   ||
    let mut i = 0;                                                                                                   // | || [B.1] NEG_I     ||
    while i < 3 {                                                                                                    // | || [B.1] NEG_LP    ||
        out[i] = match tri[i] { b'+' => b'-', b'-' => b'+', _ => b'0' };                                             // | || [B.1] NEG_SW    ||
        i += 1;                                                                                                      // | || [B.1] NEG_INC   ||
    }                                                                                                                // | || [B.1] NEG_LE    ||
    out                                                                                                              // | || [B.1] NEG_RET   ||
}                                                                                                                    // | || [B.1] FN_NEGE   ||
/** Parses a 3-byte ASCII balanced tribble composed solely of `-`, `0`, `+`. */                                      // | || [B.1] DOC_PT    ||
#[inline]                                                                                                            // | || [B.1] PT_INL    ||
#[must_use]                                                                                                          // | || [B.1] PT_MU     ||
pub fn parse_tribble(s: &str) -> Option<[u8; 3]> {                                                                   // | || [B.1] FN_PT     ||
    let b = s.trim().as_bytes();                                                                                     // | || [B.1] PT_B      ||
    if b.len() != 3 { return None; }                                                                                 // | || [B.1] PT_LEN    ||
    for &ch in b { if ch != b'-' && ch != b'0' && ch != b'+' { return None; } }                                      // | || [B.1] PT_CHK    ||
    Some([b[0], b[1], b[2]])                                                                                         // | || [B.1] PT_OK     ||
}                                                                                                                    // | || [B.1] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Compile-Time Canonical 27-Slot RegisterTable & Trace Seed | Z=0 COGS ]----------------------+ || [B.2] Z=0 BOX   ||
impl RegisterTrace {                                                                                                 // | || [B.2] IMPL_TRC  ||
    /** Initializes an empty zeroed trace stamped with `format`. */                                                  // | || [B.2] TRC_ED    ||
    #[inline]                                                                                                        // | || [B.2] TRC_EI    ||
    #[must_use]                                                                                                      // | || [B.2] TRC_EM    ||
    pub const fn empty(format: SourceFormat) -> Self {                                                               // | || [B.2] TRC_E     ||
        Self {                                                                                                       // | || [B.2] TRC_E1    ||
            format,                                                                                                  // | || [B.2] TRC_E2    ||
            lines_scanned: 0,                                                                                        // | || [B.2] TRC_E3    ||
            header_origin: SourceOrigin::empty(format),                                                              // | || [B.2] TRC_E4    ||
            plane_origins: [SourceOrigin::empty(format); PLANE_COUNT],                                               // | || [B.2] TRC_E5    ||
            entry_origins: [SourceOrigin::empty(format); REGISTER_SLOTS_TOTAL],                                      // | || [B.2] TRC_E6    ||
        }                                                                                                            // | || [B.2] TRC_E7    ||
    }                                                                                                                // | || [B.2] TRC_EE    ||
}                                                                                                                    // | || [B.2] END_TRC   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] REG_ALLW  ||
const fn reg(                                                                                                        // | || [B.2] FN_REG    ||
    index: i8, tri: [u8; 3], code: &str, name: &str, plane: RegisterPlane, group: &str,                              // | || [B.2] REG_P1    ||
    storage_offset_bytes: i16, x86_64: &str, arm64: &str, riscv64: &str,                                             // | || [B.2] REG_P2    ||
) -> RegisterSpec {                                                                                                  // | || [B.2] REG_RET   ||
    RegisterSpec {                                                                                                   // | || [B.2] REG_ST    ||
        index, tribble: tri, code: FixedStr::from_str_trunc(code),                                                   // | || [B.2] REG_F1A   ||
        name: FixedStr::from_str_trunc(name), plane, group: FixedStr::from_str_trunc(group),                         // | || [B.2] REG_F1B   ||
        storage_offset_bytes,                                                                                        // | || [B.2] REG_F2    ||
        x86_64: FixedStr::from_str_trunc(x86_64), arm64: FixedStr::from_str_trunc(arm64),                            // | || [B.2] REG_F3    ||
        riscv64: FixedStr::from_str_trunc(riscv64),                                                                  // | || [B.2] REG_F4    ||
    }                                                                                                                // | || [B.2] REG_SE    ||
}                                                                                                                    // | || [B.2] FN_REGE   ||
impl RegisterTable {                                                                                                 // | || [B.2] IMPL_RT1  ||
    /** Returns an empty zeroed placeholder populated by `.toml`/`.tablet` readers. */                               // | || [B.2] RT_ZD     ||
    #[must_use]                                                                                                      // | || [B.2] RT_ZM     ||
    pub const fn empty_zeroed() -> Self {                                                                            // | || [B.2] RT_Z      ||
        let zp = PlaneSpec {                                                                                         // | || [B.2] RT_ZP1    ||
            plane: RegisterPlane::CenterEquilibrium, polarity: 0, index_min: 0, index_max: 0,                        // | || [B.2] RT_ZP2    ||
        };                                                                                                           // | || [B.2] RT_ZP3    ||
        let zr = RegisterSpec {                                                                                      // | || [B.2] RT_ZR     ||
            index: 0, tribble: *b"000", code: FixedStr::empty(), name: FixedStr::empty(),                            // | || [B.2] RT_ZR1    ||
            plane: RegisterPlane::CenterEquilibrium, group: FixedStr::empty(),                                       // | || [B.2] RT_ZR2A   ||
            storage_offset_bytes: -1,                                                                                // | || [B.2] RT_ZR2B   ||
            x86_64: FixedStr::empty(), arm64: FixedStr::empty(), riscv64: FixedStr::empty(),                         // | || [B.2] RT_ZR3    ||
        };                                                                                                           // | || [B.2] RT_ZRE    ||
        Self {                                                                                                       // | || [B.2] RT_ZS     ||
            address_min: 0, address_max: 0, slots_total: 0, stored_slots: 0, word_bytes: 0,                          // | || [B.2] RT_ZS1    ||
            regbank_size_bytes: 0, planes: [zp; PLANE_COUNT], entries: [zr; REGISTER_SLOTS_TOTAL],                   // | || [B.2] RT_ZS2    ||
        }                                                                                                            // | || [B.2] RT_ZSE    ||
    }                                                                                                                // | || [B.2] RT_ZE     ||
    /** Returns the pinned 27-slot register contract matching `data/abi/registers.*`. */                             // | || [B.2] RT_CD     ||
    #[must_use]                                                                                                      // | || [B.2] RT_CM     ||
    pub const fn canonical() -> Self {                                                                               // | || [B.2] RT_C      ||
        Self {                                                                                                       // | || [B.2] RT_CS     ||
            address_min: REGISTER_ADDRESS_MIN, address_max: REGISTER_ADDRESS_MAX,                                    // | || [B.2] RT_C1     ||
            slots_total: REGISTER_SLOTS_TOTAL as u8, stored_slots: STORED_SLOTS as u8,                               // | || [B.2] RT_C2     ||
            word_bytes: WORD_BYTES as u8, regbank_size_bytes: REGBANK_SIZE_BYTES as u16,                             // | || [B.2] RT_C3     ||
            planes: [                                                                                                // | || [B.2] RT_CPL    ||
                PlaneSpec { plane: RegisterPlane::CenterEquilibrium, polarity: 0,                                    // | || [B.2] RT_CP0A   ||
                    index_min: 0, index_max: 0 },                                                                    // | || [B.2] RT_CP0B   ||
                PlaneSpec { plane: RegisterPlane::ExecPositive, polarity: 1,                                         // | || [B.2] RT_CP1A   ||
                    index_min: 1, index_max: 13 },                                                                   // | || [B.2] RT_CP1B   ||
                PlaneSpec { plane: RegisterPlane::CsrNegative, polarity: -1,                                         // | || [B.2] RT_CP2A   ||
                    index_min: -8, index_max: -1 },                                                                  // | || [B.2] RT_CP2B   ||
                PlaneSpec { plane: RegisterPlane::ExtReserved, polarity: -1,                                         // | || [B.2] RT_CP3A   ||
                    index_min: -13, index_max: -9 },                                                                 // | || [B.2] RT_CP3B   ||
            ],                                                                                                       // | || [B.2] RT_CPLE   ||
            entries: [                                                                                               // | || [B.2] RT_CEN    ||
                reg(0, *b"000", "Z0", "discard", RegisterPlane::CenterEquilibrium, "zero_sink", -1,                  // | || [B.2] RE_0A     ||
                    "xor/drop", "XZR", "x0"),                                                                        // | || [B.2] RE_0B     ||
                reg(1, *b"00+", "X+1", "head", RegisterPlane::ExecPositive, "nav", 0,                                // | || [B.2] RE_P1A    ||
                    "RBX/RIP", "X19", "s1"),                                                                         // | || [B.2] RE_P1B    ||
                reg(2, *b"0+-", "X+2", "home", RegisterPlane::ExecPositive, "nav", 8,                                // | || [B.2] RE_P2A    ||
                    "RBP", "X29/FP", "s0/fp"),                                                                       // | || [B.2] RE_P2B    ||
                reg(3, *b"0+0", "X+3", "spool", RegisterPlane::ExecPositive, "nav", 16,                              // | || [B.2] RE_P3A    ||
                    "R12", "X20", "s2"),                                                                             // | || [B.2] RE_P3B    ||
                reg(4, *b"0++", "X+4", "it", RegisterPlane::ExecPositive, "value", 24,                               // | || [B.2] RE_P4A    ||
                    "RAX", "X0/X21", "a0/s3"),                                                                       // | || [B.2] RE_P4B    ||
                reg(5, *b"+--", "X+5", "self", RegisterPlane::ExecPositive, "pronoun", 32,                           // | || [B.2] RE_P5A    ||
                    "RDI", "X22", "s4"),                                                                             // | || [B.2] RE_P5B    ||
                reg(6, *b"+-0", "X+6", "caller", RegisterPlane::ExecPositive, "pronoun", 40,                         // | || [B.2] RE_P6A    ||
                    "RSI", "X23", "s5"),                                                                             // | || [B.2] RE_P6B    ||
                reg(7, *b"+-+", "X+7", "other", RegisterPlane::ExecPositive, "pronoun", 48,                          // | || [B.2] RE_P7A    ||
                    "RDX", "X24", "s6"),                                                                             // | || [B.2] RE_P7B    ||
                reg(8, *b"+0-", "X+8", "state", RegisterPlane::ExecPositive, "state", 56,                            // | || [B.2] RE_P8A    ||
                    "RCX", "X25", "s7"),                                                                             // | || [B.2] RE_P8B    ||
                reg(9, *b"+00", "X+9", "turn", RegisterPlane::ExecPositive, "state", 64,                             // | || [B.2] RE_P9A    ||
                    "R8", "X26", "s8"),                                                                              // | || [B.2] RE_P9B    ||
                reg(10, *b"+0+", "X+10", "bound", RegisterPlane::ExecPositive, "state", 72,                          // | || [B.2] RE_P10A   ||
                    "R9", "X27", "s9"),                                                                              // | || [B.2] RE_P10B   ||
                reg(11, *b"++-", "X+11", "from", RegisterPlane::ExecPositive, "flow", 80,                            // | || [B.2] RE_P11A   ||
                    "R10", "X28", "s10"),                                                                            // | || [B.2] RE_P11B   ||
                reg(12, *b"++0", "X+12", "into", RegisterPlane::ExecPositive, "flow", 88,                            // | || [B.2] RE_P12A   ||
                    "R11", "X9", "s11"),                                                                             // | || [B.2] RE_P12B   ||
                reg(13, *b"+++", "X+13", "link", RegisterPlane::ExecPositive, "link", 96,                            // | || [B.2] RE_P13A   ||
                    "R13", "X30/LR", "ra/x1"),                                                                       // | || [B.2] RE_P13B   ||
                reg(-1, *b"00-", "S-1", "root", RegisterPlane::CsrNegative, "csr", 104,                              // | || [B.2] RE_N1A    ||
                    "CR3/ptr", "TTBR0_EL1", "satp"),                                                                 // | || [B.2] RE_N1B    ||
                reg(-2, *b"0-+", "S-2", "part", RegisterPlane::CsrNegative, "csr", 112,                              // | || [B.2] RE_N2A    ||
                    "GDT/ptr", "VBAR/ptr", "region_base"),                                                           // | || [B.2] RE_N2B    ||
                reg(-3, *b"0-0", "S-3", "trans", RegisterPlane::CsrNegative, "csr", 120,                             // | || [B.2] RE_N3A    ||
                    "csr_slot", "csr_slot", "csr_slot"),                                                             // | || [B.2] RE_N3B    ||
                reg(-4, *b"0--", "S-4", "truth", RegisterPlane::CsrNegative, "csr", 128,                             // | || [B.2] RE_N4A    ||
                    "RFLAGS/err", "NZCV/ESR", "scause"),                                                             // | || [B.2] RE_N4B    ||
                reg(-5, *b"-++", "S-5", "guard", RegisterPlane::CsrNegative, "csr", 136,                             // | || [B.2] RE_N5A    ||
                    "CR0/CR4", "SCTLR_EL1", "mstatus"),                                                              // | || [B.2] RE_N5B    ||
                reg(-6, *b"-+0", "S-6", "clock", RegisterPlane::CsrNegative, "csr", 144,                             // | || [B.2] RE_N6A    ||
                    "RDTSC", "CNTVCT_EL0", "rdcycle"),                                                               // | || [B.2] RE_N6B    ||
                reg(-7, *b"-+-", "S-7", "bus", RegisterPlane::CsrNegative, "csr", 152,                               // | || [B.2] RE_N7A    ||
                    "hal_ptr", "hal_ptr", "hal_ptr"),                                                                // | || [B.2] RE_N7B    ||
                reg(-8, *b"-0+", "S-8", "cap", RegisterPlane::CsrNegative, "csr", 160,                               // | || [B.2] RE_N8A    ||
                    "u64_flags", "u64_flags", "u64_flags"),                                                          // | || [B.2] RE_N8B    ||
                reg(-9, *b"-00", "E-9", "ext1", RegisterPlane::ExtReserved, "ext", 168,                              // | || [B.2] RE_N9A    ||
                    "XMM/IRQ", "NEON/IRQ", "RVV/IRQ"),                                                               // | || [B.2] RE_N9B    ||
                reg(-10, *b"-0-", "E-10", "ext2", RegisterPlane::ExtReserved, "ext", 176,                            // | || [B.2] RE_N10A   ||
                    "XMM/DMA", "NEON/DMA", "RVV/DMA"),                                                               // | || [B.2] RE_N10B   ||
                reg(-11, *b"--+", "E-11", "ext3", RegisterPlane::ExtReserved, "ext", 184,                            // | || [B.2] RE_N11A   ||
                    "XMM/AVX", "NEON/SVE", "RVV"),                                                                   // | || [B.2] RE_N11B   ||
                reg(-12, *b"--0", "E-12", "ext4", RegisterPlane::ExtReserved, "ext", 192,                            // | || [B.2] RE_N12A   ||
                    "gpu_cap", "gpu_cap", "gpu_cap"),                                                                // | || [B.2] RE_N12B   ||
                reg(-13, *b"---", "E-13", "ext5", RegisterPlane::ExtReserved, "ext", 200,                            // | || [B.2] RE_N13A   ||
                    "pwr_csr", "pwr_csr", "pwr_csr"),                                                                // | || [B.2] RE_N13B   ||
            ],                                                                                                       // | || [B.2] RT_CENE   ||
        }                                                                                                            // | || [B.2] RT_CSE    ||
    }                                                                                                                // | || [B.2] RT_CE     ||
}                                                                                                                    // | || [B.2] END_RT1   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} RegisterTable ABI, Multi-ISA & 13/13 Symmetry Prover | Z=0 COGS ]-----------------------------+ || [B.3] Z=0 BOX   ||
impl RegisterTable {                                                                                                 // | || [B.3] IMPL_RT2  ||
    /** Validates `208`B footprint, offsets, 4 planes, multi-ISA tags & 13/13 tribble symmetry. */                   // | || [B.3] VAL_DOC1  ||
    /** */                                                                                                           // | || [B.3] VAL_DOC2  ||
    /** # Errors */                                                                                                  // | || [B.3] VAL_DOC3  ||
    /** Returns [`ScanError::ParityMismatch`] on any ABI, plane, or symmetry breach. */                              // | || [B.3] VAL_DOC4  ||
    pub fn validate_invariants(&self) -> Result<(), ScanError> {                                                     // | || [B.3] FN_VAL    ||
        if self.address_min != REGISTER_ADDRESS_MIN                                                                  // | || [B.3] VL_H1     ||
            || self.address_max != REGISTER_ADDRESS_MAX                                                              // | || [B.3] VL_H2     ||
            || self.slots_total as usize != REGISTER_SLOTS_TOTAL                                                     // | || [B.3] VL_H3     ||
            || self.stored_slots as usize != STORED_SLOTS                                                            // | || [B.3] VL_H4     ||
            || self.word_bytes as usize != WORD_BYTES                                                                // | || [B.3] VL_H5     ||
            || self.regbank_size_bytes as usize != REGBANK_SIZE_BYTES                                                // | || [B.3] VL_H6     ||
        {                                                                                                            // | || [B.3] VL_HB     ||
            return Err(ScanError::ParityMismatch);                                                                   // | || [B.3] VL_HERR   ||
        }                                                                                                            // | || [B.3] VL_HE     ||
        for (i, p) in self.planes.iter().enumerate() {                                                               // | || [B.3] VL_PLP    ||
            let pol_ok = p.polarity == p.plane.polarity();                                                           // | || [B.3] VL_PPOL   ||
            if p.plane as usize != i || !pol_ok || p.index_min > p.index_max {                                       // | || [B.3] VL_PCHK   ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.3] VL_PERR   ||
            }                                                                                                        // | || [B.3] VL_PE     ||
        }                                                                                                            // | || [B.3] VL_PLPE   ||
        if self.entries[0].index != 0                                                                                // | || [B.3] VL_Z01    ||
            || self.entries[0].plane != RegisterPlane::CenterEquilibrium                                             // | || [B.3] VL_Z02    ||
            || self.entries[0].tribble != *b"000"                                                                    // | || [B.3] VL_Z03    ||
            || self.entries[0].storage_offset_bytes != -1                                                            // | || [B.3] VL_Z04    ||
        {                                                                                                            // | || [B.3] VL_Z0B    ||
            return Err(ScanError::ParityMismatch);                                                                   // | || [B.3] VL_ZERR   ||
        }                                                                                                            // | || [B.3] VL_Z0E    ||
        for k in 1i8..=13 {                                                                                          // | || [B.3] VL_KLP    ||
            let pos = &self.entries[k as usize];                                                                     // | || [B.3] VL_POS    ||
            let neg = &self.entries[(13 + k) as usize];                                                              // | || [B.3] VL_NEG    ||
            if pos.index != k                                                                                        // | || [B.3] VL_K1     ||
                || neg.index != -k                                                                                   // | || [B.3] VL_K2     ||
                || Self::offset_mismatch(k, pos.storage_offset_bytes)                                                // | || [B.3] VL_K3     ||
                || Self::offset_mismatch(-k, neg.storage_offset_bytes)                                               // | || [B.3] VL_K4     ||
                || negate_tribble(pos.tribble) != neg.tribble                                                        // | || [B.3] VL_K5     ||
                || negate_tribble(neg.tribble) != pos.tribble                                                        // | || [B.3] VL_K6     ||
            {                                                                                                        // | || [B.3] VL_KB     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.3] VL_KERR   ||
            }                                                                                                        // | || [B.3] VL_KE     ||
        }                                                                                                            // | || [B.3] VL_KLPE   ||
        for i in 0..REGISTER_SLOTS_TOTAL {                                                                           // | || [B.3] VL_ULP    ||
            let e = &self.entries[i];                                                                                // | || [B.3] VL_EP     ||
            if RegisterPlane::for_index(e.index) != Some(e.plane)                                                    // | || [B.3] VL_U0     ||
                || e.code.len == 0 || e.name.len == 0 || e.group.len == 0                                            // | || [B.3] VL_U1     ||
                || e.x86_64.len == 0 || e.arm64.len == 0 || e.riscv64.len == 0                                       // | || [B.3] VL_U2     ||
            {                                                                                                        // | || [B.3] VL_UB     ||
                return Err(ScanError::ParityMismatch);                                                               // | || [B.3] VL_UERR   ||
            }                                                                                                        // | || [B.3] VL_UE     ||
            for other in self.entries.iter().skip(i + 1) {                                                           // | || [B.3] VL_U2LP   ||
                if e.name == other.name || e.code == other.code {                                                    // | || [B.3] VL_UNQ1   ||
                    return Err(ScanError::ParityMismatch);                                                           // | || [B.3] VL_UNQ2   ||
                }                                                                                                    // | || [B.3] VL_UNQ3   ||
            }                                                                                                        // | || [B.3] VL_U2E    ||
        }                                                                                                            // | || [B.3] VL_ULPE   ||
        Ok(())                                                                                                       // | || [B.3] VL_OK     ||
    }                                                                                                                // | || [B.3] FN_VALE   ||
    #[inline]                                                                                                        // | || [B.3] OM_INL    ||
    const fn offset_mismatch(index: i8, offset: i16) -> bool {                                                       // | || [B.3] FN_OM     ||
        match RegBank::storage_offset_for_index(index) {                                                             // | || [B.3] OM_BD1    ||
            Some(expected) => expected != offset,                                                                    // | || [B.3] OM_BD2    ||
            None => true,                                                                                            // | || [B.3] OM_BD3    ||
        }                                                                                                            // | || [B.3] OM_BD4    ||
    }                                                                                                                // | || [B.3] FN_OME    ||
}                                                                                                                    // | || [B.3] END_RT2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Reads/writes 27 CPU register names with Z0 safely dropping discards and zero heap.     : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: AlignedRegBank isolates cores on 64B lines; table verifies ISA parity.  : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | Compile-Time Silicon Pins, Self-Audit & 4-Section Tests                           || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 11 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 27 pockets, cache padding, and Z0 zero-sink behavior pass before any VM boots.       | || [A.0] HUMAN     ||
// || | WHY Systems: Verification locks 11 const asserts; Validation runs registers_self_audit() + 4-section tests.     | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=Z0 drop | Throw=RegError/ParityMismatch | Tripwire=const asserts & self-audit (+1/0/-1/NULL)| || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=11|self_audit=true|unit_tests=4|four_sections=true                              | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Compile-Time RegBank, AlignedRegBank & Silicon Transistor Pins | Z=0 PINS ]----------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(size_of::<RegBank>() == REGBANK_SIZE_BYTES);                                                   // | || [A.1] PIN_SZ    ||
const _: () = assert!(offset_of!(RegBank, exec) == EXEC_PLANE_OFFSET);                                               // | || [A.1] PIN_EX    ||
const _: () = assert!(offset_of!(RegBank, csr) == CSR_PLANE_OFFSET);                                                 // | || [A.1] PIN_CS    ||
const _: () = assert!(offset_of!(RegBank, ext) == EXT_PLANE_OFFSET);                                                 // | || [A.1] PIN_XT    ||
const _: () = assert!(REGBANK_SIZE_BYTES * 2 <= SECTOR_SIZE_BYTES);                                                  // | || [A.1] PIN_SEC   ||
const _: () = assert!(size_of::<AlignedRegBank>() == REGBANK_STRIDE_IDEAL_BYTES);                                    // | || [A.1] PIN_ASZ   ||
const _: () = assert!(align_of::<AlignedRegBank>() == CACHELINE_BYTES as usize);                                     // | || [A.1] PIN_AAL   ||
const _: () = assert!(REGBANK_SIZE_BYTES + REGBANK_PAD_IDEAL_BYTES == REGBANK_STRIDE_IDEAL_BYTES);                   // | || [A.1] PIN_PAD   ||
const _: () = assert!(REGBANK_SIZE_BYTES * 8 * 6 == REGBANK_SRAM_6T_TRANSISTORS);                                    // | || [A.1] PIN_6T    ||
const _: () = assert!(REGBANK_STRIDE_IDEAL_BYTES == REGBANK_STRIDE_BYTES as usize);                                  // | || [A.1] PIN_LIB   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_CL32A ||
    REGBANK_CACHELINES_MIN * (CACHELINE_BYTES_MIN as usize) == REGBANK_STRIDE_MIN_BYTES                              // | || [A.1] PIN_CL32B ||
);                                                                                                                   // | || [A.1] PIN_CL32C ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Pure In-Memory Registers Self-Audit Probe | Z=0 AUDIT ]------------------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies `208`B `RegBank`, `256`B `AlignedRegBank`, `Z0` sink, and all 27 ABI invariants. */                     // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SA3   ||
/** Returns a static diagnostic string if struct layout, alignment, or symmetry fails. */                            // | || [A.2] DOC_SA4   ||
pub fn registers_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if RegisterTable::canonical().validate_invariants().is_err() {                                                   // | || [A.2] SA_TBL    ||
        return Err("registers self-audit failed: canonical RegisterTable broken");                                   // | || [A.2] SA_TERR   ||
    }                                                                                                                // | || [A.2] SA_TE     ||
    let mut bank = RegBank::zeroed();                                                                                // | || [A.2] SA_BK     ||
    if bank.write(0, 0xCAFE).is_err() || bank.read(0) != Ok(0) {                                                     // | || [A.2] SA_Z0     ||
        return Err("registers self-audit failed: Z0 zero sink retained write");                                      // | || [A.2] SA_Z0E    ||
    }                                                                                                                // | || [A.2] SA_Z0END  ||
    if bank.write(4, 42).is_err()                                                                                    // | || [A.2] SA_RW1    ||
        || bank.read(4) != Ok(42)                                                                                    // | || [A.2] SA_RW2    ||
        || bank.write(-6, 0x1234).is_err()                                                                           // | || [A.2] SA_RW3    ||
        || bank.read(-6) != Ok(0x1234)                                                                               // | || [A.2] SA_RW4    ||
        || bank.write(-13, 0xBEEF).is_err()                                                                          // | || [A.2] SA_RW5    ||
        || bank.read(-13) != Ok(0xBEEF)                                                                              // | || [A.2] SA_RW6    ||
        || bank.read(14) != Err(RegError::OutOfBounds(14))                                                           // | || [A.2] SA_OOB    ||
    {                                                                                                                // | || [A.2] SA_RWB    ||
        return Err("registers self-audit failed: slot read/write or bounds failed");                                 // | || [A.2] SA_RWE    ||
    }                                                                                                                // | || [A.2] SA_RWEND  ||
    let mut abank = AlignedRegBank::zeroed();                                                                        // | || [A.2] SA_ABK    ||
    if size_of::<AlignedRegBank>() != 256                                                                            // | || [A.2] SA_AL1    ||
        || align_of::<AlignedRegBank>() != 64                                                                        // | || [A.2] SA_AL2    ||
        || abank.write(1, 77).is_err()                                                                               // | || [A.2] SA_AL3    ||
        || abank.read(1) != Ok(77)                                                                                   // | || [A.2] SA_AL4    ||
        || RegBank::aligned_stride(32) != 224                                                                        // | || [A.2] SA_AL5    ||
        || RegBank::aligned_stride(64) != 256                                                                        // | || [A.2] SA_AL6    ||
        || RegBank::aligned_stride(96) != 0                                                                          // | || [A.2] SA_AL7    ||
        || RegBank::cacheline_count(64) != 4                                                                         // | || [A.2] SA_AL8    ||
        || RegBank::cacheline_count(48) != 0                                                                         // | || [A.2] SA_AL9    ||
        || RegisterPlane::for_index(-1) != Some(RegisterPlane::CsrNegative)                                          // | || [A.2] SA_AL10   ||
    {                                                                                                                // | || [A.2] SA_ALB    ||
        return Err("registers self-audit failed: AlignedRegBank or stride drift");                                   // | || [A.2] SA_ALE    ||
    }                                                                                                                // | || [A.2] SA_ALEND  ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]-----------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Nominal Golden Surface Path across RegBank & AlignedRegBank)                          // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_registers_sec1_always_pass_canonical_and_regbank_rw() {                                                  // | || [A.3] T1_FN     ||
        let table = RegisterTable::canonical();                                                                      // | || [A.3] T1_TBL    ||
        assert!(table.validate_invariants().is_ok());                                                                // | || [A.3] T1_A1     ||
        let mut bank = RegBank::zeroed();                                                                            // | || [A.3] T1_BK     ||
        let mut aligned = AlignedRegBank::zeroed();                                                                  // | || [A.3] T1_ABK    ||
        for idx in -13i8..=13 {                                                                                      // | || [A.3] T1_LP     ||
            if idx != 0 {                                                                                            // | || [A.3] T1_NZ     ||
                let val = (idx as i64 as u64).wrapping_mul(0x101);                                                   // | || [A.3] T1_VL     ||
                bank.write(idx, val).unwrap();                                                                       // | || [A.3] T1_W1     ||
                aligned.write(idx, val).unwrap();                                                                    // | || [A.3] T1_W2     ||
                assert_eq!(bank.read(idx), Ok(val));                                                                 // | || [A.3] T1_R1     ||
                assert_eq!(aligned.read(idx), Ok(val));                                                              // | || [A.3] T1_R2     ||
            }                                                                                                        // | || [A.3] T1_NZE    ||
        }                                                                                                            // | || [A.3] T1_LPE    ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Bounds, Broken Symmetry, Mismatched Plane & Empty ABI Rejection)                       // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_registers_sec2_never_fail_bounds_and_broken_symmetry() {                                                 // | || [A.3] T2_FN     ||
        let mut bank = RegBank::zeroed();                                                                            // | || [A.3] T2_BK     ||
        assert_eq!(bank.read(-14), Err(RegError::OutOfBounds(-14)));                                                 // | || [A.3] T2_A1     ||
        assert_eq!(bank.write(14, 99), Err(RegError::OutOfBounds(14)));                                              // | || [A.3] T2_A2     ||
        let mut broken = RegisterTable::canonical();                                                                 // | || [A.3] T2_BRK    ||
        broken.entries[14].tribble = *b"+++";                                                                        // | || [A.3] T2_MUT1   ||
        assert_eq!(broken.validate_invariants(), Err(ScanError::ParityMismatch));                                    // | || [A.3] T2_A3     ||
        let mut bad_plane = RegisterTable::canonical();                                                              // | || [A.3] T2_BP     ||
        bad_plane.entries[14].plane = RegisterPlane::ExecPositive;                                                   // | || [A.3] T2_MUT2   ||
        assert_eq!(bad_plane.validate_invariants(), Err(ScanError::ParityMismatch));                                 // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (208B/256B Stride, Z0 Sink, Planes & Tribble Negation)                                  // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_registers_sec3_invariants_layout_and_tribble_mirror() {                                                  // | || [A.3] T3_FN     ||
        assert_eq!(size_of::<RegBank>(), 208);                                                                       // | || [A.3] T3_A1     ||
        assert_eq!(size_of::<AlignedRegBank>(), 256);                                                                // | || [A.3] T3_A2     ||
        assert_eq!(align_of::<AlignedRegBank>(), 64);                                                                // | || [A.3] T3_A3     ||
        assert_eq!(RegBank::aligned_stride(32), 224);                                                                // | || [A.3] T3_A4     ||
        assert_eq!(RegBank::aligned_stride(64), 256);                                                                // | || [A.3] T3_A5     ||
        assert_eq!(RegBank::cacheline_count(128), 2);                                                                // | || [A.3] T3_A6     ||
        let mut bank = RegBank::zeroed();                                                                            // | || [A.3] T3_BK     ||
        bank.write(0, u64::MAX).unwrap();                                                                            // | || [A.3] T3_WZ0    ||
        assert_eq!(bank.read(0), Ok(0));                                                                             // | || [A.3] T3_RZ0    ||
        let table = RegisterTable::canonical();                                                                      // | || [A.3] T3_TBL    ||
        for k in 1i8..=13 {                                                                                          // | || [A.3] T3_LP     ||
            assert_eq!(negate_tribble(table.entries[k as usize].tribble),                                            // | || [A.3] T3_NEG1   ||
                table.entries[(13 + k) as usize].tribble);                                                           // | || [A.3] T3_NEG2   ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)                                                        // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_registers_sec4_emergence_self_audit_and_readiness() {                                                    // | || [A.3] T4_FN     ||
        assert!(registers_self_audit().is_ok());                                                                     // | || [A.3] T4_A1     ||
        assert!(is_registers_ready());                                                                               // | || [A.3] T4_A2     ||
        assert_eq!(registers_status(), "READY");                                                                     // | || [A.3] T4_A3     ||
        assert_eq!(REGISTERS_MODULE_ID, "omnicode.track0.bedrock.registers");                                        // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, 4 T4 Switch Positions & Exodus 26:2 Seal                                 || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms all 27 CPU register pockets and cache alignments passed before Track 1 wakes up.         | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_registers_ready(), registers_status(), REGISTERS_MODULE_ID & 4 T4 switch states.        | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 11 static asserts, registers_self_audit(), and 4 test sections.            | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the `RegBank` ABI and 27-slot contract pass preflight. */                                    // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_registers_ready() -> bool { registers_self_audit().is_ok() }                                               // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 register bedrock queries. */                                    // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn registers_status() -> &'static str {                                                                          // | || [C.1] FN_STS1   ||
    if is_registers_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 11 static pins + registers_self_audit + 4 test sections green; 208B/256B ABI live.               | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Z0 sink caught write cleanly or bank initialized awaiting VM instruction execution.              | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> OutOfBounds(-14/+14), ParityMismatch, or unknown plane snaps transaction back.                   | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> RegBank size/offset drift or invalid cache stride locks Track 1 dispatch.                        | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 Registers Module Identity Seal | Z=0 SEAL ]------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 signed tribble register ABI module. */                                      // | || [C.3] DOC_ID    ||
pub const REGISTERS_MODULE_ID: &str = "omnicode.track0.bedrock.registers";                                           // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by Exodus 26:2) | Z=-1 SANCTUARY ]---------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | ALL THE CURTAINS SHALL HAVE ONE MEASURE ] ------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Numbers 16:12 (open:WEB) [C17.75[-++0-]]                                                 : || [Z:-1] 3RD KEY  ||
// ||   :   "Moses sent to call Dathan and Abiram, the sons of Eliab; and they said, We won't come up:"                 : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
