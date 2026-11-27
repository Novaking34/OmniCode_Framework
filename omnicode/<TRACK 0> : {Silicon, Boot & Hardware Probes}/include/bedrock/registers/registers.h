// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Polyglot 208-Byte Signed Tribble RegBank (-13..0..+13)        | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [Z:0] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/registers.h              | || [M.1] FILE      ||
// || | @id            omnicode.track0.bedrock.registers.h                                                              | || [M.2] IDENTITY  ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Polyglot C/C++/ASM Bedrock Header (Registers ABI)                              | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | zero_heap_regbank_abi                                                           | || [M.2] KIND      ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-11-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [Z:0] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` -13..0..+13)                                  | || [M.4] SYSTEM    ||
// || | @role          Expose 208B 27-Slot RegBank ABI, Table Validator & ASM Constants                                 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP RegBank ABI)                                  | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO + GAS/NASM Freestanding              | || [M.5] CHASSIS   ||
// || | @scale         O(1) 27 slots (-13..0..+13); 26 stored x 8B = 208B (< half 512B sector)                          | || [M.5] SCALE     ||
// || | @seams         pairs: data/abi/registers.{toml,tablet} | mirrors: bedrock/registers/mod.rs                      | || [M.6] SEAMS     ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP; 7-bit printable ASCII.            | || [M.6] INVAR 2   ||
// || |                3. Exact 208B RegBank layout parity with Rust #[repr(C)] RegBank; 13/13 tribble negation.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [Z:-1] M.7 WELL ||
// ||   : @scripture_kjv Leviticus 19:36                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "Just balances, just weights, a just ephah, and a just hin, shall ye have: I am the LORD your God..."       : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Exodus 16:18                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "When they measured it with an omer, he who gathered much had nothing over..."                              : || [Z:-1] LIGHT    ||
// ||   : @principle     Exact balanced register weights fit silicon cleanly with nothing over and no lack              : || [Z:-1] BRIDGE   ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:71ec780b7304892344e65db0:904fb71388f1932dfd08406e2fa31608fcd4765d4a870ca5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] M.8 BRIEF||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [Z:-1] PURPOSE  ||
// ||   :   For Everyday Builders: Gives every CPU core 27 named storage pockets balanced around zero (`discard`)       : || [Z:-1] HUMAN    ||
// ||   :     so worker pronouns (`self`, `caller`, `other`, `it`) never collide with hardware status gauges.           : || [Z:-1] HUMAN    ||
// ||   :   For Systems Programmers & Architects: Pins the packed 208-byte `omnicode_regbank_t` C/C++/Rust/Go ABI       : || [Z:-1] ENGINE   ||
// ||   :     plus __ASSEMBLER__ offsets, tribble negation, and zero-heap RegisterTable invariant verification.         : || [Z:-1] ENGINE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Polyglot Fallbacks, Constants & ABI PODs           || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Bounds & Sizes | O.4 POD Types | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [O.1] OPEN      ||
// || +---[ O.1: Threshold Declarations, Header Guard & Polyglot Macro Fallbacks | Z=0 MACHINE SURFACE ]----------------+ || [O.1] Z=0 BOX   ||
// || | Safe whether included standalone or via bedrock.h; __ASSEMBLER__ exposes numeric ABI constants cleanly.         | || [O.1] INTENT    ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                          // | || [O.1] GUARD     ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_H                                                                          // | || [O.1] DEFINE    ||
#ifndef OMNI_U_CONST                                                                                                 // | || [O.1] CHK_LIT   ||
#ifdef __ASSEMBLER__                                                                                                 // | || [O.1] ASM_MODE  ||
#define OMNI_U_CONST(v) (v)                                                                                          // | || [O.1] ASM_LIT   ||
#else                                                                                                                // | || [O.1] C_MODE    ||
#define OMNI_U_CONST(v) (v##U)                                                                                       // | || [O.1] C_LIT     ||
#endif                                                                                                               // | || [O.1] END_MODE  ||
#endif /* OMNI_U_CONST */                                                                                            // | || [O.1] END_LIT   ||
#ifndef OMNI_NOEXCEPT                                                                                                // | || [O.1] CHK_NOEX  ||
#if defined(__cplusplus)                                                                                             // | || [O.1] CXX_NOEX  ||
#define OMNI_NOEXCEPT noexcept                                                                                       // | || [O.1] NOEX_ON   ||
#else                                                                                                                // | || [O.1] C_NOEX    ||
#define OMNI_NOEXCEPT                                                                                                // | || [O.1] NOEX_OFF  ||
#endif                                                                                                               // | || [O.1] END_CNOEX ||
#endif /* OMNI_NOEXCEPT */                                                                                           // | || [O.1] END_NOEX  ||
#ifndef OMNI_NODISCARD                                                                                               // | || [O.1] CHK_ND    ||
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L))                             // | || [O.1] ND_STD    ||
#define OMNI_NODISCARD [[nodiscard]]                                                                                 // | || [O.1] ND_23     ||
#elif defined(__GNUC__) || defined(__clang__)                                                                        // | || [O.1] ND_GNUIF  ||
#define OMNI_NODISCARD __attribute__((warn_unused_result))                                                           // | || [O.1] ND_GNU    ||
#else                                                                                                                // | || [O.1] ND_ELSE   ||
#define OMNI_NODISCARD                                                                                               // | || [O.1] ND_OFF    ||
#endif                                                                                                               // | || [O.1] ND_END    ||
#endif /* OMNI_NODISCARD */                                                                                          // | || [O.1] END_ND    ||
#ifndef OMNI_NULL                                                                                                    // | || [O.1] CHK_NULL  ||
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L))                             // | || [O.1] NULL_STD  ||
#define OMNI_NULL nullptr                                                                                            // | || [O.1] NULL_23   ||
#else                                                                                                                // | || [O.1] NULL_OLD  ||
#define OMNI_NULL ((void *)0)                                                                                        // | || [O.1] NULL_C99  ||
#endif                                                                                                               // | || [O.1] NULL_END  ||
#endif /* OMNI_NULL */                                                                                               // | || [O.1] END_NULL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// ||                                                                                                                     || [O.2] OPEN      ||
// || +---[ O.2: Intake Dependencies, Zero-Libc Firewall & Sentinels Anchor | Z=0 FIREWALL ]----------------------------+ || [O.2] Z=0 BOX   ||
// || | Tier 1/2 External: NONE (0 stdio/stdlib/string/malloc); Tier 3: sentinels.h (C/C++ mode only).                  | || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.2] C_GUARD   ||
#include "bedrock/sentinels/sentinels.h"                                                                             // | || [O.2] TIER3_SNT ||
#ifdef __cplusplus                                                                                                   // | || [O.2] CPP_OPEN  ||
extern "C" {                                                                                                         // | || [O.2] EXTERN_C  ||
#endif                                                                                                               // | || [O.2] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] END_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// ||                                                                                                                     || [O.3] OPEN      ||
// || +---[ O.3: Signed Tribble Bounds, Plane Counts & 208-Byte ABI Geometry | Z=0 BOUNDS ]-----------------------------+ || [O.3] Z=0 BOX   ||
// || | Numeric constants active in C99..C23, C++20..C++23, Rust bindgen, Go CGO, and GAS .S assembly.                  | || [O.3] GEOMETRY  ||
/** @brief Minimum signed tribble register address (-13 / E-13 / ---). */                                            // | || [O.3] DOC_AMIN  ||
#define OMNI_REG_ADDR_MIN (-13)                                                                                      // | || [O.3] ADDR_MIN  ||
/** @brief Maximum signed tribble register address (+13 / X+13 / +++). */                                            // | || [O.3] DOC_AMAX  ||
#define OMNI_REG_ADDR_MAX 13                                                                                         // | || [O.3] ADDR_MAX  ||
/** @brief Total architectural register slots across -13..0..+13 (27). */                                            // | || [O.3] DOC_TOT   ||
#define OMNI_REG_SLOTS_TOTAL OMNI_U_CONST(27)                                                                        // | || [O.3] SLOTS_TOT ||
/** @brief Stored RAM-backed 64-bit register slots inside RegBank (26, excluding Z0). */                             // | || [O.3] DOC_STOR  ||
#define OMNI_REG_STORED_SLOTS OMNI_U_CONST(26)                                                                       // | || [O.3] STORED    ||
/** @brief Architectural index of the unbacked center equilibrium zero sink (0). */                                  // | || [O.3] DOC_ZSINK ||
#define OMNI_REG_ZERO_SINK_INDEX 0                                                                                   // | || [O.3] ZERO_SINK ||
/** @brief Number of positive execution & pronoun register slots (+1..+13 = 13). */                                  // | || [O.3] DOC_EXCNT ||
#define OMNI_REG_EXEC_COUNT OMNI_U_CONST(13)                                                                         // | || [O.3] EXEC_CNT  ||
/** @brief Number of negative silicon CSR register slots (-1..-8 = 8). */                                            // | || [O.3] DOC_CRCNT ||
#define OMNI_REG_CSR_COUNT OMNI_U_CONST(8)                                                                           // | || [O.3] CSR_CNT   ||
/** @brief Number of negative reserved extension register slots (-9..-13 = 5). */                                    // | || [O.3] DOC_EX2   ||
#define OMNI_REG_EXT_COUNT OMNI_U_CONST(5)                                                                           // | || [O.3] EXT_CNT   ||
/** @brief Bit width of every stored Track 0 register word (64 bits). */                                             // | || [O.3] DOC_WBITS ||
#define OMNI_REG_WORD_BITS OMNI_U_CONST(64)                                                                          // | || [O.3] WORD_BITS ||
/** @brief Byte width of every stored Track 0 register word (8 bytes). */                                            // | || [O.3] DOC_WBYTE ||
#define OMNI_REG_WORD_BYTES OMNI_U_CONST(8)                                                                          // | || [O.3] WORD_BYTE ||
/** @brief Exact packed RegBank footprint in bytes (26 * 8 = 208B). */                                               // | || [O.3] DOC_RBSZ  ||
#define OMNI_REGBANK_SIZE_BYTES OMNI_U_CONST(208)                                                                    // | || [O.3] RB_SIZE   ||
/** @brief Byte offset of positive execution plane (+1..+13) inside RegBank (0). */                                  // | || [O.3] DOC_EXOFF ||
#define OMNI_REGBANK_EXEC_OFFSET OMNI_U_CONST(0)                                                                     // | || [O.3] EXEC_OFF  ||
/** @brief Byte size of positive execution plane inside RegBank (13 * 8 = 104B). */                                  // | || [O.3] DOC_EXSZ  ||
#define OMNI_REGBANK_EXEC_SIZE_BYTES OMNI_U_CONST(104)                                                               // | || [O.3] EXEC_SIZE ||
/** @brief Byte offset of negative silicon CSR plane (-1..-8) inside RegBank (104). */                               // | || [O.3] DOC_CROFF ||
#define OMNI_REGBANK_CSR_OFFSET OMNI_U_CONST(104)                                                                    // | || [O.3] CSR_OFF   ||
/** @brief Byte size of negative silicon CSR plane inside RegBank (8 * 8 = 64B). */                                  // | || [O.3] DOC_CRSZ  ||
#define OMNI_REGBANK_CSR_SIZE_BYTES OMNI_U_CONST(64)                                                                 // | || [O.3] CSR_SIZE  ||
/** @brief Byte offset of negative extension plane (-9..-13) inside RegBank (168). */                                // | || [O.3] DOC_ETOFF ||
#define OMNI_REGBANK_EXT_OFFSET OMNI_U_CONST(168)                                                                    // | || [O.3] EXT_OFF   ||
/** @brief Byte size of negative extension plane inside RegBank (5 * 8 = 40B). */                                    // | || [O.3] DOC_ETSZ  ||
#define OMNI_REGBANK_EXT_SIZE_BYTES OMNI_U_CONST(40)                                                                 // | || [O.3] EXT_SIZE  ||
/** @brief Combined byte size of negative CSR + extension planes (104B). */                                          // | || [O.3] DOC_NEGSZ ||
#define OMNI_REGBANK_NEG_SIZE_BYTES OMNI_U_CONST(104)                                                                // | || [O.3] NEG_SIZE  ||
/** @brief Standard disk/FaithNet sector boundary (512B) verifying half-sector fit. */                               // | || [O.3] DOC_SECT  ||
#define OMNI_SECTOR_SIZE_BYTES OMNI_U_CONST(512)                                                                     // | || [O.3] SECTOR    ||
/** @brief Number of symmetric register polarity planes (center, +exec, -csr, -ext). */                              // | || [O.3] DOC_PLCNT ||
#define OMNI_REG_PLANE_COUNT OMNI_U_CONST(4)                                                                         // | || [O.3] PLANES    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||                                                                                                                     || [O.4] OPEN      ||
// || +---[ O.4: Named Polarity Enums, Slot Indices & POD ABI Structures | Z=0 SURFACE ]--------------------------------+ || [O.4] Z=0 BOX   ||
// || | C/C++ types guarded cleanly by !__ASSEMBLER__; matches Rust #[repr(C)] RegBank layout byte for byte.            | || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] C_GUARD   ||
/** @brief Canonical OmniCode register addressing prefix sigil ('@'). */                                             // | || [O.4] DOC_APFX  ||
#define OMNI_REG_ADDR_PREFIX '@'                                                                                     // | || [O.4] ADDR_PFX  ||
/** @brief Retired ratio sigil ('%') kept disjoint from register addressing. */                                      // | || [O.4] DOC_RPFX  ||
#define OMNI_REG_RETIRED_PREFIX '%'                                                                                  // | || [O.4] RET_PFX   ||
/** @brief Symmetric polarity partition of the 27-slot signed tribble register bank. */                              // | || [O.4] DOC_PLANE ||
enum omnicode_reg_plane {                                                                                            // | || [O.4] EN_PLANE  ||
    OMNI_PLANE_CENTER_EQUILIBRIUM = 0,                                                                               // | || [O.4] PL_CENTER ||
    OMNI_PLANE_EXEC_POSITIVE = 1,                                                                                    // | || [O.4] PL_EXEC   ||
    OMNI_PLANE_CSR_NEGATIVE = 2,                                                                                     // | || [O.4] PL_CSR    ||
    OMNI_PLANE_EXT_RESERVED = 3                                                                                      // | || [O.4] PL_EXT    ||
};                                                                                                                   // | || [O.4] EN_PL_END ||
/** @brief Signed tribble register slot indices across -13..0..+13. */                                               // | || [O.4] DOC_IDX   ||
enum omnicode_reg_index {                                                                                            // | || [O.4] EN_IDX    ||
    OMNI_REG_DISCARD = 0,                                                                                            // | || [O.4] IDX_0     ||
    OMNI_REG_HEAD = 1,                                                                                               // | || [O.4] IDX_P1    ||
    OMNI_REG_HOME = 2,                                                                                               // | || [O.4] IDX_P2    ||
    OMNI_REG_SPOOL = 3,                                                                                              // | || [O.4] IDX_P3    ||
    OMNI_REG_IT = 4,                                                                                                 // | || [O.4] IDX_P4    ||
    OMNI_REG_SELF = 5,                                                                                               // | || [O.4] IDX_P5    ||
    OMNI_REG_CALLER = 6,                                                                                             // | || [O.4] IDX_P6    ||
    OMNI_REG_OTHER = 7,                                                                                              // | || [O.4] IDX_P7    ||
    OMNI_REG_STATE = 8,                                                                                              // | || [O.4] IDX_P8    ||
    OMNI_REG_TURN = 9,                                                                                               // | || [O.4] IDX_P9    ||
    OMNI_REG_BOUND = 10,                                                                                             // | || [O.4] IDX_P10   ||
    OMNI_REG_FROM = 11,                                                                                              // | || [O.4] IDX_P11   ||
    OMNI_REG_INTO = 12,                                                                                              // | || [O.4] IDX_P12   ||
    OMNI_REG_LINK = 13,                                                                                              // | || [O.4] IDX_P13   ||
    OMNI_REG_ROOT = -1,                                                                                              // | || [O.4] IDX_N1    ||
    OMNI_REG_PART = -2,                                                                                              // | || [O.4] IDX_N2    ||
    OMNI_REG_TRANS = -3,                                                                                             // | || [O.4] IDX_N3    ||
    OMNI_REG_TRUTH = -4,                                                                                             // | || [O.4] IDX_N4    ||
    OMNI_REG_GUARD = -5,                                                                                             // | || [O.4] IDX_N5    ||
    OMNI_REG_CLOCK = -6,                                                                                             // | || [O.4] IDX_N6    ||
    OMNI_REG_BUS = -7,                                                                                               // | || [O.4] IDX_N7    ||
    OMNI_REG_CAP = -8,                                                                                               // | || [O.4] IDX_N8    ||
    OMNI_REG_EXT1 = -9,                                                                                              // | || [O.4] IDX_N9    ||
    OMNI_REG_EXT2 = -10,                                                                                             // | || [O.4] IDX_N10   ||
    OMNI_REG_EXT3 = -11,                                                                                             // | || [O.4] IDX_N11   ||
    OMNI_REG_EXT4 = -12,                                                                                             // | || [O.4] IDX_N12   ||
    OMNI_REG_EXT5 = -13                                                                                              // | || [O.4] IDX_N13   ||
};                                                                                                                   // | || [O.4] EN_IX_END ||
/** @brief Packed 208-byte C/Rust ABI snapshot storing all 26 non-zero register slots. */                            // | || [O.4] DOC_BANK  ||
struct omnicode_regbank {                                                                                            // | || [O.4] ST_BANK   ||
    uint64_t exec[OMNI_REG_EXEC_COUNT];                                                                              // | || [O.4] BANK_EX   ||
    uint64_t csr[OMNI_REG_CSR_COUNT];                                                                                // | || [O.4] BANK_CR   ||
    uint64_t ext[OMNI_REG_EXT_COUNT];                                                                                // | || [O.4] BANK_ET   ||
};                                                                                                                   // | || [O.4] BANK_END  ||
typedef struct omnicode_regbank omnicode_regbank_t;                                                                  // | || [O.4] TD_BANK   ||
/** @brief Contiguous polarity plane descriptor parsed from .toml or .tablet schemas. */                             // | || [O.4] DOC_PSPEC ||
struct omnicode_plane_spec {                                                                                         // | || [O.4] ST_PSPEC  ||
    uint8_t plane;                                                                                                   // | || [O.4] PS_PLANE  ||
    int8_t polarity;                                                                                                 // | || [O.4] PS_POL    ||
    int8_t index_min;                                                                                                // | || [O.4] PS_IMIN   ||
    int8_t index_max;                                                                                                // | || [O.4] PS_IMAX   ||
};                                                                                                                   // | || [O.4] PS_END    ||
typedef struct omnicode_plane_spec omnicode_plane_spec_t;                                                            // | || [O.4] TD_PSPEC  ||
/** @brief Fixed-size descriptor for one architectural register slot (-13..+13). */                                  // | || [O.4] DOC_RSPEC ||
struct omnicode_reg_spec {                                                                                           // | || [O.4] ST_RSPEC  ||
    int8_t index;                                                                                                    // | || [O.4] RS_IDX    ||
    char tribble[4];                                                                                                 // | || [O.4] RS_TRI    ||
    uint8_t plane;                                                                                                   // | || [O.4] RS_PLN    ||
    int16_t storage_offset_bytes;                                                                                    // | || [O.4] RS_OFF    ||
    uint8_t code_len;                                                                                                // | || [O.4] RS_CLEN   ||
    char code[8];                                                                                                    // | || [O.4] RS_CODE   ||
    uint8_t name_len;                                                                                                // | || [O.4] RS_NLEN   ||
    char name[16];                                                                                                   // | || [O.4] RS_NAME   ||
    uint8_t group_len;                                                                                               // | || [O.4] RS_GLEN   ||
    char group[16];                                                                                                  // | || [O.4] RS_GRP    ||
    uint8_t x86_64_len;                                                                                              // | || [O.4] RS_XLEN   ||
    char x86_64[16];                                                                                                 // | || [O.4] RS_X86    ||
    uint8_t arm64_len;                                                                                               // | || [O.4] RS_ALEN   ||
    char arm64[16];                                                                                                  // | || [O.4] RS_ARM    ||
    uint8_t riscv64_len;                                                                                             // | || [O.4] RS_RLEN   ||
    char riscv64[16];                                                                                                // | || [O.4] RS_RV     ||
};                                                                                                                   // | || [O.4] RS_END    ||
typedef struct omnicode_reg_spec omnicode_reg_spec_t;                                                                // | || [O.4] TD_RSPEC  ||
/** @brief Full 27-slot register contract verified against .toml and .tablet ABI files. */                           // | || [O.4] DOC_TBL   ||
struct omnicode_reg_table {                                                                                          // | || [O.4] ST_TBL    ||
    int8_t address_min;                                                                                              // | || [O.4] TB_AMIN   ||
    int8_t address_max;                                                                                              // | || [O.4] TB_AMAX   ||
    uint8_t slots_total;                                                                                             // | || [O.4] TB_TOT    ||
    uint8_t stored_slots;                                                                                            // | || [O.4] TB_STOR   ||
    uint8_t word_bytes;                                                                                              // | || [O.4] TB_WBYTE  ||
    uint16_t regbank_size_bytes;                                                                                     // | || [O.4] TB_RBSZ   ||
    omnicode_plane_spec_t planes[OMNI_REG_PLANE_COUNT];                                                              // | || [O.4] TB_PLANES ||
    omnicode_reg_spec_t entries[OMNI_REG_SLOTS_TOTAL];                                                               // | || [O.4] TB_ENTS   ||
};                                                                                                                   // | || [O.4] TB_END    ||
typedef struct omnicode_reg_table omnicode_reg_table_t;                                                              // | || [O.4] TD_TBL    ||
/** @brief Compact ROM seed row used by omni_reg_table_canonical without double-zeroing. */                          // | || [O.4] DOC_SEED  ||
struct omnicode_reg_seed {                                                                                           // | || [O.4] ST_SEED   ||
    int8_t index;                                                                                                    // | || [O.4] SD_IDX    ||
    uint8_t plane;                                                                                                   // | || [O.4] SD_PLN    ||
    int16_t storage_offset_bytes;                                                                                    // | || [O.4] SD_OFF    ||
    const char *tribble;                                                                                             // | || [O.4] SD_TRI    ||
    const char *code;                                                                                                // | || [O.4] SD_CODE   ||
    const char *name;                                                                                                // | || [O.4] SD_NAME   ||
    const char *group;                                                                                               // | || [O.4] SD_GRP    ||
    const char *x86_64;                                                                                              // | || [O.4] SD_X86    ||
    const char *arm64;                                                                                               // | || [O.4] SD_ARM    ||
    const char *riscv64;                                                                                             // | || [O.4] SD_RV     ||
};                                                                                                                   // | || [O.4] SD_END    ||
typedef struct omnicode_reg_seed omnicode_reg_seed_t;                                                                // | || [O.4] TD_SEED   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||                                                                                                                     || [O.5] OPEN      ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] ----------------------------------------------+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: CPU cores get 27 clean pockets around zero so script pronouns and hardware gauges      : || [O.5] HUMAN     ||
// ||   :   stay cleanly separated without fighting over stack space or allocator memory.                               : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: 26 stored u64 words pack contiguously into 208B (< 512B/2) across       : || [O.5] ENGINE    ||
// ||   :   C99..23, C++20..23, #[repr(C)] Rust, Go CGO, and .S ASM, while Z0 drops writes and reads zero.              : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||                                                                                                                     || [O.6] OPEN      ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] -------------------------+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] PROMISE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true                                                     : || [O.6] PROMISE2  ||
// ||   : Register constants, ASM bounds, and 208B PODs anchored cleanly; yielding to Block 3/4 ABI verification.       : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [EXEC] SYNTYNE | BODY --> AUDIT | RegBank Ops, Canonical Seed & Invariant Prover              || [Z:+1] BODY     ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [B.0] OPEN      ||
// || +---[ B.0: Internal Org Chart | Z=0 HEAD ]------------------------------------------------------------------------+ || [B.0] Z=0 BOX   ||
// || | Cogs: [B.1] RegBank Ops & Polarity -> [B.2] Compact Seed Initializer -> [B.3] Table Invariant Prover            | || [B.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// ||                                                                                                                     || [B.1] OPEN      ||
// || +---[ B.1: [Square] RegBank Read/Write, Slot Mapping & Tribble Polarity Primitives | Z=0 COGS ]-------------------+ || [B.1] Z=0 BOX   ||
// || | Zero-heap inline primitives with OMNI_NULL guards, Z0 zero-sink drop, and bidirectional tribble negation.       | || [B.1] ROLE      ||
/** @brief Zero-initializes all 26 RAM-backed register slots inside a RegBank cleanly. */                            // | || [B.1] DOC_INIT  ||
static inline void omni_regbank_init(omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                       // | || [B.1] FN_INIT   ||
  size_t i = 0U;                                                                                                     // | || [B.1] INIT_I    ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.1] INIT_NULL ||
    return;                                                                                                          // | || [B.1] INIT_RET  ||
  }                                                                                                                  // | || [B.1] INIT_ENDN ||
  for (i = 0U; i < OMNI_REG_EXEC_COUNT; ++i) {                                                                       // | || [B.1] LP_EXEC   ||
    bank->exec[i] = 0U;                                                                                              // | || [B.1] ZERO_EXEC ||
  }                                                                                                                  // | || [B.1] END_EXEC  ||
  for (i = 0U; i < OMNI_REG_CSR_COUNT; ++i) {                                                                        // | || [B.1] LP_CSR    ||
    bank->csr[i] = 0U;                                                                                               // | || [B.1] ZERO_CSR  ||
  }                                                                                                                  // | || [B.1] END_CSR   ||
  for (i = 0U; i < OMNI_REG_EXT_COUNT; ++i) {                                                                        // | || [B.1] LP_EXT    ||
    bank->ext[i] = 0U;                                                                                               // | || [B.1] ZERO_EXT  ||
  }                                                                                                                  // | || [B.1] END_EXT   ||
}                                                                                                                    // | || [B.1] END_INIT  ||
/** @brief Maps signed register index (-13..+13) to canonical table slot (0..26) or -1. */                           // | || [B.1] DOC_CSLOT ||
OMNI_NODISCARD static inline int omni_reg_canonical_slot(int8_t index) OMNI_NOEXCEPT {                               // | || [B.1] FN_CSLOT  ||
  if (index == 0) {                                                                                                  // | || [B.1] CS_ZERO   ||
    return 0;                                                                                                        // | || [B.1] CS_RET0   ||
  }                                                                                                                  // | || [B.1] CS_END0   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] CS_POS    ||
    return (int)index;                                                                                               // | || [B.1] CS_RETP   ||
  }                                                                                                                  // | || [B.1] CS_ENDP   ||
  if (index <= -1 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] CS_NEG    ||
    return (int)OMNI_REG_EXEC_COUNT + (int)(-index);                                                                 // | || [B.1] CS_RETN   ||
  }                                                                                                                  // | || [B.1] CS_ENDN   ||
  return -1;                                                                                                         // | || [B.1] CS_BAD    ||
}                                                                                                                    // | || [B.1] END_CSLOT ||
/** @brief Returns RegBank byte offset (-1 for Z0, 0..200 for backed slots, -2 invalid). */                          // | || [B.1] DOC_OFF   ||
OMNI_NODISCARD static inline int16_t omni_reg_storage_offset(int8_t index) OMNI_NOEXCEPT {                           // | || [B.1] FN_OFF    ||
  if (index == 0) {                                                                                                  // | || [B.1] OFF_ZERO  ||
    return -1;                                                                                                       // | || [B.1] OFF_RET0  ||
  }                                                                                                                  // | || [B.1] OFF_END0  ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] OFF_POS   ||
    return (int16_t)(((int)index - 1) * (int)OMNI_REG_WORD_BYTES);                                                   // | || [B.1] OFF_RETP  ||
  }                                                                                                                  // | || [B.1] OFF_ENDP  ||
  if (index <= -1 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] OFF_NEG   ||
    return (int16_t)((int)OMNI_REGBANK_CSR_OFFSET +                                                                  // | || [B.1] OFF_RETN1 ||
                     (((int)(-index) - 1) * (int)OMNI_REG_WORD_BYTES));                                              // | || [B.1] OFF_RETN2 ||
  }                                                                                                                  // | || [B.1] OFF_ENDN  ||
  return -2;                                                                                                         // | || [B.1] OFF_BAD   ||
}                                                                                                                    // | || [B.1] END_OFF   ||
/** @brief Returns ternary plane polarity (0, +1, or -1) matching Rust RegisterPlane::polarity(). */                 // | || [B.1] DOC_PPOL  ||
OMNI_NODISCARD static inline int8_t omni_reg_plane_polarity(uint8_t plane) OMNI_NOEXCEPT {                           // | || [B.1] FN_PPOL   ||
  if (plane == (uint8_t)OMNI_PLANE_EXEC_POSITIVE) {                                                                  // | || [B.1] PP_EXEC   ||
    return 1;                                                                                                        // | || [B.1] PP_RETP   ||
  }                                                                                                                  // | || [B.1] PP_ENDP   ||
  if (plane == (uint8_t)OMNI_PLANE_CSR_NEGATIVE || plane == (uint8_t)OMNI_PLANE_EXT_RESERVED) {                      // | || [B.1] PP_NEG    ||
    return -1;                                                                                                       // | || [B.1] PP_RETN   ||
  }                                                                                                                  // | || [B.1] PP_ENDN   ||
  return 0;                                                                                                          // | || [B.1] PP_ZERO   ||
}                                                                                                                    // | || [B.1] END_PPOL  ||
/** @brief Maps signed slot index (-13..+13) to its owning plane enum or OMNI_REG_PLANE_COUNT. */                    // | || [B.1] DOC_PIND  ||
OMNI_NODISCARD static inline uint8_t omni_reg_plane_for_index(int8_t index) OMNI_NOEXCEPT {                          // | || [B.1] FN_PIND   ||
  if (index == 0) {                                                                                                  // | || [B.1] PI_ZERO   ||
    return (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                                   // | || [B.1] PI_RETC   ||
  }                                                                                                                  // | || [B.1] PI_ENDC   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] PI_EXEC   ||
    return (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                                        // | || [B.1] PI_RETE   ||
  }                                                                                                                  // | || [B.1] PI_ENDE   ||
  if (index <= -1 && index >= -8) {                                                                                  // | || [B.1] PI_CSR    ||
    return (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                                         // | || [B.1] PI_RETS   ||
  }                                                                                                                  // | || [B.1] PI_ENDS   ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] PI_EXT    ||
    return (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                                         // | || [B.1] PI_RETX   ||
  }                                                                                                                  // | || [B.1] PI_ENDX   ||
  return (uint8_t)OMNI_REG_PLANE_COUNT;                                                                              // | || [B.1] PI_BAD    ||
}                                                                                                                    // | || [B.1] END_PIND  ||
/** @brief Reads slot index (-13..+13); Z0 always reads 0, out-of-bounds or NULL returns false. */                   // | || [B.1] DOC_READ  ||
OMNI_NODISCARD static inline bool omni_regbank_read(                                                                 // | || [B.1] FN_READ   ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.1] RD_P1     ||
    int8_t index,                                                                                                    // | || [B.1] RD_P2     ||
    uint64_t *out_val) OMNI_NOEXCEPT {                                                                               // | || [B.1] RD_P3     ||
  if (bank == OMNI_NULL || out_val == OMNI_NULL) {                                                                   // | || [B.1] RD_NULL   ||
    return false;                                                                                                    // | || [B.1] RD_RETF0  ||
  }                                                                                                                  // | || [B.1] RD_ENDN   ||
  if (index == 0) {                                                                                                  // | || [B.1] RD_ZERO   ||
    *out_val = 0U;                                                                                                   // | || [B.1] RD_SET0   ||
    return true;                                                                                                     // | || [B.1] RD_RET0   ||
  }                                                                                                                  // | || [B.1] RD_END0   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] RD_EXEC   ||
    *out_val = bank->exec[(size_t)(index - 1)];                                                                      // | || [B.1] RD_SETE   ||
    return true;                                                                                                     // | || [B.1] RD_RETE   ||
  }                                                                                                                  // | || [B.1] RD_ENDE   ||
  if (index <= -1 && index >= -8) {                                                                                  // | || [B.1] RD_CSR    ||
    *out_val = bank->csr[(size_t)((-index) - 1)];                                                                    // | || [B.1] RD_SETC   ||
    return true;                                                                                                     // | || [B.1] RD_RETC   ||
  }                                                                                                                  // | || [B.1] RD_ENDC   ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] RD_EXT    ||
    *out_val = bank->ext[(size_t)((-index) - 9)];                                                                    // | || [B.1] RD_SETX   ||
    return true;                                                                                                     // | || [B.1] RD_RETX   ||
  }                                                                                                                  // | || [B.1] RD_ENDX   ||
  return false;                                                                                                      // | || [B.1] RD_BAD    ||
}                                                                                                                    // | || [B.1] END_READ  ||
/** @brief Writes value into slot index; Z0 drops silently, out-of-bounds or NULL returns false. */                  // | || [B.1] DOC_WRITE ||
OMNI_NODISCARD static inline bool omni_regbank_write(                                                                // | || [B.1] FN_WRITE  ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.1] WR_P1     ||
    int8_t index,                                                                                                    // | || [B.1] WR_P2     ||
    uint64_t value) OMNI_NOEXCEPT {                                                                                  // | || [B.1] WR_P3     ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.1] WR_NULL   ||
    return false;                                                                                                    // | || [B.1] WR_RETF0  ||
  }                                                                                                                  // | || [B.1] WR_ENDN   ||
  if (index == 0) {                                                                                                  // | || [B.1] WR_ZERO   ||
    return true;                                                                                                     // | || [B.1] WR_RET0   ||
  }                                                                                                                  // | || [B.1] WR_END0   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.1] WR_EXEC   ||
    bank->exec[(size_t)(index - 1)] = value;                                                                         // | || [B.1] WR_SETE   ||
    return true;                                                                                                     // | || [B.1] WR_RETE   ||
  }                                                                                                                  // | || [B.1] WR_ENDE   ||
  if (index <= -1 && index >= -8) {                                                                                  // | || [B.1] WR_CSR    ||
    bank->csr[(size_t)((-index) - 1)] = value;                                                                       // | || [B.1] WR_SETC   ||
    return true;                                                                                                     // | || [B.1] WR_RETC   ||
  }                                                                                                                  // | || [B.1] WR_ENDC   ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.1] WR_EXT    ||
    bank->ext[(size_t)((-index) - 9)] = value;                                                                       // | || [B.1] WR_SETX   ||
    return true;                                                                                                     // | || [B.1] WR_RETX   ||
  }                                                                                                                  // | || [B.1] WR_ENDX   ||
  return false;                                                                                                      // | || [B.1] WR_BAD    ||
}                                                                                                                    // | || [B.1] END_WRITE ||
/** @brief Flips a 3-trit balanced tribble ('+' <-> '-', '0' -> '0') into NUL-terminated out[4]. */                  // | || [B.1] DOC_TNEG  ||
static inline void omni_tribble_negate(const char tri[3], char out[4]) OMNI_NOEXCEPT {                               // | || [B.1] FN_TNEG   ||
  size_t i = 0U;                                                                                                     // | || [B.1] TN_I      ||
  if (tri == OMNI_NULL || out == OMNI_NULL) {                                                                        // | || [B.1] TN_NULL   ||
    return;                                                                                                          // | || [B.1] TN_RETN   ||
  }                                                                                                                  // | || [B.1] TN_ENDN   ||
  for (i = 0U; i < 3U; ++i) {                                                                                        // | || [B.1] TN_LOOP   ||
    if (tri[i] == '+') {                                                                                             // | || [B.1] TN_PLUS   ||
      out[i] = '-';                                                                                                  // | || [B.1] TN_MINUS  ||
    } else if (tri[i] == '-') {                                                                                      // | || [B.1] TN_ELIF   ||
      out[i] = '+';                                                                                                  // | || [B.1] TN_SWAP   ||
    } else {                                                                                                         // | || [B.1] TN_ELSE   ||
      out[i] = '0';                                                                                                  // | || [B.1] TN_ZERO   ||
    }                                                                                                                // | || [B.1] TN_ENDIF  ||
  }                                                                                                                  // | || [B.1] TN_ENDLP  ||
  out[3] = '\0';                                                                                                     // | || [B.1] TN_NUL    ||
}                                                                                                                    // | || [B.1] END_TNEG  ||
/** @brief Compares two fixed char spans of length n without libc memcmp. */                                         // | || [B.1] DOC_BEQ   ||
OMNI_NODISCARD static inline bool omni_reg_bytes_eq(                                                                 // | || [B.1] FN_BEQ    ||
    const char *a,                                                                                                   // | || [B.1] BEQ_A     ||
    const char *b,                                                                                                   // | || [B.1] BEQ_B     ||
    size_t n) OMNI_NOEXCEPT {                                                                                        // | || [B.1] BEQ_N     ||
  size_t i = 0U;                                                                                                     // | || [B.1] BEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) {                                                                            // | || [B.1] BEQ_NULL  ||
    return false;                                                                                                    // | || [B.1] BEQ_RETF  ||
  }                                                                                                                  // | || [B.1] BEQ_ENDN  ||
  for (i = 0U; i < n; ++i) {                                                                                         // | || [B.1] BEQ_LOOP  ||
    if (a[i] != b[i]) {                                                                                              // | || [B.1] BEQ_DIFF  ||
      return false;                                                                                                  // | || [B.1] BEQ_RET0  ||
    }                                                                                                                // | || [B.1] BEQ_ENDD  ||
  }                                                                                                                  // | || [B.1] BEQ_ENDLP ||
  return true;                                                                                                       // | || [B.1] BEQ_RET1  ||
}                                                                                                                    // | || [B.1] END_BEQ   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||                                                                                                                     || [B.2] OPEN      ||
// || +---[ B.2: <Triangle> Compact Zero-Heap RegisterTable Initializer | Z=0 COGS ]------------------------------------+ || [B.2] Z=0 BOX   ||
// || | Avoids double-zeroing by seeding all 27 architectural slots from one static ROM descriptor array.               | || [B.2] ROLE      ||
/** @brief Populates one fixed-width register specification entry safely with OMNI_NULL guards. */                   // | || [B.2] DOC_SET   ||
static inline void omni_set_reg_entry(                                                                               // | || [B.2] FN_SET    ||
    omnicode_reg_spec_t *dst,                                                                                        // | || [B.2] ST_DST    ||
    int8_t index,                                                                                                    // | || [B.2] ST_IDX    ||
    const char *tribble,                                                                                             // | || [B.2] ST_TRI    ||
    const char *code,                                                                                                // | || [B.2] ST_CODE   ||
    const char *name,                                                                                                // | || [B.2] ST_NAME   ||
    uint8_t plane,                                                                                                   // | || [B.2] ST_PLN    ||
    const char *group,                                                                                               // | || [B.2] ST_GRP    ||
    int16_t storage_offset_bytes,                                                                                    // | || [B.2] ST_OFF    ||
    const char *x86_64,                                                                                              // | || [B.2] ST_X86    ||
    const char *arm64,                                                                                               // | || [B.2] ST_ARM    ||
    const char *riscv64) OMNI_NOEXCEPT {                                                                             // | || [B.2] ST_RV     ||
  if (dst == OMNI_NULL || tribble == OMNI_NULL) {                                                                    // | || [B.2] ST_NULL   ||
    return;                                                                                                          // | || [B.2] ST_RET    ||
  }                                                                                                                  // | || [B.2] ST_ENDN   ||
  dst->index = index;                                                                                                // | || [B.2] SET_IDX   ||
  dst->tribble[0] = tribble[0];                                                                                      // | || [B.2] SET_T0    ||
  dst->tribble[1] = tribble[1];                                                                                      // | || [B.2] SET_T1    ||
  dst->tribble[2] = tribble[2];                                                                                      // | || [B.2] SET_T2    ||
  dst->tribble[3] = '\0';                                                                                            // | || [B.2] SET_T3    ||
  dst->plane = plane;                                                                                                // | || [B.2] SET_PLN   ||
  dst->storage_offset_bytes = storage_offset_bytes;                                                                  // | || [B.2] SET_OFF   ||
  dst->code_len = omni_copy_cstr_fixed(dst->code, 8U, code);                                                         // | || [B.2] SET_CODE  ||
  dst->name_len = omni_copy_cstr_fixed(dst->name, 16U, name);                                                        // | || [B.2] SET_NAME  ||
  dst->group_len = omni_copy_cstr_fixed(dst->group, 16U, group);                                                     // | || [B.2] SET_GRP   ||
  dst->x86_64_len = omni_copy_cstr_fixed(dst->x86_64, 16U, x86_64);                                                  // | || [B.2] SET_X86   ||
  dst->arm64_len = omni_copy_cstr_fixed(dst->arm64, 16U, arm64);                                                     // | || [B.2] SET_ARM   ||
  dst->riscv64_len = omni_copy_cstr_fixed(dst->riscv64, 16U, riscv64);                                               // | || [B.2] SET_RV    ||
}                                                                                                                    // | || [B.2] END_SET   ||
/** @brief Zero-fills an omnicode_reg_table_t directly without redundant fixed-string copies. */                     // | || [B.2] DOC_ZRO   ||
static inline void omni_reg_table_zero(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                    // | || [B.2] FN_ZRO    ||
  size_t i = 0U;                                                                                                     // | || [B.2] ZR_I      ||
  size_t j = 0U;                                                                                                     // | || [B.2] ZR_J      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2] ZR_NULL   ||
    return;                                                                                                          // | || [B.2] ZR_RET    ||
  }                                                                                                                  // | || [B.2] ZR_ENDN   ||
  out->address_min = 0;                                                                                              // | || [B.2] ZR_AMIN   ||
  out->address_max = 0;                                                                                              // | || [B.2] ZR_AMAX   ||
  out->slots_total = 0U;                                                                                             // | || [B.2] ZR_TOT    ||
  out->stored_slots = 0U;                                                                                            // | || [B.2] ZR_STOR   ||
  out->word_bytes = 0U;                                                                                              // | || [B.2] ZR_WB     ||
  out->regbank_size_bytes = 0U;                                                                                      // | || [B.2] ZR_RBSZ   ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.2] ZR_PLP    ||
    out->planes[i].plane = 0U;                                                                                       // | || [B.2] ZR_P_ID   ||
    out->planes[i].polarity = 0;                                                                                     // | || [B.2] ZR_P_POL  ||
    out->planes[i].index_min = 0;                                                                                    // | || [B.2] ZR_P_MIN  ||
    out->planes[i].index_max = 0;                                                                                    // | || [B.2] ZR_P_MAX  ||
  }                                                                                                                  // | || [B.2] ZR_PEND   ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] ZR_ELP    ||
    omnicode_reg_spec_t *e = &out->entries[i];                                                                       // | || [B.2] ZR_E_PTR  ||
    e->index = 0;                                                                                                    // | || [B.2] ZR_E_IDX  ||
    e->tribble[0] = '0';                                                                                             // | || [B.2] ZR_E_T0   ||
    e->tribble[1] = '0';                                                                                             // | || [B.2] ZR_E_T1   ||
    e->tribble[2] = '0';                                                                                             // | || [B.2] ZR_E_T2   ||
    e->tribble[3] = '\0';                                                                                            // | || [B.2] ZR_E_T3   ||
    e->plane = 0U;                                                                                                   // | || [B.2] ZR_E_PLN  ||
    e->storage_offset_bytes = -1;                                                                                    // | || [B.2] ZR_E_OFF  ||
    e->code_len = 0U;                                                                                                // | || [B.2] ZR_E_CLN  ||
    e->name_len = 0U;                                                                                                // | || [B.2] ZR_E_NLN  ||
    e->group_len = 0U;                                                                                               // | || [B.2] ZR_E_GLN  ||
    e->x86_64_len = 0U;                                                                                              // | || [B.2] ZR_E_XLN  ||
    e->arm64_len = 0U;                                                                                               // | || [B.2] ZR_E_ALN  ||
    e->riscv64_len = 0U;                                                                                             // | || [B.2] ZR_E_RLN  ||
    for (j = 0U; j < 8U; ++j) {                                                                                      // | || [B.2] ZR_E_CLP  ||
      e->code[j] = '\0';                                                                                             // | || [B.2] ZR_E_CD   ||
    }                                                                                                                // | || [B.2] ZR_E_CEND ||
    for (j = 0U; j < 16U; ++j) {                                                                                     // | || [B.2] ZR_E_SLP  ||
      e->name[j] = '\0';                                                                                             // | || [B.2] ZR_E_NM   ||
      e->group[j] = '\0';                                                                                            // | || [B.2] ZR_E_GR   ||
      e->x86_64[j] = '\0';                                                                                           // | || [B.2] ZR_E_X86  ||
      e->arm64[j] = '\0';                                                                                            // | || [B.2] ZR_E_ARM  ||
      e->riscv64[j] = '\0';                                                                                          // | || [B.2] ZR_E_RV   ||
    }                                                                                                                // | || [B.2] ZR_E_SEND ||
  }                                                                                                                  // | || [B.2] ZR_ELPEND ||
}                                                                                                                    // | || [B.2] END_ZRO   ||
/** @brief Populates canonical 27-slot ABI table matching registers.toml & registers.tablet 1:1. */                  // | || [B.2] DOC_CANON ||
static inline void omni_reg_table_canonical(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                               // | || [B.2] FN_CANON  ||
  static const omnicode_reg_seed_t seeds[OMNI_REG_SLOTS_TOTAL] = {                                                   // | || [B.2] SD_ARR    ||
      {0, 0U, -1, "000", "Z0", "discard", "zero_sink", "xor/drop", "XZR", "x0"},                                     // | || [B.2] SD_0      ||
      {1, 1U, 0, "00+", "X+1", "head", "nav", "RBX/RIP", "X19", "s1"},                                               // | || [B.2] SD_P1     ||
      {2, 1U, 8, "0+-", "X+2", "home", "nav", "RBP", "X29/FP", "s0/fp"},                                             // | || [B.2] SD_P2     ||
      {3, 1U, 16, "0+0", "X+3", "spool", "nav", "R12", "X20", "s2"},                                                 // | || [B.2] SD_P3     ||
      {4, 1U, 24, "0++", "X+4", "it", "value", "RAX", "X0/X21", "a0/s3"},                                            // | || [B.2] SD_P4     ||
      {5, 1U, 32, "+--", "X+5", "self", "pronoun", "RDI", "X22", "s4"},                                              // | || [B.2] SD_P5     ||
      {6, 1U, 40, "+-0", "X+6", "caller", "pronoun", "RSI", "X23", "s5"},                                            // | || [B.2] SD_P6     ||
      {7, 1U, 48, "+-+", "X+7", "other", "pronoun", "RDX", "X24", "s6"},                                             // | || [B.2] SD_P7     ||
      {8, 1U, 56, "+0-", "X+8", "state", "state", "RCX", "X25", "s7"},                                               // | || [B.2] SD_P8     ||
      {9, 1U, 64, "+00", "X+9", "turn", "state", "R8", "X26", "s8"},                                                 // | || [B.2] SD_P9     ||
      {10, 1U, 72, "+0+", "X+10", "bound", "state", "R9", "X27", "s9"},                                              // | || [B.2] SD_P10    ||
      {11, 1U, 80, "++-", "X+11", "from", "flow", "R10", "X28", "s10"},                                              // | || [B.2] SD_P11    ||
      {12, 1U, 88, "++0", "X+12", "into", "flow", "R11", "X9", "s11"},                                               // | || [B.2] SD_P12    ||
      {13, 1U, 96, "+++", "X+13", "link", "link", "R13", "X30/LR", "ra/x1"},                                         // | || [B.2] SD_P13    ||
      {-1, 2U, 104, "00-", "S-1", "root", "csr", "CR3/ptr", "TTBR0_EL1", "satp"},                                    // | || [B.2] SD_N1     ||
      {-2, 2U, 112, "0-+", "S-2", "part", "csr", "GDT/ptr", "VBAR/ptr", "region_base"},                              // | || [B.2] SD_N2     ||
      {-3, 2U, 120, "0-0", "S-3", "trans", "csr", "csr_slot", "csr_slot", "csr_slot"},                               // | || [B.2] SD_N3     ||
      {-4, 2U, 128, "0--", "S-4", "truth", "csr", "RFLAGS/err", "NZCV/ESR", "scause"},                               // | || [B.2] SD_N4     ||
      {-5, 2U, 136, "-++", "S-5", "guard", "csr", "CR0/CR4", "SCTLR_EL1", "mstatus"},                                // | || [B.2] SD_N5     ||
      {-6, 2U, 144, "-+0", "S-6", "clock", "csr", "RDTSC", "CNTVCT_EL0", "rdcycle"},                                 // | || [B.2] SD_N6     ||
      {-7, 2U, 152, "-+-", "S-7", "bus", "csr", "hal_ptr", "hal_ptr", "hal_ptr"},                                    // | || [B.2] SD_N7     ||
      {-8, 2U, 160, "-0+", "S-8", "cap", "csr", "u64_flags", "u64_flags", "u64_flags"},                              // | || [B.2] SD_N8     ||
      {-9, 3U, 168, "-00", "E-9", "ext1", "ext", "XMM/IRQ", "NEON/IRQ", "RVV/IRQ"},                                  // | || [B.2] SD_N9     ||
      {-10, 3U, 176, "-0-", "E-10", "ext2", "ext", "XMM/DMA", "NEON/DMA", "RVV/DMA"},                                // | || [B.2] SD_N10    ||
      {-11, 3U, 184, "--+", "E-11", "ext3", "ext", "XMM/AVX", "NEON/SVE", "RVV"},                                    // | || [B.2] SD_N11    ||
      {-12, 3U, 192, "--0", "E-12", "ext4", "ext", "gpu_cap", "gpu_cap", "gpu_cap"},                                 // | || [B.2] SD_N12    ||
      {-13, 3U, 200, "---", "E-13", "ext5", "ext", "pwr_csr", "pwr_csr", "pwr_csr"}                                  // | || [B.2] SD_N13    ||
  };                                                                                                                 // | || [B.2] SD_END    ||
  size_t i = 0U;                                                                                                     // | || [B.2] CN_I      ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2] CN_NULL   ||
    return;                                                                                                          // | || [B.2] CN_RET    ||
  }                                                                                                                  // | || [B.2] CN_ENDN   ||
  out->address_min = OMNI_REG_ADDR_MIN;                                                                              // | || [B.2] CN_AMIN   ||
  out->address_max = OMNI_REG_ADDR_MAX;                                                                              // | || [B.2] CN_AMAX   ||
  out->slots_total = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                                  // | || [B.2] CN_TOT    ||
  out->stored_slots = (uint8_t)OMNI_REG_STORED_SLOTS;                                                                // | || [B.2] CN_STOR   ||
  out->word_bytes = (uint8_t)OMNI_REG_WORD_BYTES;                                                                    // | || [B.2] CN_WB     ||
  out->regbank_size_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [B.2] CN_RBSZ   ||
  out->planes[0].plane = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                     // | || [B.2] CN_P0_ID  ||
  out->planes[0].polarity = 0;                                                                                       // | || [B.2] CN_P0_PL  ||
  out->planes[0].index_min = 0;                                                                                      // | || [B.2] CN_P0_MN  ||
  out->planes[0].index_max = 0;                                                                                      // | || [B.2] CN_P0_MX  ||
  out->planes[1].plane = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                          // | || [B.2] CN_P1_ID  ||
  out->planes[1].polarity = 1;                                                                                       // | || [B.2] CN_P1_PL  ||
  out->planes[1].index_min = 1;                                                                                      // | || [B.2] CN_P1_MN  ||
  out->planes[1].index_max = 13;                                                                                     // | || [B.2] CN_P1_MX  ||
  out->planes[2].plane = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                           // | || [B.2] CN_P2_ID  ||
  out->planes[2].polarity = -1;                                                                                      // | || [B.2] CN_P2_PL  ||
  out->planes[2].index_min = -8;                                                                                     // | || [B.2] CN_P2_MN  ||
  out->planes[2].index_max = -1;                                                                                     // | || [B.2] CN_P2_MX  ||
  out->planes[3].plane = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                           // | || [B.2] CN_P3_ID  ||
  out->planes[3].polarity = -1;                                                                                      // | || [B.2] CN_P3_PL  ||
  out->planes[3].index_min = -13;                                                                                    // | || [B.2] CN_P3_MN  ||
  out->planes[3].index_max = -9;                                                                                     // | || [B.2] CN_P3_MX  ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] CN_LOOP   ||
    const omnicode_reg_seed_t *s = &seeds[i];                                                                        // | || [B.2] CN_PTR    ||
    omni_set_reg_entry(&out->entries[i], s->index, s->tribble, s->code, s->name, s->plane, s->group,                 // | || [B.2] CN_CALL1  ||
                       s->storage_offset_bytes, s->x86_64, s->arm64, s->riscv64);                                    // | || [B.2] CN_CALL2  ||
  }                                                                                                                  // | || [B.2] CN_ENDLP  ||
}                                                                                                                    // | || [B.2] END_CANON ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||                                                                                                                     || [B.3] OPEN      ||
// || +---[ B.3: {Circle} Standalone RegisterTable Invariant Verifier | Z=0 COGS ]--------------------------------------+ || [B.3] Z=0 BOX   ||
// || | Matches Rust RegisterTable::validate_invariants() 1:1 (layout, polarity, Z0, 13/13 pairs, unique names).        | || [B.3] ROLE      ||
/** @brief Verifies 208B ABI layout, plane polarities, 13/13 tribble negation, and uniqueness. */                    // | || [B.3] DOC_VAL   ||
OMNI_NODISCARD static inline bool omni_reg_table_is_valid(                                                           // | || [B.3] FN_VAL    ||
    const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                                   // | || [B.3] FN_VAL_P  ||
  size_t i = 0U;                                                                                                     // | || [B.3] VL_I      ||
  size_t j = 0U;                                                                                                     // | || [B.3] VL_J      ||
  int8_t k = 0;                                                                                                      // | || [B.3] VL_K      ||
  if (t == OMNI_NULL) {                                                                                              // | || [B.3] VL_NULL   ||
    return false;                                                                                                    // | || [B.3] VL_RET0   ||
  }                                                                                                                  // | || [B.3] VL_ENDN   ||
  if (t->address_min != OMNI_REG_ADDR_MIN || t->address_max != OMNI_REG_ADDR_MAX ||                                  // | || [B.3] VL_HDR1   ||
      t->slots_total != OMNI_REG_SLOTS_TOTAL || t->stored_slots != OMNI_REG_STORED_SLOTS ||                          // | || [B.3] VL_HDR2   ||
      t->word_bytes != OMNI_REG_WORD_BYTES || t->regbank_size_bytes != OMNI_REGBANK_SIZE_BYTES) {                    // | || [B.3] VL_HDR3   ||
    return false;                                                                                                    // | || [B.3] VL_RETH   ||
  }                                                                                                                  // | || [B.3] VL_ENDH   ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.3] VL_PLP    ||
    const omnicode_plane_spec_t *p = &t->planes[i];                                                                  // | || [B.3] VL_PPTR   ||
    if (p->plane != (uint8_t)i || p->polarity != omni_reg_plane_polarity((uint8_t)i) ||                              // | || [B.3] VL_PCHK1  ||
        p->index_min > p->index_max) {                                                                               // | || [B.3] VL_PCHK2  ||
      return false;                                                                                                  // | || [B.3] VL_RETP   ||
    }                                                                                                                // | || [B.3] VL_PEND   ||
  }                                                                                                                  // | || [B.3] VL_PLPEND ||
  if (t->entries[0].index != 0 || t->entries[0].plane != (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM ||                   // | || [B.3] VL_Z0_1   ||
      t->entries[0].storage_offset_bytes != -1 ||                                                                    // | || [B.3] VL_Z0_2   ||
      !omni_reg_bytes_eq(t->entries[0].tribble, "000", 3U)) {                                                        // | || [B.3] VL_Z0_3   ||
    return false;                                                                                                    // | || [B.3] VL_RETZ   ||
  }                                                                                                                  // | || [B.3] VL_ENDZ   ||
  for (k = 1; k <= 13; ++k) {                                                                                        // | || [B.3] VL_KLP    ||
    const omnicode_reg_spec_t *pos = &t->entries[(size_t)k];                                                         // | || [B.3] VL_PP     ||
    const omnicode_reg_spec_t *neg = &t->entries[(size_t)(13 + k)];                                                  // | || [B.3] VL_NP     ||
    char flip[4];                                                                                                    // | || [B.3] VL_FLIP1  ||
    char back[4];                                                                                                    // | || [B.3] VL_FLIP2  ||
    if (pos->index != k || neg->index != (int8_t)(-k) ||                                                             // | || [B.3] VL_KCHK1  ||
        pos->storage_offset_bytes != omni_reg_storage_offset(k) ||                                                   // | || [B.3] VL_KCHK2  ||
        neg->storage_offset_bytes != omni_reg_storage_offset((int8_t)(-k))) {                                        // | || [B.3] VL_KCHK3  ||
      return false;                                                                                                  // | || [B.3] VL_RETK1  ||
    }                                                                                                                // | || [B.3] VL_ENDK1  ||
    omni_tribble_negate(pos->tribble, flip);                                                                         // | || [B.3] VL_NEG1   ||
    omni_tribble_negate(neg->tribble, back);                                                                         // | || [B.3] VL_NEG2   ||
    if (!omni_reg_bytes_eq(flip, neg->tribble, 3U) || !omni_reg_bytes_eq(back, pos->tribble, 3U)) {                  // | || [B.3] VL_TCHK   ||
      return false;                                                                                                  // | || [B.3] VL_RETK2  ||
    }                                                                                                                // | || [B.3] VL_ENDK2  ||
  }                                                                                                                  // | || [B.3] VL_KLPEND ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.3] VL_ULP1   ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3] VL_EPTR   ||
    if (e->plane != omni_reg_plane_for_index(e->index) || e->code_len == 0U || e->name_len == 0U ||                  // | || [B.3] VL_ECHK1  ||
        e->group_len == 0U || e->x86_64_len == 0U || e->arm64_len == 0U || e->riscv64_len == 0U) {                   // | || [B.3] VL_ECHK2  ||
      return false;                                                                                                  // | || [B.3] VL_RETE1  ||
    }                                                                                                                // | || [B.3] VL_ENDE1  ||
    for (j = i + 1U; j < OMNI_REG_SLOTS_TOTAL; ++j) {                                                                // | || [B.3] VL_ULP2   ||
      const omnicode_reg_spec_t *o = &t->entries[j];                                                                 // | || [B.3] VL_OPTR   ||
      if ((e->name_len == o->name_len && omni_reg_bytes_eq(e->name, o->name, e->name_len)) ||                        // | || [B.3] VL_UNQ1   ||
          (e->code_len == o->code_len && omni_reg_bytes_eq(e->code, o->code, e->code_len))) {                        // | || [B.3] VL_UNQ2   ||
        return false;                                                                                                // | || [B.3] VL_RETU   ||
      }                                                                                                              // | || [B.3] VL_ENDU   ||
    }                                                                                                                // | || [B.3] VL_ULP2E  ||
  }                                                                                                                  // | || [B.3] VL_ULP1E  ||
  return true;                                                                                                       // | || [B.3] VL_RETOK  ||
}                                                                                                                    // | || [B.3] END_VAL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||                                                                                                                     || [Z:-1] OPEN     ||
// ||   + - [ WHY: Dual-Audience Registers Rationale | Z=-1 SANCTUARY ] ------------------------------------------------+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Groups 27 fast pockets around zero and validates every slot locally in memory          : || [Z:-1] HUMAN    ||
// ||   :   before any file parser or VM instruction relies on them.                                                    : || [Z:-1] HUMAN2   ||
// ||   : For Systems Programmers & Architects: Compact ROM seed array removes double-zeroing, while                    : || [Z:-1] ENGINE   ||
// ||   :   omni_reg_table_is_valid() enforces full Rust ValidateParity cleanly inside the leaf ABI header.             : || [Z:-1] ENGINE2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [Z:-1] GATE     ||
// ||   + - [ Contract & Block 4 Handoff | Z=-1 SANCTUARY ] ------------------------------------------------------------+ || [Z:-1] CONTRACT ||
// ||   : @body_contract archetype=operational|subsystems=3|no_leak=true|zero_heap=true|omni_null=true                  : || [Z:-1] PROMISE  ||
// ||   : BODY --> AUDIT hands 208B RegBank ops and 27-slot verifier cleanly to Block 4 static/runtime gates.           : || [Z:-1] READY    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | 208B Layout Pins, Self-Audit & Triad                          | [Z:+1] OUTER HULL || [Z:+1] QA BENCH ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX, SIGNAL TRIAD & AUDIT --> CLOSING GATE | REGBANK ]--------------------------------------------+ || [A.0] Z=0 INDEX ||
// || | WHY Everyday: Verifies all 27 register pockets add up to 208B and Z0 drops writes before any VM boots.          | || [A.0] EVERYDAY  ||
// || | WHY Systems: Pins 208B offsets (Verification), runs omni_registers_self_audit (Validation), & Triad/T4.         | || [A.0] SYSTEMS   ||
// || | [A.1] Static Layout Pins | [A.2] Runtime Self-Audit | [A.3] Catch/Throw/Tripwire & T4 Interlock                 | || [A.0] MAP       ||
// || | @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit                                | || [A.0] CONTRACT  ||
// || | @audit_contract+ static_asserts=5|self_audit=true|signal_triad=true|t4_tripwires=true                           | || [A.0] CONTRACT+ ||
// || | @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                                | || [A.0] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// ||                                                                                                                     || [A.1] OPEN      ||
// || +---[ A.1: Verification - Value, Relationship & Sector Fit ABI Pins | Z=0 VERIFY ]--------------------------------+ || [A.1] Z=0 VER   ||
// || | Five compile-time assertions lock 208B size, exact plane offsets (0/104/168), and half-sector fit (<256B).      | || [A.1] NOTE      ||
/* 1. VALUE PINNING */                                                                                               // | || [A.1] LAYER_1   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_1A ||
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES,                                                           // | || [A.1] ASSERT_1B ||
    regbank_exact_size_208,                                                                                          // | || [A.1] ASSERT_1C ||
    "omnicode_regbank_t must occupy exactly 208 bytes");                                                             // | || [A.1] ASSERT_1D ||
