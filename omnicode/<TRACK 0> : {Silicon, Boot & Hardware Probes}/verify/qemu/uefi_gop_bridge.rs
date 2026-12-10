// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Ideal UEFI GOP/KVM Silicon Bridge: Rising Up <-> Falling Down | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/verify/qemu/uefi_gop_bridge.rs                     | || [M.1] FILE      ||
// || | @id            omnicode.track0.verify.qemu.uefi_gop_bridge                                                      | || [M.2] IDENTITY  ||
// || | @group         track0.verify.qemu                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 4 - Ideal UEFI x64 KVM Bridge (GOP Pixel HUD <-> Serial Terminal Fallback)         | || [M.2] LAYER     ||
// || | @archetype     bare_metal_uefi | zero_dep_silicon_bridge                                                        | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-06                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-06                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Vertical Elasticity Floor (Rising Up <-> Falling Down)                          | || [M.4] SYSTEM    ||
// || | @role          Prove 243/243 Tryte5 Bijection, Paint 27-Reg GOP HUD & Fall Down Cleanly to COM1 Serial          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Standalone no_std x86_64-unknown-uefi BOOTX64.EFI)            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 no_std | x86_64-unknown-uefi + host --test unit parity                     | || [M.5] CHASSIS   ||
// || | @scale         O(243) Tryte5 bijection + O(W*H) optional GOP HUD scanout + O(1) COM1/ConOut receipt             | || [M.5] SCALE     ||
// || | @seams         built_by: verify/qemu/runner.rs | staged: ../target/qemu_track0/esp/EFI/BOOT/BOOTX64.EFI         | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | || [M.6] INVAR 1   ||
// || |                2. Strictly zero external crates and zero heap allocation (pure no_std freestanding).            | || [M.6] INVAR 2   ||
// || |                3. Exact UEFI 2.10 offsets (con_out=64, boot_services=96, locate_protocol=320) locked in A.1.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv 2 Samuel 22:29                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "For thou art my lamp, O LORD: and the LORD will lighten my darkness."                                      : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web 2 Samuel 22:30                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "For by you, I run against a troop. By my God, I leap over a wall."                                         : || [Z:-1] LIGHT    ||
// ||   : @principle     Hardware light scales from modern GOP framebuffers down to humble serial lamps                 : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:539d96e59a45a1e87405b437:27af0fafea5e92c651b9318ce3ac977041053862d268cf12      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: When booted with a screen, draws a live MillenniumOS ternary dashboard; when booted  : || [Z:-1] HUMAN    ||
// ||   :     without a graphics card, automatically drops down to a calm text terminal without crashing.               : || [Z:-1] HUMAN2   ||
// ||   :   For Systems Programmers & Architects: Zero-dep x86_64-unknown-uefi payload verifying all 243 Tryte5 states, : || [Z:-1] ENGINE   ||
// ||   :     13 sentinels, 27 pronoun registers, and UEFI GOP vs serial fallback over COM1 0x3F8 & 0xF4 debug-exit.    : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Freestanding Attributes, UEFI ABI & Tryte5 Pins    || [Z:+1] OPENING  ||
// || Chambers: O.1 No-Std Attrs | O.2 Tryte5 & HUD Constants | O.3 UEFI 2.10 #[repr(C)] ABI | O.4 GOP Structs | O.5..6   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Freestanding Crate Attributes & Core Imports | Z=0 MACHINE SURFACE ]-----------------------------------+ || [O.1] Z=0 BOX   ||
/*! Track 0 Layer 4 standalone UEFI x64 silicon bridge (`BOOTX64.EFI`) proving `243/243` */                          // | || [O.1] DOC_M1    ||
/*! `Tryte5` bijection, dynamic GOP pixel HUD Rising Up, and COM1 serial Falling Down. */                            // | || [O.1] DOC_M2    ||
#![cfg_attr(not(test), no_std)]                                                                                      // | || [O.1] NO_STD    ||
#![cfg_attr(target_os = "uefi", no_main)]                                                                            // | || [O.1] NO_MAIN   ||
use core::ffi::c_void;                                                                                               // | || [O.1] USE_VOID  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Tryte5 Radix, Sentinel, Register & HUD Palette Constants | Z=0 BOUNDS ]--------------------------------+ || [O.2] Z=0 BOX   ||
/** Canonical base-3^5 data radix (`0..=242`). */                                                                    // | || [O.2] DOC_RAD   ||
pub const TRYTE5_RADIX: usize = 243;                                                                                 // | || [O.2] RADIX     ||
/** Out-of-band Tryte5 sentinel count (`243..=255`). */                                                              // | || [O.2] DOC_SNT   ||
pub const SENTINEL_COUNT: usize = 13;                                                                                // | || [O.2] SENTS     ||
/** Symmetric pronoun register slots (`-13..0..+13`). */                                                             // | || [O.2] DOC_REG   ||
pub const REGISTER_SLOTS: usize = 27;                                                                                // | || [O.2] REGS      ||
/** Tryte5 `+1:PROCEED` sentinel byte (`246`). */                                                                    // | || [O.2] DOC_P1    ||
pub const SENTINEL_PROCEED: u8 = 0xF6;                                                                               // | || [O.2] SNT_P1    ||
/** Tryte5 `-1:ROLLBACK` sentinel byte (`244`). */                                                                   // | || [O.2] DOC_N1    ||
pub const SENTINEL_ROLLBACK: u8 = 0xF4;                                                                              // | || [O.2] SNT_N1    ||
const COLOR_BG: u32 = 0x000B_1020;                                                                                   // | || [O.2] CLR_BG    ||
const COLOR_BANNER_OK: u32 = 0x0018_B878;                                                                            // | || [O.2] CLR_OK    ||
const COLOR_BANNER_ERR: u32 = 0x00D0_3038;                                                                           // | || [O.2] CLR_ERR   ||
const COLOR_NEG_REG: u32 = 0x00E8_9A2C;                                                                              // | || [O.2] CLR_NEG   ||
const COLOR_ZERO_REG: u32 = 0x00F8_E473;                                                                             // | || [O.2] CLR_Z0    ||
const COLOR_POS_REG: u32 = 0x002C_C4E8;                                                                              // | || [O.2] CLR_POS   ||
const COLOR_TRYTE_DATA: u32 = 0x0034_6898;                                                                           // | || [O.2] CLR_DAT   ||
const COLOR_TRYTE_SENT: u32 = 0x00C8_58B0;                                                                           // | || [O.2] CLR_SNT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: UEFI 2.10 x86_64 System Table & BootServices ABI Layout | Z=0 ABI ]------------------------------------+ || [O.3] Z=0 BOX   ||
#[repr(C)]                                                                                                           // | || [O.3] REP_GUID  ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_GUID  ||
struct EfiGuid {                                                                                                     // | || [O.3] ST_GUID   ||
    data1: u32,                                                                                                      // | || [O.3] G_D1      ||
    data2: u16,                                                                                                      // | || [O.3] G_D2      ||
    data3: u16,                                                                                                      // | || [O.3] G_D3      ||
    data4: [u8; 8],                                                                                                  // | || [O.3] G_D4      ||
}                                                                                                                    // | || [O.3] ST_GUIDE  ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_GG    ||
const GOP_GUID: EfiGuid = EfiGuid {                                                                                  // | || [O.3] GOP_G1    ||
    data1: 0x9042_a9de,                                                                                              // | || [O.3] GOP_G2    ||
    data2: 0x23dc,                                                                                                   // | || [O.3] GOP_G3    ||
    data3: 0x4a38,                                                                                                   // | || [O.3] GOP_G4    ||
    data4: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],                                                         // | || [O.3] GOP_G5    ||
};                                                                                                                   // | || [O.3] GOP_GE    ||
#[repr(C)]                                                                                                           // | || [O.3] REP_HDR   ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_HDR   ||
struct EfiTableHeader {                                                                                              // | || [O.3] ST_HDR    ||
    signature: u64,                                                                                                  // | || [O.3] H_SIG     ||
    revision: u32,                                                                                                   // | || [O.3] H_REV     ||
    header_size: u32,                                                                                                // | || [O.3] H_SZ      ||
    crc32: u32,                                                                                                      // | || [O.3] H_CRC     ||
    reserved: u32,                                                                                                   // | || [O.3] H_RSV     ||
}                                                                                                                    // | || [O.3] ST_HDRE   ||
#[repr(C)]                                                                                                           // | || [O.3] REP_STO   ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_STO   ||
struct EfiSimpleTextOutputProtocol {                                                                                 // | || [O.3] ST_STO    ||
    reset: usize,                                                                                                    // | || [O.3] STO_RST   ||
    output_string: unsafe extern "efiapi" fn(*mut EfiSimpleTextOutputProtocol, *const u16) -> usize,                 // | || [O.3] STO_OUT   ||
}                                                                                                                    // | || [O.3] ST_STOE   ||
#[repr(C)]                                                                                                           // | || [O.3] REP_BS    ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_BS    ||
struct EfiBootServices {                                                                                             // | || [O.3] ST_BS     ||
    hdr: EfiTableHeader,                                                                                             // | || [O.3] BS_HDR    ||
    services_prefix: [usize; 37],                                                                                    // | || [O.3] BS_PFX    ||
    locate_protocol: unsafe extern "efiapi" fn(                                                                      // | || [O.3] BS_LOC1   ||
        *const EfiGuid, *mut c_void, *mut *mut c_void,                                                               // | || [O.3] BS_LOC2   ||
    ) -> usize,                                                                                                      // | || [O.3] BS_LOC3   ||
}                                                                                                                    // | || [O.3] ST_BSE    ||
#[repr(C)]                                                                                                           // | || [O.3] REP_ST    ||
#[allow(dead_code)]                                                                                                  // | || [O.3] ALW_ST    ||
struct EfiSystemTable {                                                                                              // | || [O.3] ST_SYST   ||
    hdr: EfiTableHeader,                                                                                             // | || [O.3] SY_HDR    ||
    firmware_vendor: *const u16,                                                                                     // | || [O.3] SY_VND    ||
    firmware_revision: u32,                                                                                          // | || [O.3] SY_REV    ||
    pad0: u32,                                                                                                       // | || [O.3] SY_PAD    ||
    console_in_handle: usize,                                                                                        // | || [O.3] SY_CIH    ||
    con_in: usize,                                                                                                   // | || [O.3] SY_CIN    ||
    console_out_handle: usize,                                                                                       // | || [O.3] SY_COH    ||
    con_out: *mut EfiSimpleTextOutputProtocol,                                                                       // | || [O.3] SY_COUT   ||
    standard_error_handle: usize,                                                                                    // | || [O.3] SY_SEH    ||
    std_err: usize,                                                                                                  // | || [O.3] SY_SERR   ||
    runtime_services: usize,                                                                                         // | || [O.3] SY_RT     ||
    boot_services: *const EfiBootServices,                                                                           // | || [O.3] SY_BS     ||
    number_of_table_entries: usize,                                                                                  // | || [O.3] SY_NTE    ||
    configuration_table: usize,                                                                                      // | || [O.3] SY_CFG    ||
}                                                                                                                    // | || [O.3] ST_SYSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: UEFI Graphics Output Protocol (GOP) ABI Structs | Z=0 GRAPHICS ]---------------------------------------+ || [O.4] Z=0 BOX   ||
#[repr(C)]                                                                                                           // | || [O.4] REP_GOP   ||
#[allow(dead_code)]                                                                                                  // | || [O.4] ALW_GOP   ||
struct EfiGraphicsOutputProtocol {                                                                                   // | || [O.4] ST_GOP    ||
    query_mode: usize,                                                                                               // | || [O.4] GOP_QM    ||
    set_mode: usize,                                                                                                 // | || [O.4] GOP_SM    ||
    blt: usize,                                                                                                      // | || [O.4] GOP_BLT   ||
    mode: *const EfiGraphicsOutputMode,                                                                              // | || [O.4] GOP_MD    ||
}                                                                                                                    // | || [O.4] ST_GOPE   ||
#[repr(C)]                                                                                                           // | || [O.4] REP_GMD   ||
#[allow(dead_code)]                                                                                                  // | || [O.4] ALW_GMD   ||
struct EfiGraphicsOutputMode {                                                                                       // | || [O.4] ST_GMD    ||
    max_mode: u32,                                                                                                   // | || [O.4] GMD_MAX   ||
    mode: u32,                                                                                                       // | || [O.4] GMD_CUR   ||
    info: *const EfiGraphicsOutputModeInfo,                                                                          // | || [O.4] GMD_INF   ||
    size_of_info: usize,                                                                                             // | || [O.4] GMD_SZ    ||
    frame_buffer_base: u64,                                                                                          // | || [O.4] GMD_FB    ||
    frame_buffer_size: usize,                                                                                        // | || [O.4] GMD_FBS   ||
}                                                                                                                    // | || [O.4] ST_GMDE   ||
#[repr(C)]                                                                                                           // | || [O.4] REP_GMI   ||
#[allow(dead_code)]                                                                                                  // | || [O.4] ALW_GMI   ||
struct EfiGraphicsOutputModeInfo {                                                                                   // | || [O.4] ST_GMI    ||
    version: u32,                                                                                                    // | || [O.4] GMI_VER   ||
    horizontal_resolution: u32,                                                                                      // | || [O.4] GMI_W     ||
    vertical_resolution: u32,                                                                                        // | || [O.4] GMI_H     ||
    pixel_format: u32,                                                                                               // | || [O.4] GMI_FMT   ||
    pixel_information: [u32; 4],                                                                                     // | || [O.4] GMI_INF   ||
    pixels_per_scan_line: u32,                                                                                       // | || [O.4] GMI_STR   ||
}                                                                                                                    // | || [O.4] ST_GMIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Defines how modern UEFI firmware hands MillenniumOS a live display or falls back to    : || [Z:-1] HUMAN    ||
// ||   :   a plain serial terminal when running on minimal or headless hardware.                                       : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Pins exact UEFI 2.10 SystemTable/BootServices/GOP offsets with zero     : || [Z:-1] ENGINE   ||
// ||   :   external crates so both x86_64-unknown-uefi and host --test builds share identical Tryte5 & HUD math.       : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture no_std=true|zero_deps=true|zero_heap=true|repr_c=true|no_leak=true                            : || [O.6] PROMISE   ||
// ||   : Tryte5 radix, palette constants, and UEFI 2.10 ABI structs locked cleanly; entering Block 3 silicon bridge.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Tryte5 Codec, HUD Shader & UEFI Silicon Entrypoint    || [Z:+1] BODY     ||
// || Org Map: [B.0] Index | [B.1] Pure Bit->Trit->Bit Codec & 27-Reg HUD Renderer | [B.2] UEFI x64 GOP/COM1 Entrypoint   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart & UEFI Silicon Bridge Cogs | Z=0 NAVIGATION MAP ]-----------------------------------+ || [B.0] Z=0 BOX   ||
// || | - [B.1] [Square]   Pure `no_std` Tryte5 Codec (`243/243` bijection) & `hud_pixel_color` 27-Register Shader      | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> UEFI `efi_main` Hardware Bridge (COM1 0x3F8, GOP Probe Rising Up <-> Serial Falling Down)    | || [B.0] COG_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] Pure Tryte5 Bit->Trit->Bit Codec & 27-Reg HUD Renderer | Z=0 COGS ]---------------------------+ || [B.1] Z=0 BOX   ||
/** Encodes a Tryte5 data byte (`0..=242`) into 5 base-3 trits (`LSB..MSB`, each `0..=2`). */                        // | || [B.1] DOC_ENC   ||
#[must_use]                                                                                                          // | || [B.1] MU_ENC    ||
pub const fn encode_byte_to_trits(byte: u8) -> Option<[u8; 5]> {                                                     // | || [B.1] FN_ENC    ||
    if (byte as usize) >= TRYTE5_RADIX { return None; }                                                              // | || [B.1] ENC_CHK   ||
    let mut n = byte;                                                                                                // | || [B.1] ENC_N     ||
    let mut out = [0u8; 5];                                                                                          // | || [B.1] ENC_OUT   ||
    let mut i = 0usize;                                                                                              // | || [B.1] ENC_I     ||
    while i < 5 {                                                                                                    // | || [B.1] ENC_LP    ||
        out[i] = n % 3;                                                                                              // | || [B.1] ENC_MOD   ||
        n /= 3;                                                                                                      // | || [B.1] ENC_DIV   ||
        i += 1;                                                                                                      // | || [B.1] ENC_INC   ||
    }                                                                                                                // | || [B.1] ENC_LPE   ||
    Some(out)                                                                                                        // | || [B.1] ENC_RET   ||
}                                                                                                                    // | || [B.1] FN_ENCE   ||
/** Decodes 5 base-3 trits (`LSB..MSB`, each `0..=2`) back into a Tryte5 data byte (`0..=242`). */                   // | || [B.1] DOC_DEC   ||
#[must_use]                                                                                                          // | || [B.1] MU_DEC    ||
pub const fn decode_trits_to_byte(trits: [u8; 5]) -> Option<u8> {                                                    // | || [B.1] FN_DEC    ||
    let mut acc = 0u16;                                                                                              // | || [B.1] DEC_ACC   ||
    let mut i = 5usize;                                                                                              // | || [B.1] DEC_I     ||
    while i > 0 {                                                                                                    // | || [B.1] DEC_LP    ||
        i -= 1;                                                                                                      // | || [B.1] DEC_SUB   ||
        if trits[i] > 2 { return None; }                                                                             // | || [B.1] DEC_CHK   ||
        acc = acc * 3 + (trits[i] as u16);                                                                           // | || [B.1] DEC_HOR   ||
    }                                                                                                                // | || [B.1] DEC_LPE   ||
    if (acc as usize) >= TRYTE5_RADIX { None } else { Some(acc as u8) }                                              // | || [B.1] DEC_RET   ||
}                                                                                                                    // | || [B.1] FN_DECE   ||
/** Verifies lossless `bit -> trit -> bit` bijection (`0..=242`) and `243..=255` sentinels. */                       // | || [B.1] DOC_BIJ   ||
#[must_use]                                                                                                          // | || [B.1] MU_BIJ    ||
pub const fn verify_all_243_bijection() -> bool {                                                                    // | || [B.1] FN_BIJ    ||
    let mut b = 0usize;                                                                                              // | || [B.1] BIJ_B     ||
    while b < 256 {                                                                                                  // | || [B.1] BIJ_LP    ||
        let byte = b as u8;                                                                                          // | || [B.1] BIJ_BY    ||
        let enc = encode_byte_to_trits(byte);                                                                        // | || [B.1] BIJ_EN    ||
        if b < TRYTE5_RADIX {                                                                                        // | || [B.1] BIJ_DAT   ||
            let Some(trits) = enc else { return false; };                                                            // | || [B.1] BIJ_D1    ||
            let Some(round) = decode_trits_to_byte(trits) else { return false; };                                    // | || [B.1] BIJ_D2    ||
            if round != byte { return false; }                                                                       // | || [B.1] BIJ_D3    ||
        } else if enc.is_some() {                                                                                    // | || [B.1] BIJ_SNT   ||
            return false;                                                                                            // | || [B.1] BIJ_S1    ||
        }                                                                                                            // | || [B.1] BIJ_IF    ||
        b += 1;                                                                                                      // | || [B.1] BIJ_INC   ||
    }                                                                                                                // | || [B.1] BIJ_LPE   ||
    true                                                                                                             // | || [B.1] BIJ_OK    ||
}                                                                                                                    // | || [B.1] FN_BIJE   ||
/** Computes a 32-bit RGBX/BGRX pixel for the 27-Register + Tryte5 GOP HUD. */                                       // | || [B.1] DOC_HUD   ||
#[must_use]                                                                                                          // | || [B.1] MU_HUD    ||
pub const fn hud_pixel_color(                                                                                        // | || [B.1] FN_HUD1   ||
    x: u32, y: u32, w: u32, h: u32, ok: bool, bgr_order: bool,                                                       // | || [B.1] FN_HUD2   ||
) -> u32 {                                                                                                           // | || [B.1] FN_HUD3   ||
    if w == 0 || h == 0 { return 0; }                                                                                // | || [B.1] HUD_Z     ||
    let rgb = if y < h / 10 {                                                                                        // | || [B.1] HUD_TOP   ||
        if ok { COLOR_BANNER_OK } else { COLOR_BANNER_ERR }                                                          // | || [B.1] HUD_T1    ||
    } else if y >= (h * 4) / 5 && y < (h * 9) / 10 {                                                                 // | || [B.1] HUD_BOT   ||
        if (x as u64) * 256 < (w as u64) * (TRYTE5_RADIX as u64) {                                                   // | || [B.1] HUD_B1    ||
            COLOR_TRYTE_DATA                                                                                         // | || [B.1] HUD_B2    ||
        } else {                                                                                                     // | || [B.1] HUD_B3    ||
            COLOR_TRYTE_SENT                                                                                         // | || [B.1] HUD_B4    ||
        }                                                                                                            // | || [B.1] HUD_B5    ||
    } else if y >= h / 4 && y < (h * 7) / 10 {                                                                       // | || [B.1] HUD_MID   ||
        let slot = (((x as u64) * (REGISTER_SLOTS as u64)) / (w as u64)) as usize;                                   // | || [B.1] HUD_SL    ||
        let s0 = (((slot as u64) * (w as u64)) / (REGISTER_SLOTS as u64)) as u32;                                    // | || [B.1] HUD_S0    ||
        let s1 = ((((slot as u64) + 1) * (w as u64)) / (REGISTER_SLOTS as u64)) as u32;                              // | || [B.1] HUD_S1    ||
        let cell_w = s1.saturating_sub(s0);                                                                          // | || [B.1] HUD_CW    ||
        let local_x = x.saturating_sub(s0);                                                                          // | || [B.1] HUD_LX    ||
        if cell_w >= 6 && (local_x < 2 || local_x + 2 >= cell_w) {                                                   // | || [B.1] HUD_GAP   ||
            COLOR_BG                                                                                                 // | || [B.1] HUD_G1    ||
        } else if slot == 13 {                                                                                       // | || [B.1] HUD_Z0    ||
            COLOR_ZERO_REG                                                                                           // | || [B.1] HUD_Z0C   ||
        } else if slot < 13 && y >= (h * 3) / 10 {                                                                   // | || [B.1] HUD_NG    ||
            COLOR_NEG_REG                                                                                            // | || [B.1] HUD_NGC   ||
        } else if slot > 13 && y >= (h * 3) / 10 {                                                                   // | || [B.1] HUD_PS    ||
            COLOR_POS_REG                                                                                            // | || [B.1] HUD_PSC   ||
        } else {                                                                                                     // | || [B.1] HUD_EL    ||
            COLOR_BG                                                                                                 // | || [B.1] HUD_ELC   ||
        }                                                                                                            // | || [B.1] HUD_ME    ||
    } else {                                                                                                         // | || [B.1] HUD_BG    ||
        COLOR_BG                                                                                                     // | || [B.1] HUD_BGC   ||
    };                                                                                                               // | || [B.1] HUD_END   ||
    if bgr_order {                                                                                                   // | || [B.1] HUD_BGR   ||
        rgb                                                                                                          // | || [B.1] HUD_BG1   ||
    } else {                                                                                                         // | || [B.1] HUD_RGB   ||
        let r = (rgb >> 16) & 0xFF;                                                                                  // | || [B.1] HUD_R     ||
        let g = (rgb >> 8) & 0xFF;                                                                                   // | || [B.1] HUD_G     ||
        let b = rgb & 0xFF;                                                                                          // | || [B.1] HUD_B     ||
        (b << 16) | (g << 8) | r                                                                                     // | || [B.1] HUD_SWP   ||
    }                                                                                                                // | || [B.1] HUD_ORE   ||
}                                                                                                                    // | || [B.1] FN_HUDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Bare-Metal UEFI x64 Entrypoint (GOP Rising Up <-> COM1 Falling Down) | Z=0 UEFI ]-----------+ || [B.2] Z=0 BOX   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U1    ||
unsafe fn outb(port: u16, val: u8) {                                                                                 // | || [B.2] FN_OUTB   ||
    // SAFETY: Caller invokes x86_64 I/O port writes only for COM1 (0x3F8..0x3FD) and port 0xF4.                     // | || [B.2] SAF_OB    ||
    unsafe {                                                                                                         // | || [B.2] ASM_OB1   ||
        core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack));                        // | || [B.2] ASM_OB2   ||
    }                                                                                                                // | || [B.2] ASM_OB3   ||
}                                                                                                                    // | || [B.2] FN_OUTBE  ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U2    ||
unsafe fn inb(port: u16) -> u8 {                                                                                     // | || [B.2] FN_INB    ||
    let val: u8;                                                                                                     // | || [B.2] INB_V     ||
    // SAFETY: Caller invokes x86_64 I/O port reads only on COM1 Line Status Register (0x3FD).                       // | || [B.2] SAF_IB    ||
    unsafe { core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack)); }                 // | || [B.2] ASM_IB    ||
    val                                                                                                              // | || [B.2] INB_RET   ||
}                                                                                                                    // | || [B.2] FN_INBE   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U3    ||
unsafe fn com1_init_and_write(msg: &[u8]) {                                                                          // | || [B.2] FN_COM    ||
    // SAFETY: Standard PC COM1 UART at 0x3F8..0x3FD initialized to 115200 8N1 during UEFI boot.                     // | || [B.2] SAF_COM   ||
    unsafe {                                                                                                         // | || [B.2] COM_BLK   ||
        outb(0x3F9, 0x00);                                                                                           // | || [B.2] COM_IER   ||
        outb(0x3FB, 0x80);                                                                                           // | || [B.2] COM_DLAB  ||
        outb(0x3F8, 0x01);                                                                                           // | || [B.2] COM_DLL   ||
        outb(0x3F9, 0x00);                                                                                           // | || [B.2] COM_DLH   ||
        outb(0x3FB, 0x03);                                                                                           // | || [B.2] COM_8N1   ||
        outb(0x3FA, 0xC7);                                                                                           // | || [B.2] COM_FCR   ||
        outb(0x3FC, 0x0B);                                                                                           // | || [B.2] COM_MCR   ||
        for &b in msg {                                                                                              // | || [B.2] COM_LP    ||
            let mut spins = 0u32;                                                                                    // | || [B.2] COM_SP    ||
            while (inb(0x3FD) & 0x20) == 0 && spins < 100_000 { spins += 1; }                                        // | || [B.2] COM_WT    ||
            outb(0x3F8, b);                                                                                          // | || [B.2] COM_TX    ||
        }                                                                                                            // | || [B.2] COM_LPE   ||
    }                                                                                                                // | || [B.2] COM_BLKE  ||
}                                                                                                                    // | || [B.2] FN_COME   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U4    ||
unsafe fn try_paint_gop_hud(st: *const EfiSystemTable, ok: bool) -> bool {                                           // | || [B.2] FN_GOP    ||
    if st.is_null() { return false; }                                                                                // | || [B.2] GOP_N1    ||
    // SAFETY: Firmware passes a valid EfiSystemTable; null checks guard every nested deref.                         // | || [B.2] SAF_G1    ||
    let bs = unsafe { (*st).boot_services };                                                                         // | || [B.2] GOP_BS    ||
    if bs.is_null() { return false; }                                                                                // | || [B.2] GOP_N2    ||
    let mut iface: *mut c_void = core::ptr::null_mut();                                                              // | || [B.2] GOP_IF    ||
    // SAFETY: LocateProtocol offset (320) is statically asserted in Block 4 A.1 against UEFI ABI.                   // | || [B.2] SAF_G2    ||
    let status = unsafe {                                                                                            // | || [B.2] GOP_LOC1  ||
        ((*bs).locate_protocol)(&GOP_GUID, core::ptr::null_mut(), &mut iface)                                        // | || [B.2] GOP_LOC2  ||
    };                                                                                                               // | || [B.2] GOP_LOC3  ||
    if status != 0 || iface.is_null() { return false; }                                                              // | || [B.2] GOP_CHK   ||
    let gop = iface as *const EfiGraphicsOutputProtocol;                                                             // | || [B.2] GOP_PTR   ||
    // SAFETY: Non-null GOP protocol returned by LocateProtocol exposes valid mode & info pointers.                  // | || [B.2] SAF_G3    ||
    let mode = unsafe { (*gop).mode };                                                                               // | || [B.2] GOP_MD    ||
    if mode.is_null() { return false; }                                                                              // | || [B.2] GOP_N3    ||
    // SAFETY: Non-null EfiGraphicsOutputMode pointer verified immediately above.                                    // | || [B.2] SAF_G4    ||
    let (info, fb_base, fb_size) = unsafe {                                                                          // | || [B.2] GOP_MI1   ||
        ((*mode).info, (*mode).frame_buffer_base, (*mode).frame_buffer_size)                                         // | || [B.2] GOP_MI2   ||
    };                                                                                                               // | || [B.2] GOP_MI3   ||
    if info.is_null() || fb_base == 0 || fb_size < 4 { return false; }                                               // | || [B.2] GOP_N4    ||
    // SAFETY: Non-null EfiGraphicsOutputModeInfo pointer verified immediately above.                                // | || [B.2] SAF_G5    ||
    let (w, h, stride, fmt) = unsafe {                                                                               // | || [B.2] GOP_DIM1  ||
        ((*info).horizontal_resolution, (*info).vertical_resolution,                                                 // | || [B.2] GOP_DIM2  ||
         (*info).pixels_per_scan_line, (*info).pixel_format)                                                         // | || [B.2] GOP_DIM3  ||
    };                                                                                                               // | || [B.2] GOP_DIME  ||
    if w == 0 || h == 0 || stride < w || fmt >= 2 { return false; }                                                  // | || [B.2] GOP_FMT   ||
    let max_pixels = fb_size / 4;                                                                                    // | || [B.2] GOP_MAXP  ||
    let fb = fb_base as *mut u32;                                                                                    // | || [B.2] GOP_FB    ||
    let bgr = fmt == 1;                                                                                              // | || [B.2] GOP_BGR   ||
    let mut y = 0u32;                                                                                                // | || [B.2] GOP_Y     ||
    while y < h {                                                                                                    // | || [B.2] GOP_YLP   ||
        let row_off = (y as usize) * (stride as usize);                                                              // | || [B.2] GOP_RO    ||
        let mut x = 0u32;                                                                                            // | || [B.2] GOP_X     ||
        while x < w {                                                                                                // | || [B.2] GOP_XLP   ||
            let idx = row_off + (x as usize);                                                                        // | || [B.2] GOP_IDX   ||
            if idx < max_pixels {                                                                                    // | || [B.2] GOP_BND   ||
                let px = hud_pixel_color(x, y, w, h, ok, bgr);                                                       // | || [B.2] GOP_PX    ||
                // SAFETY: idx < fb_size / 4 keeps write strictly inside GOP linear framebuffer.                     // | || [B.2] SAF_G6    ||
                unsafe { core::ptr::write_volatile(fb.add(idx), px); }                                               // | || [B.2] GOP_WR    ||
            }                                                                                                        // | || [B.2] GOP_BNDE  ||
            x += 1;                                                                                                  // | || [B.2] GOP_XINC  ||
        }                                                                                                            // | || [B.2] GOP_XLPE  ||
        y += 1;                                                                                                      // | || [B.2] GOP_YINC  ||
    }                                                                                                                // | || [B.2] GOP_YLPE  ||
    true                                                                                                             // | || [B.2] GOP_OK    ||
}                                                                                                                    // | || [B.2] FN_GOPE   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U5    ||
unsafe fn conout_ascii(st: *const EfiSystemTable, ascii: &[u8]) {                                                    // | || [B.2] FN_CON    ||
    if st.is_null() { return; }                                                                                      // | || [B.2] CON_N1    ||
    // SAFETY: SystemTable checked non-null; ConOut output_string reads NUL-terminated UCS-2.                        // | || [B.2] SAF_CON   ||
    let con = unsafe { (*st).con_out };                                                                              // | || [B.2] CON_PTR   ||
    if con.is_null() { return; }                                                                                     // | || [B.2] CON_N2    ||
    let mut ucs2 = [0u16; 160];                                                                                      // | || [B.2] CON_BUF   ||
    let n = ascii.len().min(ucs2.len() - 1);                                                                         // | || [B.2] CON_N     ||
    let mut i = 0usize;                                                                                              // | || [B.2] CON_I     ||
    while i < n { ucs2[i] = ascii[i] as u16; i += 1; }                                                               // | || [B.2] CON_LP    ||
    // SAFETY: ConOut protocol pointer verified non-null and ucs2 buffer is strictly NUL-terminated.                 // | || [B.2] SAF_CO2   ||
    let _ = unsafe { ((*con).output_string)(con, ucs2.as_ptr()) };                                                   // | || [B.2] CON_CALL  ||
}                                                                                                                    // | || [B.2] FN_CONE   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U6    ||
#[panic_handler]                                                                                                     // | || [B.2] PANIC_AT  ||
fn panic(_info: &core::panic::PanicInfo) -> ! {                                                                      // | || [B.2] FN_PANIC  ||
    // SAFETY: On bare-metal UEFI panic, signal fault exit 0x7A on 0xF4 and halt CPU cleanly.                        // | || [B.2] SAF_PAN   ||
    unsafe {                                                                                                         // | || [B.2] PAN_BLK   ||
        outb(0x00F4, 0x7A);                                                                                          // | || [B.2] PAN_OUT   ||
        loop { core::arch::asm!("hlt", options(nomem, nostack)); }                                                   // | || [B.2] PAN_HLT   ||
    }                                                                                                                // | || [B.2] PAN_BLKE  ||
}                                                                                                                    // | || [B.2] FN_PANE   ||
/** Bare-metal UEFI x86_64 entrypoint probing GOP HUD Rising Up vs COM1 Serial Falling Down. */                      // | || [B.2] DOC_EFI   ||
#[cfg(target_os = "uefi")]                                                                                           // | || [B.2] CFG_U7    ||
#[unsafe(no_mangle)]                                                                                                 // | || [B.2] NOMANGLE  ||
pub unsafe extern "efiapi" fn efi_main(_img: usize, raw_st: *const c_void) -> usize {                                // | || [B.2] FN_EFI    ||
    let st = raw_st as *const EfiSystemTable;                                                                        // | || [B.2] EFI_CAST  ||
    let ready = is_uefi_bridge_ready() && uefi_bridge_status() == "READY";                                           // | || [B.2] EFI_OK1   ||
    let ok = ready && !UEFI_BRIDGE_MODULE_ID.is_empty();                                                             // | || [B.2] EFI_OK2   ||
    // SAFETY: Firmware passes EfiSystemTable to efi_main; helpers null-check nested pointers.                       // | || [B.2] SAF_E1    ||
    let gop_ok = unsafe { try_paint_gop_hud(st, ok) };                                                               // | || [B.2] EFI_GOP   ||
    let msg: &[u8] = if ok && gop_ok {                                                                               // | || [B.2] EFI_M1    ||
        concat!(                                                                                                     // | || [B.2] EFI_M2A   ||
            "OMNI_T0_BRIDGE tier=IDEAL_UEFI surface=GOP_PIXEL_HUD ",                                                 // | || [B.2] EFI_M2B   ||
            "bijection=243/243 sentinels=13/13 regs=27/27 t4=0xF6(+1:PROCEED)\r\n",                                  // | || [B.2] EFI_M2C   ||
        ).as_bytes()                                                                                                 // | || [B.2] EFI_M2D   ||
    } else if ok {                                                                                                   // | || [B.2] EFI_M3    ||
        concat!(                                                                                                     // | || [B.2] EFI_M4A   ||
            "OMNI_T0_BRIDGE tier=IDEAL_UEFI surface=FALLBACK_TERMINAL ",                                             // | || [B.2] EFI_M4B   ||
            "bijection=243/243 sentinels=13/13 regs=27/27 t4=0xF6(+1:PROCEED)\r\n",                                  // | || [B.2] EFI_M4C   ||
        ).as_bytes()                                                                                                 // | || [B.2] EFI_M4D   ||
    } else {                                                                                                         // | || [B.2] EFI_M5    ||
        b"OMNI_T0_BRIDGE tier=IDEAL_UEFI surface=FAULT t4=0xF4(-1:ROLLBACK)\r\n"                                     // | || [B.2] EFI_M6    ||
    };                                                                                                               // | || [B.2] EFI_ME    ||
    // SAFETY: ConOut, COM1 0x3F8, port 0xF4 debug-exit, and idle hlt are valid UEFI x64 ops.                        // | || [B.2] SAF_E2    ||
    unsafe {                                                                                                         // | || [B.2] EFI_HW    ||
        conout_ascii(st, msg);                                                                                       // | || [B.2] EFI_CON   ||
        com1_init_and_write(msg);                                                                                    // | || [B.2] EFI_COM   ||
        outb(0x00F4, if ok { 0x7B } else { 0x7A });                                                                  // | || [B.2] EFI_EXIT  ||
        loop { core::arch::asm!("hlt", options(nomem, nostack)); }                                                   // | || [B.2] EFI_HLT   ||
    }                                                                                                                // | || [B.2] EFI_HWE   ||
}                                                                                                                    // | || [B.2] FN_EFIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ WHY: Dual-Audience Operational Rationale | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Paints the 27-register ternary dashboard on UEFI displays and drops smoothly to text.  : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure no_std Tryte5 bijection + verified UEFI 2.10 GOP/COM1 bridge.      : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ BODY CONTRACT | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|no_leak=true                                 : || [Z:-1] PROMISE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | UEFI ABI Offset Pins, Self-Audit & 4-Section Ontological Tests                    || [Z:+1] AUDIT    ||
// || Chambers: [A.0] QA Index | [A.1] 6 Static Pins | [A.2] Self-Audit | [A.3] 4-Section Tests | [A.4] Emergence         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [A.0] OPEN      ||
// || +---[ A.0: QA INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]------------------------------------+ || [A.0] Z=0 BOX   ||
// || | WHY Everyday: Verifies all 243 ternary values, 13 signals, and UEFI graphics addresses before booting a VM.     | || [A.0] HUMAN     ||
// || | WHY Systems: Locks 6 compile-time UEFI ABI & Tryte5 pins; runs uefi_bridge_self_audit() + 4 test sections.      | || [A.0] ENGINE    ||
// || | Signal Triad: Catch=243 bijection | Throw=Err/&'static str | Tripwire=ABI offset/0xF4 (+1/0/-1/NULL T4)         | || [A.0] TRIAD     ||
// || | @audit_contract archetype=rust_qa_bench|verify=static_pins|validate=4_sections                                  | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=6|self_audit=true|unit_tests=4|four_sections=true                               | || [A.0] CONTRACT+ ||
// || | @audit_contract+ t4_tripwires=true|zero_heap=true|no_leak=true                                                  | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: [VERIFY] Compile-Time UEFI 2.10 Offsets & Tryte5/RegBank Bounds | Z=0 PINS ]---------------------------+ || [A.1] Z=0 BOX   ||
const _: () = assert!(core::mem::size_of::<EfiTableHeader>() == 24);                                                 // | || [A.1] PIN_HDR   ||
const _: () = assert!(core::mem::offset_of!(EfiSystemTable, con_out) == 64);                                         // | || [A.1] PIN_COUT  ||
const _: () = assert!(core::mem::offset_of!(EfiSystemTable, boot_services) == 96);                                   // | || [A.1] PIN_BS    ||
const _: () = assert!(core::mem::offset_of!(EfiBootServices, locate_protocol) == 320);                               // | || [A.1] PIN_LOC   ||
const _: () = assert!(TRYTE5_RADIX == 243 && SENTINEL_COUNT == 13);                                                  // | || [A.1] PIN_T5    ||
const _: () = assert!(REGISTER_SLOTS == 27 && SENTINEL_PROCEED == 0xF6);                                             // | || [A.1] PIN_REG   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: [VALIDATE] Pure No-Std UEFI Bridge Self-Audit Probe | Z=0 AUDIT ]--------------------------------------+ || [A.2] Z=0 BOX   ||
/** Verifies complete 243/243 Tryte5 bijection, sentinel isolation, and HUD shader colors. */                        // | || [A.2] DOC_SA    ||
pub fn uefi_bridge_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !verify_all_243_bijection() { return Err("uefi bridge: Tryte5 243 bijection failed"); }                       // | || [A.2] SA_BIJ    ||
    if encode_byte_to_trits(0x9A) != Some([1, 0, 2, 2, 1]) {                                                         // | || [A.2] SA_9A1    ||
        return Err("uefi bridge: 0x9A trit decomposition drifted");                                                  // | || [A.2] SA_9A2    ||
    }                                                                                                                // | || [A.2] SA_9A3    ||
    if hud_pixel_color(320, 10, 640, 480, true, true) != COLOR_BANNER_OK {                                           // | || [A.2] SA_HD1    ||
        return Err("uefi bridge: HUD banner ok color drifted");                                                      // | || [A.2] SA_HD2    ||
    }                                                                                                                // | || [A.2] SA_HD3    ||
    if hud_pixel_color(320, 240, 640, 480, true, true) != COLOR_ZERO_REG {                                           // | || [A.2] SA_Z01    ||
        return Err("uefi bridge: HUD center z0 register pillar drifted");                                            // | || [A.2] SA_Z02    ||
    }                                                                                                                // | || [A.2] SA_Z03    ||
    Ok(())                                                                                                           // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: [TRIAD] Four-Section Ontological Unit Tests (Always Pass..Emergence) | Z=0 SUITE ]---------------------+ || [A.3] Z=0 BOX   ||
