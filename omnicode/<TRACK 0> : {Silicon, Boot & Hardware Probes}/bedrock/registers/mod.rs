// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 0 Signed Tribble Register Bank -13..0..+13 & Multi-ISA ABI )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          bedrock/registers/mod.rs
// @id            omnicode.track0.bedrock.registers
// @layer         Track 0 Layer 1 - Silicon ABI Bedrock (Registers)
// @archetype     bedrock | signed_tribble_regbank_abi
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 0 Silicon ABI (`RegBank` / `omnicode_regbank_t`)
// @role          Pin 208-Byte 27-Slot Register ABI, Parity Table & Invariants
// @maturity      Leg 0 Pass 1 Bedrock Implementation (ALLOC_ZERO_HEAP)
// @chassis       zero-deps | Rust 2024 no_std pure core
// @scale         O(1) slot read/write; 208 bytes fitting < half of 512B sector
// @seams         in: data/abi/registers.{toml,tablet} | out: Track 1 VM, boot
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. 27 signed tribble slots (-13..0..+13); 26 stored x 8B = 208B.
//                3. Slot 0 (discard/Z0) drops writes and reads 0 with 0B RAM.
//                4. Tribble polarity negation (+ <-> -) maps (-k, +k) bijectively.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the zero-heap `#[repr(C)]` `RegBank` runtime bank alongside the
//   complete 27-slot multi-ISA architectural table pinned in `data/abi/`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives the CPU 27 clearly named fast slots balanced around zero (`discard`):
//   positive slots mirror human pronouns (`head`, `home`, `it`, `self`, `other`)
//   while negative slots mirror hardware status truth (`root`, `clock`, `cap`).
//
//   ### For Systems Programmers & Engine Architects:
//   Enforces compile-time `size_of::<RegBank>() == 208` and exact plane byte
//   offsets (`0`, `104`, `168`) for zero-copy FFI with `omnicode_regbank_t`.
// =============================================================================

//! Signed tribble register bank (`-13..=13`, `208`-byte `#[repr(C)] RegBank`)
//! and dual `.toml`/`.tablet` readers.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Dual Reader Module, ABI Memory Constants, RegBank & Tribble Helpers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Submodule Declarations & Core Layout Constants
// -----------------------------------------------------------------------------

pub mod reader;

use core::mem::{offset_of, size_of};

use crate::scan::{FixedStr, ScanError, SourceFormat, SourceOrigin};

/// Minimum signed tribble register address (`-13` / `E-13` / `---`).
pub const REGISTER_ADDRESS_MIN: i8 = -13;

/// Maximum signed tribble register address (`+13` / `X+13` / `+++`).
pub const REGISTER_ADDRESS_MAX: i8 = 13;

/// Total architectural tribble slots (`-13..0..+13` = `27`).
pub const REGISTER_SLOTS_TOTAL: usize = 27;

/// Stored RAM-backed 64-bit slots inside [`RegBank`] (`26`, excluding `Z0`).
pub const STORED_SLOTS: usize = 26;

/// Architectural index of the unbacked center equilibrium zero sink (`discard`).
pub const ZERO_SINK_INDEX: i8 = 0;

/// Bit width of every stored register word (`64`).
pub const WORD_BITS: u8 = 64;

/// Byte width of every stored register word (`8`).
pub const WORD_BYTES: usize = 8;

/// Exact C/Rust ABI size of [`RegBank`] (`26 * 8 = 208` bytes).
pub const REGBANK_SIZE_BYTES: usize = 208;

/// Byte offset of positive execution plane (`+1..=+13`) inside [`RegBank`].
pub const EXEC_PLANE_OFFSET: usize = 0;

/// Byte offset of negative hardware CSR plane (`-1..=-8`) inside [`RegBank`].
pub const CSR_PLANE_OFFSET: usize = 104;

/// Byte offset of reserved extension lanes (`-9..=-13`) inside [`RegBank`].
pub const EXT_PLANE_OFFSET: usize = 168;