/* 2. RELATIONSHIP INVARIANTS */                                                                                     // | || [A.1] LAYER_2   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_2A ||
    offsetof(omnicode_regbank_t, exec) == OMNI_REGBANK_EXEC_OFFSET,                                                  // | || [A.1] ASSERT_2B ||
    regbank_exec_offset_0,                                                                                           // | || [A.1] ASSERT_2C ||
    "omnicode_regbank_t.exec must reside at byte offset 0");                                                         // | || [A.1] ASSERT_2D ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_3A ||
    offsetof(omnicode_regbank_t, csr) == OMNI_REGBANK_CSR_OFFSET,                                                    // | || [A.1] ASSERT_3B ||
    regbank_csr_offset_104,                                                                                          // | || [A.1] ASSERT_3C ||
    "omnicode_regbank_t.csr must reside at byte offset 104");                                                        // | || [A.1] ASSERT_3D ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_4A ||
    offsetof(omnicode_regbank_t, ext) == OMNI_REGBANK_EXT_OFFSET,                                                    // | || [A.1] ASSERT_4B ||
    regbank_ext_offset_168,                                                                                          // | || [A.1] ASSERT_4C ||
    "omnicode_regbank_t.ext must reside at byte offset 168");                                                        // | || [A.1] ASSERT_4D ||