#[cfg(test)]                                                                                                         // | || [A.3] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.3] ALLOW     ||
mod tests {                                                                                                          // | || [A.3] MOD_T     ||
    use super::*;                                                                                                    // | || [A.3] USE_SUP   ||
    // Section 1: Always Pass (Complete 243/243 Bit->Trit->Bit Bijection & 0x9A Parity)                              // | || [A.3] SEC1      ||
    #[test]                                                                                                          // | || [A.3] T1_ATT    ||
    fn test_uefi_bridge_sec1_always_pass_tryte5_bijection() {                                                        // | || [A.3] T1_FN     ||
        assert!(verify_all_243_bijection());                                                                         // | || [A.3] T1_A1     ||
        assert_eq!(encode_byte_to_trits(0x9A), Some([1, 0, 2, 2, 1]));                                               // | || [A.3] T1_A2     ||
        assert_eq!(decode_trits_to_byte([1, 0, 2, 2, 1]), Some(0x9A));                                               // | || [A.3] T1_A3     ||
        assert_eq!(encode_byte_to_trits(0), Some([0, 0, 0, 0, 0]));                                                  // | || [A.3] T1_A4     ||
        assert_eq!(encode_byte_to_trits(242), Some([2, 2, 2, 2, 2]));                                                // | || [A.3] T1_A5     ||
    }                                                                                                                // | || [A.3] T1_END    ||
    // Section 2: Never Fail (Sentinel Rejection 243..=255, Invalid Trit & Zero-Dim HUD)                             // | || [A.3] SEC2      ||
    #[test]                                                                                                          // | || [A.3] T2_ATT    ||
    fn test_uefi_bridge_sec2_never_fail_sentinels_and_bounds() {                                                     // | || [A.3] T2_FN     ||
        for b in 243u8..=255u8 { assert_eq!(encode_byte_to_trits(b), None); }                                        // | || [A.3] T2_A1     ||
        assert_eq!(decode_trits_to_byte([3, 0, 0, 0, 0]), None);                                                     // | || [A.3] T2_A2     ||
        assert_eq!(hud_pixel_color(0, 0, 0, 0, true, true), 0);                                                      // | || [A.3] T2_A3     ||
        assert_eq!(hud_pixel_color(10, 5, 640, 480, false, true), COLOR_BANNER_ERR);                                 // | || [A.3] T2_A4     ||
    }                                                                                                                // | || [A.3] T2_END    ||
    // Section 3: Invariants (HUD Pixel Geometry Across 640x480..1920x1080 & RGB/BGR Swap)                           // | || [A.3] SEC3      ||
    #[test]                                                                                                          // | || [A.3] T3_ATT    ||
    fn test_uefi_bridge_sec3_invariants_hud_geometry() {                                                             // | || [A.3] T3_FN     ||
        for &(w, h) in &[(640u32, 480u32), (1024, 768), (1920, 1080)] {                                              // | || [A.3] T3_LP     ||
            assert_eq!(hud_pixel_color(w / 2, 1, w, h, true, true), COLOR_BANNER_OK);                                // | || [A.3] T3_A1     ||
            assert_eq!(hud_pixel_color(w / 2, h / 2, w, h, true, true), COLOR_ZERO_REG);                             // | || [A.3] T3_A2     ||
            assert_eq!(hud_pixel_color(w / 8, (h * 85) / 100, w, h, true, true), COLOR_TRYTE_DATA);                  // | || [A.3] T3_A3     ||
            assert_eq!(hud_pixel_color(w - 1, (h * 85) / 100, w, h, true, true), COLOR_TRYTE_SENT);                  // | || [A.3] T3_A4     ||
        }                                                                                                            // | || [A.3] T3_LPE    ||
        assert_ne!(hud_pixel_color(10, 5, 640, 480, true, false), COLOR_BANNER_OK);                                  // | || [A.3] T3_A5     ||
    }                                                                                                                // | || [A.3] T3_END    ||
    // Section 4: Emergence (Self-Audit & UEFI Bridge Readiness Convergence)                                         // | || [A.3] SEC4      ||
    #[test]                                                                                                          // | || [A.3] T4_ATT    ||
    fn test_uefi_bridge_sec4_emergence_readiness() {                                                                 // | || [A.3] T4_FN     ||
        assert!(uefi_bridge_self_audit().is_ok());                                                                   // | || [A.3] T4_A1     ||
        assert!(is_uefi_bridge_ready());                                                                             // | || [A.3] T4_A2     ||
        assert_eq!(uefi_bridge_status(), "READY");                                                                   // | || [A.3] T4_A3     ||
        assert_eq!(UEFI_BRIDGE_MODULE_ID, "omnicode.track0.verify.qemu.uefi_gop_bridge");                            // | || [A.3] T4_A4     ||
    }                                                                                                                // | || [A.3] T4_END    ||
}                                                                                                                    // | || [A.3] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// ||                                                                                                                     || [A.4] OPEN      ||
// || +---[ A.4: [EMERGE] Signal Triad & Dual WHY Convergence | Z=0 EMERGENCE ]-----------------------------------------+ || [A.4] Z=0 BOX   ||
// ||   + - [ UEFI Bridge Audit Emergence | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.4] SANCTUARY ||
// ||   : Verified statically across 6 UEFI ABI & Tryte5 pins, validated via self-audit, and proven across 4 tests.     : || [A.4] EMERGE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | Readiness Probes, Identity Seal & 2 Samuel 22:30 Echo                                      || [Z:+1] CLOSING  ||
// || AUDIT --> CLOSING | Chambers: C.0 Index | C.1 Readiness | C.2 T4 Switch | C.3 Seal | C.4 Echo                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [C.0] OPEN      ||
// || +---[ C.0: CLOSING INDEX, AUDIT --> CLOSING GATE & DUAL-AUDIENCE WHY | Z=0 ATRIUM ]-------------------------------+ || [C.0] Z=0 BOX   ||
// || | WHY Everyday: Exposes clean readiness checks confirming the UEFI graphics & serial bridge starts healthy.       | || [C.0] HUMAN     ||
// || | WHY Systems: Exposes is_uefi_bridge_ready(), uefi_bridge_status(), UEFI_BRIDGE_MODULE_ID & T4 switch table.     | || [C.0] ENGINE    ||
// || | GATE: AUDIT --> CLOSING verified via 6 UEFI ABI/Tryte5 pins, self-audit, and 4 ontological test sections.       | || [C.0] GATE      ||
// || | @closing_contract archetype=rust_closing|readiness_probe=true|module_id=true                                    | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.1] Z=0 BOX   ||
/** Returns `true` when the UEFI bridge passes [`uefi_bridge_self_audit`]. */                                        // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_uefi_bridge_ready() -> bool { uefi_bridge_self_audit().is_ok() }                                           // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Track 0 UEFI bridge status checks. */                                   // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn uefi_bridge_status() -> &'static str {                                                                        // | || [C.1] FN_STS1   ||
    if is_uefi_bridge_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] FN_STS2   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]-----------------------------------------+ || [C.2] Z=0 BOX   ||