/// Standard sector alignment size (`512` bytes) for FaithNet/storage checks.
pub const SECTOR_SIZE_BYTES: usize = 512;

/// Number of symmetric register polarity planes (`center`, `+exec`, `-csr`, `-ext`).
pub const PLANE_COUNT: usize = 4;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Polarity Planes, Runtime Errors & `#[repr(C)] RegBank`
// -----------------------------------------------------------------------------

/// Symmetric polarity partition of the 27-slot register bank.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterPlane {
    /// Center equilibrium zero sink (`0` / `Z0`).
    CenterEquilibrium = 0,
    /// Positive execution & pronoun plane (`+1..=+13`).
    ExecPositive = 1,
    /// Negative silicon CSR plane (`-1..=-8`).
    CsrNegative = 2,
    /// Reserved hardware extension lanes (`-9..=-13`).
    ExtReserved = 3,
}

impl RegisterPlane {
    /// Parses a schema plane identifier (`"center_equilibrium"`, etc.).
    pub fn from_id(id: &str) -> Option<Self> {
        match id.trim() {
            "center_equilibrium" => Some(Self::CenterEquilibrium),
            "exec_positive" => Some(Self::ExecPositive),
            "csr_negative" => Some(Self::CsrNegative),
            "ext_reserved" => Some(Self::ExtReserved),
            _ => None,
        }
    }

    /// Maps a `BLOCK 3` room minor coordinate (`3.1..3.4`) in `registers.tablet`.
    pub const fn from_body_room(room_minor: u8) -> Option<Self> {
        match room_minor {
            1 => Some(Self::CenterEquilibrium),
            2 => Some(Self::ExecPositive),
            3 => Some(Self::CsrNegative),
            4 => Some(Self::ExtReserved),
            _ => None,
        }
    }

    /// Returns ternary plane polarity (`0`, `+1`, or `-1`).
    pub const fn polarity(self) -> i8 {
        match self {
            Self::CenterEquilibrium => 0,
            Self::ExecPositive => 1,
            Self::CsrNegative | Self::ExtReserved => -1,
        }
    }
}

/// Out-of-range tribble register index access error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegError {
    /// Register index outside signed tribble bounds `-13..=+13`.
    OutOfBounds(i8),
}

/// Packed `208`-byte C-compatible register snapshot storing all `26` non-zero slots.
///
/// Matches C `omnicode_regbank_t` layout byte for byte (`ALLOC_ZERO_HEAP`,
/// fitting in well under half of one `512`-byte disk/FaithNet sector).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegBank {
    /// Positive execution & pronoun slots `+1..=+13` (`13 * 8 = 104` bytes).
    pub exec: [u64; 13],
    /// Negative silicon CSR snapshot slots `-1..=-8` (`8 * 8 = 64` bytes).
    pub csr: [u64; 8],
    /// Negative reserved extension lanes `-9..=-13` (`5 * 8 = 40` bytes).
    pub ext: [u64; 5],
}

const _: () = assert!(size_of::<RegBank>() == REGBANK_SIZE_BYTES);
const _: () = assert!(offset_of!(RegBank, exec) == EXEC_PLANE_OFFSET);
const _: () = assert!(offset_of!(RegBank, csr) == CSR_PLANE_OFFSET);
const _: () = assert!(offset_of!(RegBank, ext) == EXT_PLANE_OFFSET);
const _: () = assert!(REGBANK_SIZE_BYTES * 2 <= SECTOR_SIZE_BYTES);

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Zero-Heap Register Specification Table Structures
// -----------------------------------------------------------------------------

/// Contiguous polarity plane descriptor parsed from `.toml` / `.tablet`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaneSpec {
    /// Plane enum discriminator.
    pub plane: RegisterPlane,
    /// Ternary polarity (`-1`, `0`, `+1`).
    pub polarity: i8,
    /// Lowest register index belonging to this plane.
    pub index_min: i8,
    /// Highest register index belonging to this plane.
    pub index_max: i8,
}