/* 3. BOUNDS & HALF-SECTOR FIT */                                                                                    // | || [A.1] LAYER_3   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_5A ||
    (sizeof(omnicode_regbank_t) * 2U) <= OMNI_SECTOR_SIZE_BYTES,                                                     // | || [A.1] ASSERT_5B ||
    regbank_fits_half_sector,                                                                                        // | || [A.1] ASSERT_5C ||
    "omnicode_regbank_t must fit inside half a 512-byte sector");                                                    // | || [A.1] ASSERT_5D ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// ||                                                                                                                     || [A.2] OPEN      ||
// || +---[ A.2: Validation - Inline Zero-Heap Runtime Self-Audit | Z=0 VALIDATE ]--------------------------------------+ || [A.2] Z=0 VAL   ||
// || | Proves canonical table parity, Z0 zero-sink drop, +4/-6/-13 round-trips, OOB/NULL guards, and --tri.            | || [A.2] NOTE      ||
/** @brief Inline Block 4 self-audit verifying 27-slot RegBank ABI and invariant parity. */                          // | || [A.2] DOC_SELF  ||
OMNI_NODISCARD static inline bool omni_registers_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SIGN   ||
  omnicode_reg_table_t tbl;                                                                                          // | || [A.2] VAR_TBL   ||
  omnicode_regbank_t bank;                                                                                           // | || [A.2] VAR_BANK  ||
  uint64_t val = 999ULL;                                                                                             // | || [A.2] VAR_VAL   ||
  char flip[4];                                                                                                      // | || [A.2] VAR_FLIP  ||
  char back[4];                                                                                                      // | || [A.2] VAR_BACK  ||
  omni_reg_table_canonical(&tbl);                                                                                    // | || [A.2] INIT_TBL  ||
  if (!omni_reg_table_is_valid(&tbl) || omni_reg_table_is_valid(OMNI_NULL)) {                                        // | || [A.2] CHK_TBL   ||
    return false;                                                                                                    // | || [A.2] RET_F1    ||
  }                                                                                                                  // | || [A.2] END_F1    ||
  omni_regbank_init(&bank);                                                                                          // | || [A.2] INIT_BNK  ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_DISCARD, 0xCAFEULL) ||                                             // | || [A.2] CHK_Z0W   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_DISCARD, &val) || val != 0ULL) {                                    // | || [A.2] CHK_Z0R   ||
    return false;                                                                                                    // | || [A.2] RET_F2    ||
  }                                                                                                                  // | || [A.2] END_F2    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_IT, 42ULL) ||                                                      // | || [A.2] CHK_ITW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val) || val != 42ULL) {                                        // | || [A.2] CHK_ITR   ||
    return false;                                                                                                    // | || [A.2] RET_F3    ||
  }                                                                                                                  // | || [A.2] END_F3    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_CLOCK, 0x1234ULL) ||                                               // | || [A.2] CHK_CKW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_CLOCK, &val) || val != 0x1234ULL) {                                 // | || [A.2] CHK_CKR   ||
    return false;                                                                                                    // | || [A.2] RET_F4    ||
  }                                                                                                                  // | || [A.2] END_F4    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_EXT5, 0xBEEFULL) ||                                                // | || [A.2] CHK_EXW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_EXT5, &val) || val != 0xBEEFULL) {                                  // | || [A.2] CHK_EXR   ||
    return false;                                                                                                    // | || [A.2] RET_F5    ||
  }                                                                                                                  // | || [A.2] END_F5    ||
  if (omni_regbank_read(&bank, (int8_t)14, &val) || omni_regbank_read(&bank, (int8_t)-14, &val) ||                   // | || [A.2] CHK_OOB   ||
      omni_regbank_write(OMNI_NULL, (int8_t)OMNI_REG_IT, 1ULL) ||                                                    // | || [A.2] CHK_NULL1 ||
      omni_regbank_read(OMNI_NULL, (int8_t)OMNI_REG_IT, &val)) {                                                     // | || [A.2] CHK_NULL2 ||
    return false;                                                                                                    // | || [A.2] RET_F6    ||
  }                                                                                                                  // | || [A.2] END_F6    ||
  omni_tribble_negate("0+-", flip);                                                                                  // | || [A.2] NEG_1     ||
  omni_tribble_negate(flip, back);                                                                                   // | || [A.2] NEG_2     ||
  if (!omni_reg_bytes_eq(flip, "0-+", 3U) || !omni_reg_bytes_eq(back, "0+-", 3U)) {                                  // | || [A.2] CHK_NEG   ||
    return false;                                                                                                    // | || [A.2] RET_F7    ||
  }                                                                                                                  // | || [A.2] END_F7    ||
  return true;                                                                                                       // | || [A.2] RET_OK    ||
}                                                                                                                    // | || [A.2] FN_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// ||                                                                                                                     || [A.3] OPEN      ||
// || +---[ A.3: Catch / Throw / Tripwire Triad & T4 Interlock | AUDIT --> CLOSING ]------------------------------------+ || [A.3] Z=0 BOX   ||
// ||   + - [ Signal Triad & T4 Gate Thresholds | Z=-1 SANCTUARY ] -----------------------------------------------------+ || [Z:-1] TRIAD    ||
// ||   : CATCH   (+1 adaptive MUX)   -> Z0 discard sink drops writes cleanly and returns 0 with zero fault noise.      : || [Z:-1] CATCH    ||
// ||   : THROW   (0 / -1 inspect)    -> OOB index (-14/+14), OMNI_NULL ptr, or table skew returns false cleanly.       : || [Z:-1] THROW    ||
// ||   : TRIPWIRE (-1 -> 0 / NULL)   -> Static 208B/offset pin or self_audit failure trips breaker pre-closing.        : || [Z:-1] TRIPWIRE ||
// ||   : T4 GATE  (+1 / 0 / -1 / NULL) -> AUDIT --> CLOSING opens ABI seal strictly after 5 pins & self_audit.         : || [Z:-1] T4 GATE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | RegBank ABI Seal, 4 T4 Positions & Guard Closure                       | [Z:+1] OUTER HULL || [Z:+1] OUTPUT   ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & AUDIT --> CLOSING OUTPUT PORT | REGBANK BUS ]------------------------------------------+ || [C.0] Z=0 INDEX ||
// || | WHY Everyday: Seals the verified 27-slot register pockets cleanly so VMs and kernels share one ABI map.         | || [C.0] EVERYDAY  ||
// || | WHY Systems: Emits header ID macro, 4 T4 switch states, extern "C" + !__ASSEMBLER__ closures, and WEB echo.     | || [C.0] SYSTEMS   ||
// || | [C.1] Identity Seal | [C.2] 4 T4 Switch Positions | [C.3] Baton & Scope Closures | [C.4] WEB Echo & Guard       | || [C.0] MAP       ||
// || | @closing_contract archetype=c_header_abi|seal_macro=true|guard_close=true|extern_c_close=true                   | || [C.0] CONTRACT  ||
// || | @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                    | || [C.0] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// ||                                                                                                                     || [C.1] OPEN      ||
// || +---[ C.1: Identity Output Seal & Stateless RegBank ABI Bus | Z=0 OUTPUT PORT ]-----------------------------------+ || [C.1] Z=0 SEAL  ||
// || | Stateless 208B RegBank ABI header seal consumed by C, C++, Rust FFI, Go CGO, and .S ASM preflight gates.        | || [C.1] STATELESS ||
/** @brief Canonical Track 0 27-slot signed tribble register ABI header identifier string. */                        // | || [C.1] DOC_ID    ||
#define OMNI_REGISTERS_HEADER_ID "omnicode.track0.bedrock.registers.h"                                               // | || [C.1] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// ||                                                                                                                     || [C.2] OPEN      ||
// || +---[ C.2: Quad-State T4 Output Switch Positions | Catch / Throw / Tripwire ]-------------------------------------+ || [C.2] Z=0 T4    ||
// ||   + - [ T4 Switchboard | Z=-1 SANCTUARY ] ------------------------------------------------------------------------+ || [Z:-1] SWITCH   ||
// ||   : +1:PROCEED  -> All 5 208B ABI pins & omni_registers_self_audit() pass; RegBank + table active downstream.     : || [Z:-1] T4 +1    ||
// ||   :  0:AWAIT    -> Z0 sink caught write cleanly (Catch) or .S ASM loaded O.3 constants while awaiting init.       : || [Z:-1] T4 0     ||
// ||   : -1:ROLLBACK -> OOB slot (-14/+14), OMNI_NULL ptr, or table parity skew (Throw); hold & inspect cleanly.       : || [Z:-1] T4 -1    ||
// ||   : NULL:HALT   -> Compile-time 208B/offset pin or self_audit failure trips breaker before closing execution.     : || [Z:-1] T4 NULL  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// ||                                                                                                                     || [C.3] OPEN      ||
// || +---[ C.3: Downstream Baton Consumers & Polyglot Scope Closures | C/C++/ASM ]-------------------------------------+ || [C.3] Z=0 CLOSE ||
// || | Baton passes to bedrock.h, tablet_reader.h, registers/reader.h, and Track 1 VM; closes extern C & ASM guard.    | || [C.3] BATON     ||
#ifdef __cplusplus                                                                                                   // | || [C.3] CPP_IF    ||
}                                                                                                                    // | || [C.3] CPP_BRACE ||
#endif                                                                                                               // | || [C.3] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||                                                                                                                     || [C.4] OPEN      ||
// ||   + - [ C.4: Scripture Anchor Echo (ALGO-02 WEB=+1 Light) | Z=-1 SANCTUARY ] -------------------------------------+ || [Z:-1] WEB ECHO ||
// ||   : @scripture_third_key Acts 15:30 (open:WEB) [C113.21[--+0-]]                                                   : || [Z:-1] 3RD KEY  ||
// ||   :   "So, when they were sent off, they came to Antioch. Having gathered the multitude together, they delivered  : || [Z:-1] VERSE    ||
// ||   :    the letter."                                                                                               : || [Z:-1] VERSE+   ||
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_H */                                                                     // | || [C.4] HDR_END   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
