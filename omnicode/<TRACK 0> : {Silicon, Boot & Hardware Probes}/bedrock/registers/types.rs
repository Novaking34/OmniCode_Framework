// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Leaf 0 Signed Tribble Bounds & Types (Rust)           | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/bedrock/registers/types.rs                         | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers.types                                                          | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.rust                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 0 (Signed Tribble Bounds, Plane Enum & Slot Polarity Maps)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_module | zero_heap_nostd_leaf                                                            | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`-13..0..+13` Signed Tribble Registers)                            | || [M.4] SYSTEM    ||
// || | @role          1:1 Rust no_std Mirror of registers/types.h (Bounds, Cache Stride Consts, Enums & Tribble Ops)   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; no_std pure core Floor 3 Leaf 0)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 #![no_std] pure core | zero_unsafe | ALLOC_ZERO_HEAP                       | || [M.5] CHASSIS   ||
// || | @scale         O(1) stack-only slot/plane mappings & balanced 3-trit negation parity across 27 slots            | || [M.5] SCALE     ||
// || | @seams         in: core | out: registers/{bank,table,mod}.rs, readers/, include/bedrock/registers/types.h       | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly pure core:: only (#![no_std], zero std, zero unsafe, zero heap allocations).         | || [M.6] INVAR 2   ||
// || |                3. Pins exact `-13..=13` tribble symmetry (`27` slots, `208B` bank, `256B` stride) matching C.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv 2 Samuel 12:30                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And he took their king's crown from off his head, the weight whereof was a talent of gold..."              : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web 1 John 2:10                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "He who loves his brother remains in the light, and there is no occasion for stumbling in him."             : || [Z:-1] LIGHT    ||
// ||   : @principle     Mirror signed tribble register bounds, cache strides & plane enums 1:1 in safe no_std Rust     : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8a32db2acd8f040eb74c015d:64f1732596338d56bb187057654620ac54290921b595ddd0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Holds all 27 named pocket boundaries, sigils, and `-`/`0`/`+` tribble flip helpers   : || [Z:-1] HUMAN    ||
// ||   :     in clean pure Rust mirroring the C geometry header slot for slot.                                         : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 0 owning RegisterPlane, RegError, architectural   : || [Z:-1] ENGINE   ||
// ||   :     bounds, 6T SRAM constants, canonical_slot(), negate_tribble() & parse_tribble() with zero cyclic imports. : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Bounds, Enums & Firewall         | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Chambers: O.1 Docs | O.2 Firewall | O.3 Silicon Bounds | O.4 Enums | O.5 Model | O.6 Gate                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Module Documentation & Pure Core Contract | Z=0 MACHINE SURFACE ]--------------------------------------+ || [O.1] Z=0 BOX   ||
/*! Floor 3 Leaf 0 signed tribble register bounds, cache strides & tribble helpers. */                               // | || [O.1] DOC_1     ||
/*! */                                                                                                               // | || [O.1] DOC_SP    ||
/*! ### For Systems Programmers & Engine Architects */                                                               // | || [O.1] DOC_SYS   ||
/*! Pure `core` 1:1 mirror of `include/bedrock/registers/types.h` cleanly. */                                        // | || [O.1] DOC_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Zero-Std, Zero-Dep & Zero-Unsafe Firewall | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] Z=0 BOX   ||
// Pure Floor 3 types leaf: #![no_std], pure core, zero unsafe & zero allocations.                                   // | || [O.2] CORE_ONLY ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Architectural Bounds, Header Parity & Silicon-Cell Strides | Z=0 BOUNDS ]------------------------------+ || [O.3] Z=0 BOX   ||
/** Floor 3 registers ABI revision pinned to Rev 5 (`OMNI_REGISTERS_INTERFACE_REV`). */                              // | || [O.3] DOC_REV   ||
pub const REGISTERS_INTERFACE_REV: u8 = 5;                                                                           // | || [O.3] REV5      ||
/** Minimum signed tribble register address (`-13` / `E-13` / `---`). */                                             // | || [O.3] DOC_AMIN  ||
pub const REGISTER_ADDRESS_MIN: i8 = -13;                                                                            // | || [O.3] ADDR_MIN  ||
/** Maximum signed tribble register address (`+13` / `X+13` / `+++`). */                                             // | || [O.3] DOC_AMAX  ||
pub const REGISTER_ADDRESS_MAX: i8 = 13;                                                                             // | || [O.3] ADDR_MAX  ||
/** Total architectural tribble slots (`-13..0..+13` = `27`). */                                                     // | || [O.3] DOC_TOT   ||
pub const REGISTER_SLOTS_TOTAL: usize = 27;                                                                          // | || [O.3] SLOTS_TOT ||
/** Stored RAM-backed 64-bit slots inside `RegBank` (`26`, excluding `Z0`). */                                       // | || [O.3] DOC_STOR  ||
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
/** Exact C/Rust ABI size of `RegBank` (`26 * 8 = 208` bytes). */                                                    // | || [O.3] DOC_RBSZ  ||
pub const REGBANK_SIZE_BYTES: usize = 208;                                                                           // | || [O.3] RB_SIZE   ||
/** Byte offset of positive execution plane (`+1..=+13`) inside `RegBank`. */                                        // | || [O.3] DOC_EXOFF ||
pub const EXEC_PLANE_OFFSET: usize = 0;                                                                              // | || [O.3] EXEC_OFF  ||
/** Byte size of positive execution plane inside `RegBank` (`13 * 8 = 104`). */                                      // | || [O.3] DOC_EXSZ  ||
pub const EXEC_PLANE_SIZE_BYTES: usize = 104;                                                                        // | || [O.3] EXEC_SIZE ||
/** Byte offset of negative hardware CSR plane (`-1..=-8`) inside `RegBank`. */                                      // | || [O.3] DOC_CROFF ||
pub const CSR_PLANE_OFFSET: usize = 104;                                                                             // | || [O.3] CSR_OFF   ||
/** Byte size of negative hardware CSR plane inside `RegBank` (`8 * 8 = 64`). */                                     // | || [O.3] DOC_CRSZ  ||
pub const CSR_PLANE_SIZE_BYTES: usize = 64;                                                                          // | || [O.3] CSR_SIZE  ||
/** Byte offset of reserved extension lanes (`-9..=-13`) inside `RegBank`. */                                        // | || [O.3] DOC_ETOFF ||
pub const EXT_PLANE_OFFSET: usize = 168;                                                                             // | || [O.3] EXT_OFF   ||
/** Byte size of negative extension plane inside `RegBank` (`5 * 8 = 40`). */                                        // | || [O.3] DOC_ETSZ  ||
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
/** Minimum 32B cache lines spanning one `208`B `RegBank` (`7` lines -> `224` B). */                                 // | || [O.3] DOC_CLMN  ||
pub const REGBANK_CACHELINES_MIN: usize = 7;                                                                         // | || [O.3] RB_CL7    ||
/** Ideal 64B cache lines spanning one `208`B `RegBank` (`4` lines -> `256` B). */                                   // | || [O.3] DOC_CLID  ||
pub const REGBANK_CACHELINES_IDEAL: usize = 4;                                                                       // | || [O.3] RB_CL4    ||
/** Maximum 128B cache lines spanning one `208`B `RegBank` (`2` lines -> `256` B). */                                // | || [O.3] DOC_CLMX  ||
pub const REGBANK_CACHELINES_MAX: usize = 2;                                                                         // | || [O.3] RB_CL2    ||
/** Minimum aligned `RegBank` cache stride at `32`B lines (`224` B). */                                              // | || [O.3] DOC_STMIN ||
pub const REGBANK_STRIDE_MIN_BYTES: usize = 224;                                                                     // | || [O.3] RB_ST224  ||
/** Ideal aligned `RegBank` cache stride at `64`/`128`B lines (`256` B). */                                          // | || [O.3] DOC_STID  ||
pub const REGBANK_STRIDE_IDEAL_BYTES: usize = 256;                                                                   // | || [O.3] RB_ST256  ||
/** Trailing cache-line pad bytes between `208`B `RegBank` and `256`B stride (`48` B). */                            // | || [O.3] DOC_PAD   ||
pub const REGBANK_PAD_IDEAL_BYTES: usize = 48;                                                                       // | || [O.3] RB_PAD48  ||
/** Physical 6T CMOS SRAM transistors holding one `208`B `RegBank` (`9984`). */                                      // | || [O.3] DOC_6T    ||
pub const REGBANK_SRAM_6T_TRANSISTORS: usize = 9984;                                                                 // | || [O.3] SRAM_9984 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: RegisterPlane & RegError Polarity Enums | Z=0 SURFACE ]------------------------------------------------+ || [O.4] Z=0 BOX   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Fixes all 27 register bounds (`-13..=13`) and plane rules cleanly in one shared base.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Leaf 0 exports geometry constants, RegisterPlane & RegError 1:1 with C. : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] Z=-1 BOX ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|zero_unsafe=true                        : || [O.6] PROMISE   ||
// ||   : 27-slot geometry constants and polarity enums aligned cleanly; entering Block 3 mapping primitives.           : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Polarity Maps & Tribble Helpers         | [Z:+1] BODY      || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] RegisterPlane Mapping | [B.2] Slot & Tribble Polarity Helpers | WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Order & Body Cogs | Z=0 NAVIGATION MAP ]------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   RegisterPlane Methods : `from_id`, `from_body_room`, `for_index`, `polarity`.                | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Slot & Tribble Ops    : `canonical_slot`, `negate_tribble`, `parse_tribble`.                 | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] RegisterPlane Decoders & Polarity Maps | Z=0 COGS ]-------------------------------------------+ || [B.1] Z=0 BOX   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: {Circle} Canonical Slot Index & Balanced Tribble Polarity Helpers | Z=0 COGS ]-------------------------+ || [B.2] Z=0 BOX   ||
/** Maps signed register index (`-13..=+13`) to canonical slot index (`0..=26`). */                                  // | || [B.2] DOC_CSL   ||
#[inline]                                                                                                            // | || [B.2] CSL_INL   ||
#[must_use]                                                                                                          // | || [B.2] CSL_MU    ||
pub const fn canonical_slot(index: i8) -> Option<usize> {                                                            // | || [B.2] FN_CSL    ||
    match index {                                                                                                    // | || [B.2] CSL_MT    ||
        0 => Some(0),                                                                                                // | || [B.2] CSL_0     ||
        1..=13 => Some(index as usize),                                                                              // | || [B.2] CSL_P     ||
        -13..=-1 => Some(13 + (-index) as usize),                                                                    // | || [B.2] CSL_N     ||
        _ => None,                                                                                                   // | || [B.2] CSL_X     ||
    }                                                                                                                // | || [B.2] CSL_ME    ||
}                                                                                                                    // | || [B.2] FN_CSLE   ||
/** Flips a 3-trit balanced tribble (`'+' <-> '-'`, `'0' -> '0'`). */                                                // | || [B.2] DOC_NEG1  ||
/** */                                                                                                               // | || [B.2] DOC_NEG2  ||
/** # Examples */                                                                                                    // | || [B.2] DOC_NEG3  ||
/** ``` */                                                                                                           // | || [B.2] DOC_NEG4  ||
/** use omnicode_track0::registers::negate_tribble; */                                                               // | || [B.2] DOC_NEG5  ||
/** assert_eq!(negate_tribble(*b"0+-"), *b"0-+"); */                                                                 // | || [B.2] DOC_NEG6  ||
/** ``` */                                                                                                           // | || [B.2] DOC_NEG7  ||
#[inline]                                                                                                            // | || [B.2] NEG_INL   ||
#[must_use]                                                                                                          // | || [B.2] NEG_MU    ||
pub const fn negate_tribble(tri: [u8; 3]) -> [u8; 3] {                                                               // | || [B.2] FN_NEG    ||
    let mut out = [b'0'; 3];                                                                                         // | || [B.2] NEG_OUT   ||
    let mut i = 0;                                                                                                   // | || [B.2] NEG_I     ||
    while i < 3 {                                                                                                    // | || [B.2] NEG_LP    ||
        out[i] = match tri[i] { b'+' => b'-', b'-' => b'+', _ => b'0' };                                             // | || [B.2] NEG_SW    ||
        i += 1;                                                                                                      // | || [B.2] NEG_INC   ||
    }                                                                                                                // | || [B.2] NEG_LE    ||
    out                                                                                                              // | || [B.2] NEG_RET   ||
}                                                                                                                    // | || [B.2] FN_NEGE   ||
/** Parses a 3-byte ASCII balanced tribble composed solely of `-`, `0`, `+`. */                                      // | || [B.2] DOC_PT    ||
#[inline]                                                                                                            // | || [B.2] PT_INL    ||
#[must_use]                                                                                                          // | || [B.2] PT_MU     ||
pub fn parse_tribble(s: &str) -> Option<[u8; 3]> {                                                                   // | || [B.2] FN_PT     ||
    let b = s.trim().as_bytes();                                                                                     // | || [B.2] PT_B      ||
    if b.len() != 3 { return None; }                                                                                 // | || [B.2] PT_LEN    ||
    for &ch in b { if ch != b'-' && ch != b'0' && ch != b'+' { return None; } }                                      // | || [B.2] PT_CHK    ||
    Some([b[0], b[1], b[2]])                                                                                         // | || [B.2] PT_OK     ||
}                                                                                                                    // | || [B.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] ----------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Turns pocket names and `-13..=+13` signs into clean slot numbers and balanced tribbles.: || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero heap allocations, zero unsafe code, pure Leaf 0 shared cleanly.    : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] -------------------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|no_std=true|zero_heap=true|zero_unsafe=true|no_leak=true    : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 3 Static Bounds Pins, Self-Audit & 4-Section Suite             | [Z:+1] AUDIT     || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 3 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Suite                           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || |   + - [ Dual-Audience WHY, QA Map & Audit Contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 BOX  ||
// || |   : [A.1] [VERIFY] 3 Bounds/Rev Pins | [A.2] [VALIDATE] reg_types_self_audit | [A.3] 4 Unit Tests           :   | || [A.0] Z=-1 MAP  ||
// || |   : WHY Everyday: Confirms 27 pocket bounds, plane labels & tribble flips agree before RegBank boots.       :   | || [A.0] Z=-1 WHY  ||
// || |   : WHY Systems: Verification locks 3 const asserts; Validation runs reg_types_self_audit & 4 tests.        :   | || [A.0] Z=-1 ENG  ||
// || |   : Signal Triad: Catch=0 Z0 | Throw=None/Bad | Tripwire=reg_types_self_audit (+1/0/-1)                     :   | || [A.0] Z=-1 TRID ||
// || |   : @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                          :   | || [A.0] CONTRACT  ||
// || |   : @audit_contract+ static_asserts=3|self_audit=true|unit_tests=4|four_sections=true                       :   | || [A.0] CONTRACT+ ||
// || |   : @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                          :   | || [A.0] CONTRACT2 ||
// || |   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - +   | || [A.0] Z=-1 END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time Tribble Symmetry, Partition Sum & Rev Pins | Z=0 PINS ]--------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(REGISTERS_INTERFACE_REV == 5 && REGISTER_SLOTS_TOTAL == 27);                                   // | || [A.1] PIN_REV   ||
const _: () = assert!(EXEC_SLOT_COUNT + CSR_SLOT_COUNT + EXT_SLOT_COUNT == STORED_SLOTS);                            // | || [A.1] PIN_SUM   ||
const _: () = assert!(STORED_SLOTS + 1 == REGISTER_SLOTS_TOTAL && PLANE_COUNT == 4);                                 // | || [A.1] PIN_ALL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure In-Memory Register Types Self-Audit | Z=0 AUDIT ]--------------------------------------+ || [A.2] Z=0 BOX   ||
/** Audits plane decoders, slot mapping, `negate_tribble`, and `parse_tribble` cleanly. */                           // | || [A.2] DOC_SA1   ||
/** */                                                                                                               // | || [A.2] DOC_SA2   ||
/** # Errors */                                                                                                      // | || [A.2] DOC_SAE   ||
/** Returns static diagnostic if any Leaf 0 plane, slot, or tribble invariant drifts. */                             // | || [A.2] DOC_SA3   ||
/** */                                                                                                               // | || [A.2] DOC_SA4   ||
/** # Examples */                                                                                                    // | || [A.2] DOC_SA5   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA6   ||
/** assert!(omnicode_track0::registers::types::reg_types_self_audit().is_ok()); */                                   // | || [A.2] DOC_SA7   ||
/** ``` */                                                                                                           // | || [A.2] DOC_SA8   ||
pub fn reg_types_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if RegisterPlane::from_id("csr_negative") != Some(RegisterPlane::CsrNegative)                                    // | || [A.2] SA_P1     ||
        || RegisterPlane::from_body_room(4) != Some(RegisterPlane::ExtReserved)                                      // | || [A.2] SA_P2     ||
        || RegisterPlane::for_index(-1) != Some(RegisterPlane::CsrNegative)                                          // | || [A.2] SA_P3     ||
        || RegisterPlane::ExtReserved.polarity() != -1                                                               // | || [A.2] SA_P4     ||
    {                                                                                                                // | || [A.2] SA_PB     ||
        return Err("registers::types self-audit failed: plane map drifted");                                         // | || [A.2] SA_PE     ||
    }                                                                                                                // | || [A.2] SA_PEND   ||
    if canonical_slot(0) != Some(0)                                                                                  // | || [A.2] SA_CS     ||
        || canonical_slot(-13) != Some(26)                                                                           // | || [A.2] SA_CS2    ||
        || canonical_slot(14).is_some()                                                                              // | || [A.2] SA_CS3    ||
    {                                                                                                                // | || [A.2] SA_CSB    ||
        return Err("registers::types self-audit failed: canonical_slot drifted");                                    // | || [A.2] SA_CE     ||
    }                                                                                                                // | || [A.2] SA_CEND   ||
    if parse_tribble(" 0+- ") != Some(*b"0+-") || negate_tribble(*b"0+-") != *b"0-+" ||                              // | || [A.2] SA_T1     ||
        parse_tribble("abc").is_some()                                                                               // | || [A.2] SA_T2     ||
    {                                                                                                                // | || [A.2] SA_TB     ||
        return Err("registers::types self-audit failed: tribble helper drifted");                                    // | || [A.2] SA_TE     ||
    }                                                                                                                // | || [A.2] SA_TEND   ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Four-Section Ontological Leaf 0 Test Suite | Z=0 SUITE ]-----------------------------------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Plane Lookups, Polarity & Canonical Slot Bounds)                                      // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_reg_types_sec1_always_pass_planes_and_slots() {                                                          // | || [A.3] T1_FN     ||
        assert_eq!(RegisterPlane::for_index(4), Some(RegisterPlane::ExecPositive));                                  // | || [A.3] T1_A1     ||
        assert_eq!(RegisterPlane::ExecPositive.polarity(), 1);                                                       // | || [A.3] T1_A2     ||
        assert_eq!(canonical_slot(13), Some(13));                                                                    // | || [A.3] T1_A3     ||
        assert_eq!(parse_tribble("-0+"), Some(*b"-0+"));                                                             // | || [A.3] T1_A4     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Out-of-Bounds Indices, Unknown Planes & Bad Tribbles)                                  // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_reg_types_sec2_never_fail_rejections() {                                                                 // | || [A.3] T2_FN     ||
        assert_eq!(RegisterPlane::from_id("bad"), None);                                                             // | || [A.3] T2_A1     ||
        assert_eq!(RegisterPlane::from_body_room(5), None);                                                          // | || [A.3] T2_A2     ||
        assert_eq!(canonical_slot(-14), None);                                                                       // | || [A.3] T2_A3     ||
        assert_eq!(parse_tribble("+0"), None);                                                                       // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (Double-Negation Involution & Bijection Across -13..=13)                                // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_reg_types_sec3_invariants_bijection() {                                                                  // | || [A.3] T3_FN     ||
        assert_eq!(negate_tribble(negate_tribble(*b"+-0")), *b"+-0");                                                // | || [A.3] T3_A1     ||
        for idx in REGISTER_ADDRESS_MIN..=REGISTER_ADDRESS_MAX {                                                     // | || [A.3] T3_LP     ||
            assert!(canonical_slot(idx).is_some() && RegisterPlane::for_index(idx).is_some());                       // | || [A.3] T3_A2     ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & Leaf 0 Readiness)                                                          // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_reg_types_sec4_emergence_readiness() {                                                                   // | || [A.3] T4_FN     ||
        assert!(reg_types_self_audit().is_ok());                                                                     // | || [A.3] T4_A1     ||
        assert!(is_reg_types_ready());                                                                               // | || [A.3] T4_A2     ||
        assert_eq!(reg_types_status(), "READY");                                                                     // | || [A.3] T4_A3     ||
        assert_eq!(REG_TYPES_MODULE_ID, "omnicode.track0.bedrock.registers.types");                                  // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Leaf 0 Readiness, T4 Switch Positions & Closing Seal                   | [Z:+1] CLOSING    || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Confirms register names, polarities & tribble rules pass checks before bank storage mounts.       | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_reg_types_ready(), reg_types_status(), REG_TYPES_MODULE_ID & T4 switches cleanly.       | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 3 static pins and reg_types_self_audit() in Block 4.                       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Leaf 0 Readiness Probe & Status Handshake | Z=0 PORT ]-------------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when Floor 3 Leaf 0 (`registers::types`) passes [`reg_types_self_audit`]. */                      // | || [C.1] DOC_RDY   ||
/** */                                                                                                               // | || [C.1] DOC_RDYS  ||
/** # Examples */                                                                                                    // | || [C.1] DOC_RDYE  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY1  ||
/** assert!(omnicode_track0::registers::types::is_reg_types_ready()); */                                             // | || [C.1] DOC_RDY2  ||
/** ``` */                                                                                                           // | || [C.1] DOC_RDY3  ||
#[must_use]                                                                                                          // | || [C.1] FN_RDY_M  ||
pub fn is_reg_types_ready() -> bool { reg_types_self_audit().is_ok() }                                               // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 Floor 3 Leaf 0 diagnostics. */                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] FN_STS_M  ||
pub fn reg_types_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_reg_types_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STSB   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 3 static pins + self_audit green; 27-slot geometry & plane enums ready for bank & table.         | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Z0 equilibrium index (000) settled at center polarity awaiting banked reads/writes.              | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Invalid tribble string, unknown plane ID, or out-of-range index returns None/OutOfBounds.        | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> Static Rev 5 or 27-slot partition drift blocks Floor 3 compilation pre-boot.                     | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Floor 3 Leaf 0 Module Identity Seal | Z=0 SEAL ]---------------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical module identity constant for Floor 3 Leaf 0 (`registers::types`). */                                   // | || [C.3] DOC_ID    ||
pub const REG_TYPES_MODULE_ID: &str = "omnicode.track0.bedrock.registers.types";                                     // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: OUTWARD 3RD KEY WITNESS | Z=-1 SANCTUARY ]-------------------------------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | MIRROR FLOOR 3 BOUNDS ] ------------------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key Numbers 25:4 (open:WEB) [C18.101[0-+-+]]                                                 : || [Z:-1] 3RD REF  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