/// Complete fixed-size descriptor for one architectural register (`-13..=+13`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterSpec {
    /// Signed tribble index (`-13..=13`).
    pub index: i8,
    /// Balanced 3-trit glyph representation (for example `b"00+"`, `b"000"`).
    pub tribble: [u8; 3],
    /// Short register code (`"Z0"`, `"X+1"`, `"S-1"`, `"E-9"`, etc.).
    pub code: FixedStr<8>,
    /// Canonical human/speech name (`"discard"`, `"head"`, `"it"`, `"root"`, ...).
    pub name: FixedStr<16>,
    /// Owning polarity plane.
    pub plane: RegisterPlane,
    /// Functional group tag (`"nav"`, `"pronoun"`, `"csr"`, `"ext"`, etc.).
    pub group: FixedStr<16>,
    /// Byte offset inside [`RegBank`], or `-1` for unbacked zero sink `Z0`.
    pub storage_offset_bytes: i16,
    /// Primary `x86_64` ABI mapping label.
    pub x86_64: FixedStr<16>,
    /// Primary `ARM64` (`aarch64`) ABI mapping label.
    pub arm64: FixedStr<16>,
    /// Primary `RISC-V` (`riscv64`) ABI mapping label.
    pub riscv64: FixedStr<16>,
}

/// Full 27-slot register contract verified against `.toml` and `.tablet` files.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterTable {
    /// Minimum signed index (`-13`).
    pub address_min: i8,
    /// Maximum signed index (`+13`).
    pub address_max: i8,
    /// Total architectural slots (`27`).
    pub slots_total: u8,
    /// Stored 64-bit slots (`26`).
    pub stored_slots: u8,
    /// Word width in bytes (`8`).
    pub word_bytes: u8,
    /// Packed `RegBank` footprint in bytes (`208`).
    pub regbank_size_bytes: u16,
    /// Four polarity plane definitions (`0`, `+1`, `-1`, `-1`).
    pub planes: [PlaneSpec; PLANE_COUNT],
    /// Canonical ordered 27 slots: `0`, `+1..+13`, `-1..-13`.
    pub entries: [RegisterSpec; REGISTER_SLOTS_TOTAL],
}

/// Zero-heap provenance trace recording *where* every register entry loaded.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterTrace {
    /// Format parsed (`Toml` or `Tablet`).
    pub format: SourceFormat,
    /// Total source lines scanned across the input buffer.
    pub lines_scanned: u16,
    /// Provenance span for `[layout]` / `ROOM 2.2` struct bounds.
    pub header_origin: SourceOrigin,
    /// Provenance spans for all `4` `[[planes]]` / `ROOM 2.3` rows.
    pub plane_origins: [SourceOrigin; PLANE_COUNT],
    /// Provenance spans for all `27` register slots (`0`, `+1..+13`, `-1..-13`).
    pub entry_origins: [SourceOrigin; REGISTER_SLOTS_TOTAL],
}