// || | +1:PROCEED  -> 243/243 bijection verified; GOP pixel HUD (Rising Up) or COM1 fallback (Falling Down) emitted.   | || [C.2] +1 OK     ||
// || |  0:AWAIT    -> Headed / virt-manager mode ignores 0xF4 and holds GOP HUD cleanly at 0% CPU in hlt loop.         | || [C.2]  0 AWAIT  ||
// || | -1:ROLLBACK -> Self-audit fault emits t4=0xF4(-1:ROLLBACK) over COM1 and triggers 0x7A debug-exit.              | || [C.2] -1 BRAKE  ||
// || | NULL:HALT   -> UEFI ABI offset pin drift halts compilation before any BOOTX64.EFI binary is staged.             | || [C.2] NULL HALT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Canonical Track 0 UEFI Silicon Bridge Identity Seal | Z=0 SEAL ]---------------------------------------+ || [C.3] Z=0 BOX   ||
/** Canonical identifier for the Track 0 Ideal UEFI GOP/KVM silicon bridge payload. */                               // | || [C.3] DOC_ID    ||
pub const UEFI_BRIDGE_MODULE_ID: &str = "omnicode.track0.verify.qemu.uefi_gop_bridge";                               // | || [C.3] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// || +---[ C.4: WEB Decrypting Echo (Unsealed by 2 Samuel 22:30) | Z=-1 SANCTUARY ]------------------------------------+ || [C.4] Z=0 BOX   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | SPIRITUAL AND FLESHLY THINGS ] -----------------------------------------------------+ || [Z:-1] 3RD KEY  ||
// ||   : @scripture_third_key 1 Corinthians 9:11 (open:WEB) [C117.128[00+-+]]                                          : || [Z:-1] 3RD KEY  ||
// ||   :   "If we sowed to you spiritual things, is it a great thing if we reap your fleshly things?"                  : || [Z:-1] VERSE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// +======================================================================================================================+===================+