impl RegisterTrace {
    /// Initializes an empty zeroed trace stamped with `format`.
    pub const fn empty(format: SourceFormat) -> Self {
        Self {
            format,
            lines_scanned: 0,
            header_origin: SourceOrigin::empty(format),
            plane_origins: [SourceOrigin::empty(format); PLANE_COUNT],
            entry_origins: [SourceOrigin::empty(format); REGISTER_SLOTS_TOTAL],
        }
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( RegBank Operations, Tribble Negation, Compiled Table & Invariant Prover )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: RegBank Runtime Operations & Slot Index Mapping
// -----------------------------------------------------------------------------

impl RegBank {
    /// Returns a zero-initialized `208`-byte register bank.
    pub const fn zeroed() -> Self {
        Self {
            exec: [0u64; 13],
            csr: [0u64; 8],
            ext: [0u64; 5],
        }
    }

    /// Reads slot `index` (`-13..=+13`). Slot `0` (`discard`) always returns `0`.
    ///
    /// # Errors
    /// Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`.
    pub const fn read(&self, index: i8) -> Result<u64, RegError> {
        match index {
            0 => Ok(0),
            1..=13 => Ok(self.exec[(index - 1) as usize]),
            -8..=-1 => Ok(self.csr[((-index) - 1) as usize]),
            -13..=-9 => Ok(self.ext[((-index) - 9) as usize]),
            _ => Err(RegError::OutOfBounds(index)),
        }
    }

    /// Writes `value` into slot `index`. Writes to `0` (`discard`) drop silently.
    ///
    /// # Errors
    /// Returns [`RegError::OutOfBounds`] if `index` is outside `-13..=13`.
    pub fn write(&mut self, index: i8, value: u64) -> Result<(), RegError> {
        match index {
            0 => Ok(()),
            1..=13 => {
                self.exec[(index - 1) as usize] = value;
                Ok(())
            }
            -8..=-1 => {
                self.csr[((-index) - 1) as usize] = value;
                Ok(())
            }
            -13..=-9 => {
                self.ext[((-index) - 9) as usize] = value;
                Ok(())
            }
            _ => Err(RegError::OutOfBounds(index)),
        }
    }

    /// Computes exact [`RegBank`] byte offset (`-1` for `Z0`, `0..=200` in 8B
    /// stride for `1..=13` and `-1..=-13`).
    pub const fn storage_offset_for_index(index: i8) -> Option<i16> {
        match index {
            0 => Some(-1),
            1..=13 => Some(((index - 1) as i16) * 8),
            -13..=-1 => Some(104 + (((-index) - 1) as i16) * 8),
            _ => None,
        }
    }
}

impl Default for RegBank {
    fn default() -> Self {
        Self::zeroed()
    }
}

/// Maps register index (`-13..=+13`) to canonical slot index (`0..=26`):
/// `0 -> 0`, `+1..=+13 -> 1..=13`, `-1..=-13 -> 14..=26`.
pub const fn canonical_slot(index: i8) -> Option<usize> {
    match index {
        0 => Some(0),
        1..=13 => Some(index as usize),
        -13..=-1 => Some(13 + (-index) as usize),
        _ => None,
    }
}

/// Flips a 3-trit balanced tribble (`'+' <-> '-'`, `'0' -> '0'`).
pub const fn negate_tribble(tri: [u8; 3]) -> [u8; 3] {
    let mut out = [b'0'; 3];
    let mut i = 0;
    while i < 3 {
        out[i] = match tri[i] {
            b'+' => b'-',
            b'-' => b'+',
            _ => b'0',
        };
        i += 1;
    }
    out
}

/// Parses a 3-byte ASCII balanced tribble composed solely of `-`, `0`, `+`.
pub fn parse_tribble(s: &str) -> Option<[u8; 3]> {
    let b = s.trim().as_bytes();
    if b.len() != 3 {
        return None;
    }
    for &ch in b {
        if ch != b'-' && ch != b'0' && ch != b'+' {
            return None;
        }
    }
    Some([b[0], b[1], b[2]])
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Compiled Canonical RegisterTable & Invariant Verifier
// -----------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
const fn reg(
    index: i8,
    tri: [u8; 3],
    code: &str,
    name: &str,
    plane: RegisterPlane,
    group: &str,
    storage_offset_bytes: i16,
    x86_64: &str,
    arm64: &str,
    riscv64: &str,
) -> RegisterSpec {
    RegisterSpec {
        index,
        tribble: tri,
        code: FixedStr::from_str_trunc(code),
        name: FixedStr::from_str_trunc(name),
        plane,
        group: FixedStr::from_str_trunc(group),
        storage_offset_bytes,
        x86_64: FixedStr::from_str_trunc(x86_64),
        arm64: FixedStr::from_str_trunc(arm64),
        riscv64: FixedStr::from_str_trunc(riscv64),
    }
}

impl RegisterTable {
    /// Returns an empty zeroed placeholder populated by `.toml`/`.tablet` readers.
    pub const fn empty_zeroed() -> Self {
        let zero_plane = PlaneSpec {
            plane: RegisterPlane::CenterEquilibrium,
            polarity: 0,
            index_min: 0,
            index_max: 0,
        };
        let zero_reg = RegisterSpec {
            index: 0,
            tribble: *b"000",
            code: FixedStr::empty(),
            name: FixedStr::empty(),
            plane: RegisterPlane::CenterEquilibrium,
            group: FixedStr::empty(),
            storage_offset_bytes: -1,
            x86_64: FixedStr::empty(),
            arm64: FixedStr::empty(),
            riscv64: FixedStr::empty(),
        };
        Self {
            address_min: 0,
            address_max: 0,
            slots_total: 0,
            stored_slots: 0,
            word_bytes: 0,
            regbank_size_bytes: 0,
            planes: [zero_plane; PLANE_COUNT],
            entries: [zero_reg; REGISTER_SLOTS_TOTAL],
        }
    }

    /// Returns the compile-time pinned 27-slot register contract matching
    /// `data/abi/registers.toml` and `data/abi/registers.tablet`.
    pub const fn canonical() -> Self {
        Self {
            address_min: REGISTER_ADDRESS_MIN,
            address_max: REGISTER_ADDRESS_MAX,
            slots_total: REGISTER_SLOTS_TOTAL as u8,
            stored_slots: STORED_SLOTS as u8,
            word_bytes: WORD_BYTES as u8,
            regbank_size_bytes: REGBANK_SIZE_BYTES as u16,
            planes: [
                PlaneSpec {
                    plane: RegisterPlane::CenterEquilibrium,
                    polarity: 0,
                    index_min: 0,
                    index_max: 0,
                },
                PlaneSpec {
                    plane: RegisterPlane::ExecPositive,
                    polarity: 1,
                    index_min: 1,
                    index_max: 13,
                },
                PlaneSpec {
                    plane: RegisterPlane::CsrNegative,
                    polarity: -1,
                    index_min: -8,
                    index_max: -1,
                },
                PlaneSpec {
                    plane: RegisterPlane::ExtReserved,
                    polarity: -1,
                    index_min: -13,
                    index_max: -9,
                },
            ],
            entries: [
                reg(0, *b"000", "Z0", "discard", RegisterPlane::CenterEquilibrium,
                    "zero_sink", -1, "xor/drop", "XZR", "x0"),
                reg(1, *b"00+", "X+1", "head", RegisterPlane::ExecPositive,
                    "nav", 0, "RBX/RIP", "X19", "s1"),
                reg(2, *b"0+-", "X+2", "home", RegisterPlane::ExecPositive,
                    "nav", 8, "RBP", "X29/FP", "s0/fp"),
                reg(3, *b"0+0", "X+3", "spool", RegisterPlane::ExecPositive,
                    "nav", 16, "R12", "X20", "s2"),
                reg(4, *b"0++", "X+4", "it", RegisterPlane::ExecPositive,
                    "value", 24, "RAX", "X0/X21", "a0/s3"),
                reg(5, *b"+--", "X+5", "self", RegisterPlane::ExecPositive,
                    "pronoun", 32, "RDI", "X22", "s4"),
                reg(6, *b"+-0", "X+6", "caller", RegisterPlane::ExecPositive,
                    "pronoun", 40, "RSI", "X23", "s5"),
                reg(7, *b"+-+", "X+7", "other", RegisterPlane::ExecPositive,
                    "pronoun", 48, "RDX", "X24", "s6"),
                reg(8, *b"+0-", "X+8", "state", RegisterPlane::ExecPositive,
                    "state", 56, "RCX", "X25", "s7"),
                reg(9, *b"+00", "X+9", "turn", RegisterPlane::ExecPositive,
                    "state", 64, "R8", "X26", "s8"),
                reg(10, *b"+0+", "X+10", "bound", RegisterPlane::ExecPositive,
                    "state", 72, "R9", "X27", "s9"),
                reg(11, *b"++-", "X+11", "from", RegisterPlane::ExecPositive,
                    "flow", 80, "R10", "X28", "s10"),
                reg(12, *b"++0", "X+12", "into", RegisterPlane::ExecPositive,
                    "flow", 88, "R11", "X9", "s11"),
                reg(13, *b"+++", "X+13", "link", RegisterPlane::ExecPositive,
                    "link", 96, "R13", "X30/LR", "ra/x1"),
                reg(-1, *b"00-", "S-1", "root", RegisterPlane::CsrNegative,
                    "csr", 104, "CR3/ptr", "TTBR0_EL1", "satp"),
                reg(-2, *b"0-+", "S-2", "part", RegisterPlane::CsrNegative,
                    "csr", 112, "GDT/ptr", "VBAR/ptr", "region_base"),
                reg(-3, *b"0-0", "S-3", "trans", RegisterPlane::CsrNegative,
                    "csr", 120, "csr_slot", "csr_slot", "csr_slot"),
                reg(-4, *b"0--", "S-4", "truth", RegisterPlane::CsrNegative,
                    "csr", 128, "RFLAGS/err", "NZCV/ESR", "scause"),
                reg(-5, *b"-++", "S-5", "guard", RegisterPlane::CsrNegative,
                    "csr", 136, "CR0/CR4", "SCTLR_EL1", "mstatus"),
                reg(-6, *b"-+0", "S-6", "clock", RegisterPlane::CsrNegative,
                    "csr", 144, "RDTSC", "CNTVCT_EL0", "rdcycle"),
                reg(-7, *b"-+-", "S-7", "bus", RegisterPlane::CsrNegative,
                    "csr", 152, "hal_ptr", "hal_ptr", "hal_ptr"),
                reg(-8, *b"-0+", "S-8", "cap", RegisterPlane::CsrNegative,
                    "csr", 160, "u64_flags", "u64_flags", "u64_flags"),
                reg(-9, *b"-00", "E-9", "ext1", RegisterPlane::ExtReserved,
                    "ext", 168, "XMM/IRQ", "NEON/IRQ", "RVV/IRQ"),
                reg(-10, *b"-0-", "E-10", "ext2", RegisterPlane::ExtReserved,
                    "ext", 176, "XMM/DMA", "NEON/DMA", "RVV/DMA"),
                reg(-11, *b"--+", "E-11", "ext3", RegisterPlane::ExtReserved,
                    "ext", 184, "XMM/AVX", "NEON/SVE", "RVV"),
                reg(-12, *b"--0", "E-12", "ext4", RegisterPlane::ExtReserved,
                    "ext", 192, "gpu_cap", "gpu_cap", "gpu_cap"),
                reg(-13, *b"---", "E-13", "ext5", RegisterPlane::ExtReserved,
                    "ext", 200, "pwr_csr", "pwr_csr", "pwr_csr"),
            ],
        }
    }

    /// Validates `208`-byte footprint, contiguous offsets, 4 polarity planes,
    /// unique slot names, and exact tribble negation symmetry across all 13 pairs.
    ///
    /// # Errors
    /// Returns [`ScanError::ParityMismatch`] on any ABI or symmetry breach.
    pub fn validate_invariants(&self) -> Result<(), ScanError> {
        if self.address_min != REGISTER_ADDRESS_MIN
            || self.address_max != REGISTER_ADDRESS_MAX
            || self.slots_total as usize != REGISTER_SLOTS_TOTAL
            || self.stored_slots as usize != STORED_SLOTS
            || self.word_bytes as usize != WORD_BYTES
            || self.regbank_size_bytes as usize != REGBANK_SIZE_BYTES
        {
            return Err(ScanError::ParityMismatch);
        }

        for (i, p) in self.planes.iter().enumerate() {
            let pol_ok = p.polarity == p.plane.polarity();
            if p.plane as usize != i || !pol_ok || p.index_min > p.index_max {
                return Err(ScanError::ParityMismatch);
            }
        }

        if self.entries[0].index != 0
            || self.entries[0].tribble != *b"000"
            || self.entries[0].storage_offset_bytes != -1
        {
            return Err(ScanError::ParityMismatch);
        }

        for k in 1i8..=13 {
            let pos = &self.entries[k as usize];
            let neg = &self.entries[(13 + k) as usize];
            if pos.index != k
                || neg.index != -k
                || RegBank::storage_offset_for_index(k) != Some(pos.storage_offset_bytes)
                || RegBank::storage_offset_for_index(-k) != Some(neg.storage_offset_bytes)
                || negate_tribble(pos.tribble) != neg.tribble
                || negate_tribble(neg.tribble) != pos.tribble
            {
                return Err(ScanError::ParityMismatch);
            }
        }

        for i in 0..REGISTER_SLOTS_TOTAL {
            let e = &self.entries[i];
            if e.code.len == 0 || e.name.len == 0 || e.group.len == 0 {
                return Err(ScanError::ParityMismatch);
            }
            for other in self.entries.iter().skip(i + 1) {
                if e.name == other.name || e.code == other.code {
                    return Err(ScanError::ParityMismatch);
                }
            }
        }

        Ok(())
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies `208`-byte `RegBank`, `Z0` sink semantics, and all 27 ABI invariants.
///
/// # Errors
/// Returns a static diagnostic string if struct layout or symmetry fails.
pub fn registers_self_audit() -> Result<(), &'static str> {
    let table = RegisterTable::canonical();
    if table.validate_invariants().is_err() {
        return Err("registers self-audit failed: canonical RegisterTable broken");
    }
    let mut bank = RegBank::zeroed();
    if bank.write(0, 0xCAFE).is_err() || bank.read(0) != Ok(0) {
        return Err("registers self-audit failed: Z0 zero sink retained write");
    }
    if bank.write(4, 42).is_err()
        || bank.read(4) != Ok(42)
        || bank.read(14) != Err(RegError::OutOfBounds(14))
    {
        return Err("registers self-audit failed: slot read/write or bounds failed");
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_registers_sec1_always_pass_canonical_and_regbank_rw() {
        let table = RegisterTable::canonical();
        assert!(table.validate_invariants().is_ok());

        let mut bank = RegBank::zeroed();
        for idx in -13i8..=13 {
            if idx != 0 {
                let val = (idx as i64 as u64).wrapping_mul(0x101);
                bank.write(idx, val).unwrap();
                assert_eq!(bank.read(idx), Ok(val));
            }
        }
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_registers_sec2_never_fail_bounds_and_broken_symmetry() {
        let mut bank = RegBank::zeroed();
        assert_eq!(bank.read(-14), Err(RegError::OutOfBounds(-14)));
        assert_eq!(bank.write(14, 99), Err(RegError::OutOfBounds(14)));

        let mut broken = RegisterTable::canonical();
        broken.entries[14].tribble = *b"+++";
        assert_eq!(broken.validate_invariants(), Err(ScanError::ParityMismatch));
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (208B Sector Fit, Z0 Sink & Tribble Symmetry)
    // -------------------------------------------------------------------------

    #[test]
    fn test_registers_sec3_invariants_layout_and_tribble_mirror() {
        assert_eq!(size_of::<RegBank>(), 208);
        let mut bank = RegBank::zeroed();
        bank.write(0, u64::MAX).unwrap();
        assert_eq!(bank.read(0), Ok(0));

        let table = RegisterTable::canonical();
        for k in 1i8..=13 {
            assert_eq!(
                negate_tribble(table.entries[k as usize].tribble),
                table.entries[(13 + k) as usize].tribble
            );
        }
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_registers_sec4_emergence_self_audit_and_readiness() {
        assert!(registers_self_audit().is_ok());
        assert!(is_registers_ready());
        assert_eq!(registers_status(), "READY");
        assert_eq!(REGISTERS_MODULE_ID, "omnicode.track0.bedrock.registers");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Registers Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the `RegBank` ABI and 27-slot contract pass preflight.
pub fn is_registers_ready() -> bool {
    registers_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 0 register bedrock queries.
pub fn registers_status() -> &'static str {
    if is_registers_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Track 0 Registers Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the Track 0 signed tribble register ABI module.
pub const REGISTERS_MODULE_ID: &str = "omnicode.track0.bedrock.registers";
