// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Byte Primitives        | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, byte envelope, seams & laws.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect zero-libc byte brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/bytes.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.bytes.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 4B (Zero-Libc Fixed Byte Primitives)                      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | freestanding_byte_primitives                                                    | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-17                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          OMNI_NULL-Safe Fixed/Bulk Copy & Move, Slice Eq, WS Trim, Scrub, CT Compare & 8B/20B PODs        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 4B Byte Primitives)                              | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(cap)/O(len) stack-only linear scans with constant-time compare & volatile scrub                | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       STANDARD_OS_BEDROCK                                                                              | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | fixed_buffer_ops | constant_time_bytes                                           | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 bounded uint8_t / size_t spans with zero heap allocation                    | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=0B Empty | IDEAL=64B IDs | MAX=255B copy ceiling (4096B stack span wall)         | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:byte_primitives subsystems:3 class:c_header floor:0 leaf:4b             | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/order.h | out: sentinels/table.h, registers.h, chassis.h, prelude.h          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero <string.h>, zero strlen/memcpy/memset; every helper guards OMNI_NULL upfront.            | || [M.6] INVAR 2   ||
// || |                3. memzero uses omni_write_once_u8+barrier; ct_bytes_eq uses read_once+launder+barrier.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 119:140                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Thy word is very pure: therefore thy servant loveth it." [C66.0]                                           : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 119:13                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "With my lips, I have declared all the ordinances of your mouth."                                           : || [Z:-1] LIGHT    ||
// ||   :   Coordinates: [C66.0[-----]] (Psalms 119:140) | [C65.116[00-++]] (Psalms 119:13)                             : || [Z:-1] COORDS   ||
// ||   : @principle     Pure byte helpers copy, scrub, and compare every fixed span without leaking unzeroed tail data : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:52fcbb7e1585e22056fcc485:83d63c57d403dee2c214861a7298c86dffc4479fb643635e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Safely copies text labels into fixed buffers, compares exact spans, and wipes        : || [M.8] HUMAN     ||
// ||   :     leftover memory clean without any standard C string library dependency.                                   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Lifts omni_copy_cstr_fixed, volatile scrub, constant-time compare &   : || [M.8] ENGINE    ||
// ||   :     8B/20B byte policy PODs cleanly to Floor 0 Leaf 4B (0x57 branch) for sentinels, registers, scan & crypto. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, zero-libc byte corridor, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Byte Primitive Axioms & PODs     | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Byte Primitives Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 4B manifold.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 3B Baton & Extern-C Gate: Includes bedrock/prelude/order.h & opens C++ extern "C" under !ASM.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, span/copy walls (1..255..4096), mode bits 0x01..0x0F & 0x57.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Mode & POD Cards   : Config seam, copy-cap clamps, scrub lock & 8B/20B Twin-Rail PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience zero-libc byte model + verified class=c_header posture. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 4B once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H cleanly outside !__ASSEMBLER__ for ASM parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 4B zero-libc fixed buffer, scrub & constant-time manifold. */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 3B Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 3B order.h (0x17 baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (bytes -> order; orthogonal to width/bits) keeping 0x57 branch loads.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes order.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & Leaf 0..3B batons.     | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/order.h"                                                                                   // | || [O.2] ORDER     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Fixed-Span Walls, Security Mode Bits & Baton Axioms | Z=0 AXIOMS ]---------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5, span/copy walls (0/1..255/4096B), mode bits (0x01..0x0F), baton 0x57 & enums.| || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uint8_t copy bounds & mandatory volatile scrub with zero magic literals in Blocks 3..5.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms & mode flags; O.3.2 mirrors axioms as hoverable enums + fault sentinels. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Span/Copy Ceilings, 4-Primitive Mode Bits & Baton Pins ]-------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 4B Byte Primitives interface ABI revision pin (Rev 5). */                          // | || [O.3.1] DOC_BRV ||
#define OMNI_BYTES_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] B_REV=5   ||
#ifndef OMNI_PRELUDE_BYTES_REV                                                                                       // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 bytes revision alias clamped strictly to Rev 5. */                            // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_BYTES_REV OMNI_PRELUDE_INTERFACE_REV                                                          // ==| || [PIN] BYTES_REV ||
#endif /* OMNI_PRELUDE_BYTES_REV */                                                                                  // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_BYTES_REV != OMNI_BYTES_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_BYTES_REV diverged from Rev 5 bytes pin"                                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Zero-byte empty span boundary constant (0B; valid degenerate length). */                                  // | || [O.3.1] DOC_EMP ||
#define OMNI_BYTES_EMPTY_LEN OMNI_U_CONST(0)                                                                         // | || [PIN] EMPTY=0B  ||
/** @brief Unoverrideable minimum non-empty fixed-copy buffer capacity floor (1 byte). */                            // | || [O.3.1] DOC_SMN ||
#define OMNI_BYTES_SPAN_ABS_MIN OMNI_U_CONST(1)                                                                      // | || [PIN] S_MIN=1B  ||
/** @brief Unoverrideable maximum uint8_t fixed-copy length return ceiling (255 bytes). */                           // | || [O.3.1] DOC_CMX ||
#define OMNI_BYTES_COPY_ABS_MAX OMNI_U_CONST(255)                                                                    // | || [PIN] C_MAX=255 ||
/** @brief Unoverrideable bounded span wall for constant-time compare, freeze & hex (65536 B). */                    // | || [O.3.1] DOC_SMX ||
#define OMNI_BYTES_SPAN_ABS_MAX OMNI_U_CONST(65536)                                                                  // | || [PIN] S_MAX=64K ||
/** @brief Unoverrideable bulk memcpy/memmove byte ceiling wall (1 GiB = 1073741824 B). */                           // | || [O.3.1] DOC_BMX ||
#define OMNI_BYTES_BULK_ABS_MAX OMNI_U_CONST(1073741824)                                                             // | || [PIN] B_MAX=1G  ||
/** @brief ASCII horizontal tab byte (0x09) recognized by Floor 0 span whitespace trimmers. */                       // | || [O.3.1] DOC_TAB ||
#define OMNI_BYTES_ASCII_TAB OMNI_U_CONST(0x09)                                                                      // | || [PIN] ASC_TAB   ||
/** @brief ASCII line-feed byte (0x0A) recognized by Floor 0 full whitespace trimmers. */                            // | || [O.3.1] DOC_LF  ||
#define OMNI_BYTES_ASCII_LF OMNI_U_CONST(0x0A)                                                                       // | || [PIN] ASC_LF    ||
/** @brief ASCII carriage-return byte (0x0D) recognized by Floor 0 span whitespace trimmers. */                      // | || [O.3.1] DOC_CR  ||
#define OMNI_BYTES_ASCII_CR OMNI_U_CONST(0x0D)                                                                       // | || [PIN] ASC_CR    ||
/** @brief ASCII space byte (0x20) recognized by Floor 0 span whitespace trimmers. */                                // | || [O.3.1] DOC_SPC ||
#define OMNI_BYTES_ASCII_SPACE OMNI_U_CONST(0x20)                                                                    // | || [PIN] ASC_SPC   ||
/** @brief ASCII lowercase hex alphabet length (16 nibble glyphs '0'..'f'). */                                       // | || [O.3.1] DOC_HXL ||
#define OMNI_BYTES_HEX_LUT_LEN OMNI_U_CONST(16)                                                                      // | || [PIN] HEX_16    ||
/** @brief ASCII hex characters emitted/consumed per raw byte (2 nibbles/byte). */                                   // | || [O.3.1] DOC_HXB ||
#define OMNI_BYTES_HEX_CHARS_PER_BYTE OMNI_U_CONST(2)                                                                // | || [PIN] HEX_2C    ||
/** @brief Bit shift separating high and low 4-bit hex nibbles inside one byte (4). */                               // | || [O.3.1] DOC_HXS ||
#define OMNI_BYTES_HEX_NIB_SHIFT OMNI_U_CONST(4)                                                                     // | || [PIN] HEX_SH4   ||
/** @brief Low 4-bit mask selecting one hex nibble in [0..15] (0x0F). */                                             // | || [O.3.1] DOC_HXM ||
#define OMNI_BYTES_HEX_NIB_MASK OMNI_U_CONST(0x0F)                                                                   // | || [PIN] HEX_M0F   ||
/** @brief Decimal offset for hex alpha digits 'a'..'f' / 'A'..'F' (10). */                                          // | || [O.3.1] DOC_HXA ||
#define OMNI_BYTES_HEX_ALPHA_BASE OMNI_U_CONST(10)                                                                   // | || [PIN] HEX_A10   ||
/** @brief Sign-bit shift extracting top bit of a 32-bit unsigned difference (31). */                                // | || [O.3.1] DOC_S31 ||
#define OMNI_BYTES_U32_SIGN_SHIFT OMNI_U_CONST(31)                                                                   // | || [PIN] U32_SH31  ||
/** @brief Decimal radix base for freestanding ASCII integer codecs (10). */                                         // | || [O.3.1] DOC_DB  ||
#define OMNI_BYTES_DEC_BASE OMNI_U_CONST(10)                                                                         // | || [PIN] DEC_10    ||
/** @brief Maximum decimal digit count of uint32_t (4,294,967,295 -> 10 digits). */                                  // | || [O.3.1] DOC_D32 ||
#define OMNI_BYTES_DEC_U32_MAX_DIGITS OMNI_U_CONST(10)                                                               // | || [PIN] DEC32_10  ||
/** @brief Maximum decimal digit count of uint64_t (18,446,744,073,709,551,615 -> 20 digits). */                     // | || [O.3.1] DOC_D64 ||
#define OMNI_BYTES_DEC_U64_MAX_DIGITS OMNI_U_CONST(20)                                                               // | || [PIN] DEC64_20  ||
/** @brief Pre-multiply overflow threshold floor(UINT32_MAX / 10) = 429,496,729. */                                  // | || [O.3.1] DOC_DV1 ||
#define OMNI_BYTES_U32_MAX_DIV10 OMNI_U_CONST(429496729)                                                             // | || [PIN] U32_DIV10 ||
/** @brief Last-digit overflow threshold UINT32_MAX % 10 = 5. */                                                     // | || [O.3.1] DOC_MD1 ||
#define OMNI_BYTES_U32_MAX_MOD10 OMNI_U_CONST(5)                                                                     // | || [PIN] U32_MOD10 ||
/** @brief Byte primitive security lane bit 0 (0x01): bounded zero-padded copy. */                                   // | || [O.3.1] DOC_MCP ||
#define OMNI_BYTES_MODE_COPY OMNI_U_CONST(1)                                                                         // | || [PIN] MD_COPY   ||
/** @brief Byte primitive security lane bit 1 (0x02): bounded slice & literal equality. */                           // | || [O.3.1] DOC_MSL ||
#define OMNI_BYTES_MODE_SLICE_EQ OMNI_U_CONST(2)                                                                     // | || [PIN] MD_SLICE  ||
/** @brief Byte primitive security lane bit 2 (0x04): branchless constant-time compare. */                           // | || [O.3.1] DOC_MCT ||
#define OMNI_BYTES_MODE_CT_EQ OMNI_U_CONST(4)                                                                        // | || [PIN] MD_CT_EQ  ||
/** @brief Byte primitive security lane bit 3 (0x08): mandatory non-eliding volatile zero scrub. */                  // | || [O.3.1] DOC_MSC ||
#define OMNI_BYTES_MODE_SCRUB OMNI_U_CONST(8)                                                                        // | || [PIN] MD_SCRUB  ||
/** @brief Full 4-primitive byte security suite bitmask (0x0F = COPY|SLICE|CT|SCRUB). */                             // | || [O.3.1] DOC_MAL ||
#define OMNI_BYTES_MODE_ALL OMNI_U_CONST(15)                                                                         // | || [PIN] MODE_0X0F ||
/** @brief Exact stack-only byte footprint of omnicode_bytes_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_BYTES_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_bytes_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_BYTES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 4B baton bit (0x40 = OMNI_PRELUDE_BIT_BYTES). */                                   // | || [O.3.1] DOC_BTN ||
#define OMNI_BYTES_BATON_BIT OMNI_U_CONST(64)                                                                        // | || [PIN] BATON_40  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 4B (0x17 = DIA|ATR|TRD|ORD). */                         // | || [O.3.1] DOC_UPM ||
#define OMNI_BYTES_UPSTREAM_MASK OMNI_U_CONST(23)                                                                    // | || [PIN] UP_0X17   ||
/** @brief Cumulative Floor 0 branch mask through Leaf 4B (0x57 = 0x17|BYT; indep of 0x08/0x20). */                  // | || [O.3.1] DOC_CUM ||
#define OMNI_BYTES_CUMULATIVE_MASK OMNI_U_CONST(87)                                                                  // | || [PIN] MASK_0X57 ||
// || | ---[ O.3.2: Hoverable Byte Primitives Axiom Enum Mirrors & Fault-Probe Sentinels ]----------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 byte walls, mode flags & batons for clangd. */                         // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_bytes_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_BYTES_AXIOM_REV = 5,         /**< Immutable Rev 5 ABI pin (OMNI_BYTES_INTERFACE_REV). */                      // | || [O.3.2] AX_REV  ||
  OMNI_BYTES_AXIOM_EMPTY_LEN = 0,   /**< Zero-byte degenerate empty span length (0B). */                             // | || [O.3.2] AX_EMP0 ||
  OMNI_BYTES_AXIOM_SPAN_MIN = 1,    /**< Minimum non-empty fixed buffer floor (1B). */                               // | || [O.3.2] AX_SMN1 ||
  OMNI_BYTES_AXIOM_CAP_MIN = 8,     /**< Default minimum tag/ID slot capacity (8B). */                               // | || [O.3.2] AX_CMN8 ||
  OMNI_BYTES_AXIOM_CAP_IDL = 64,    /**< Default ideal fixed ID/label capacity (64B). */                             // | || [O.3.2] AX_CI64 ||
  OMNI_BYTES_AXIOM_COPY_MAX = 255,  /**< Maximum uint8_t fixed-copy length return (255B). */                         // | || [O.3.2] AX_C255 ||
  OMNI_BYTES_AXIOM_SPAN_MAX = 65536, /**< Constant-time & freeze span wall (65536B = 64KiB). */                      // | || [O.3.2] AX_S64K ||
  OMNI_BYTES_AXIOM_BULK_MAX = 1073741824, /**< Bulk memcpy/memmove absolute ceiling wall (1 GiB). */                 // | || [O.3.2] AX_B1G  ||
  OMNI_BYTES_AXIOM_MODE_COPY = 1,   /**< Byte security bit 0: bounded zero-padded copy (0x01). */                    // | || [O.3.2] AX_MCP  ||
  OMNI_BYTES_AXIOM_MODE_SLICE = 2,  /**< Byte security bit 1: slice/literal equality (0x02). */                      // | || [O.3.2] AX_MSL  ||
  OMNI_BYTES_AXIOM_MODE_CT = 4,     /**< Byte security bit 2: constant-time compare (0x04). */                       // | || [O.3.2] AX_MCT  ||
  OMNI_BYTES_AXIOM_MODE_SCRUB = 8,  /**< Byte security bit 3: mandatory volatile scrub (0x08). */                    // | || [O.3.2] AX_MSC  ||
  OMNI_BYTES_AXIOM_MODE_ALL = 15,   /**< Full 4-primitive byte security suite mask (0x0F). */                        // | || [O.3.2] AX_MALL ||
  OMNI_BYTES_AXIOM_CFG_BYTES = 8,   /**< Stack-only bytes cfg POD byte size (8B, 0 pad). */                          // | || [O.3.2] AX_CFG8 ||
  OMNI_BYTES_AXIOM_FC_BYTES = 20,   /**< Stack-only bytes Flight Card byte size (20B, 0 pad). */                     // | || [O.3.2] AX_FC20 ||
  OMNI_BYTES_AXIOM_BATON_BIT = 64,  /**< Leaf 4B DAG baton bit (0x40 = OMNI_PRELUDE_BIT_BYTES). */                   // | || [O.3.2] AX_BT64 ||
  OMNI_BYTES_AXIOM_UP_MASK = 23,    /**< Required upstream Floor 0 mask (0x17 = DIA|ATR|TRD|ORD). */                 // | || [O.3.2] AX_UP23 ||
  OMNI_BYTES_AXIOM_CUM_MASK = 87    /**< Cumulative Floor 0 branch mask through Leaf 4B (0x57). */                   // | || [O.3.2] AX_CM87 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_BYTES_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_BYTES_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                   // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_BYTES_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Canonical over-ceiling copy capacity probe constant (256B > 255B uint8_t wall). */                        // | || [O.3.2] DOC_O25 ||
#define OMNI_BYTES_OVER_COPY256 ((uint16_t)OMNI_U_CONST(256))                                                        // | || [PIN] OVER_C256 ||
/** @brief Disarmed-scrub mode probe mask (0x07 = missing mandatory 0x08 SCRUB bit -> HALT). */                      // | || [O.3.2] DOC_NS7 ||
#define OMNI_BYTES_NO_SCRUB_MASK7 ((uint16_t)OMNI_U_CONST(7))                                                        // | || [PIN] NO_SCRB7  ||
/** @brief Out-of-range 5-bit mode probe mask (0x1F > 0x0F with SCRUB set -> ROLLBACK). */                           // | || [O.3.2] DOC_O31 ||
#define OMNI_BYTES_OVER_MODE31 ((uint16_t)OMNI_U_CONST(31))                                                          // | || [PIN] OVER_M31  ||
/** @brief Canonical over-wall span probe constant (65537B > 65536B 64KiB span wall). */                             // | || [O.3.2] DOC_O64 ||
#define OMNI_BYTES_OVER_SPAN65537 ((size_t)OMNI_U_CONST(65537))                                                      // | || [PIN] OVER_65K  ||
/** @brief Legacy alias retaining 4097B constant name mapped to over-64KiB probe (65537B). */                        // | || [O.3.2] DOC_O4K ||
#define OMNI_BYTES_OVER_SPAN4097 OMNI_BYTES_OVER_SPAN65537                                                           // | || [PIN] OVER_4097 ||
/** @brief Canonical byte width of a 4-byte ASCII magic signature (4 B). */                                          // | || [O.3.2] DOC_M4B ||
#define OMNI_BYTES_MAGIC4_BYTES ((size_t)OMNI_U_CONST(4))                                                            // | || [PIN] MAG4_4B   ||
/** @brief Canonical byte width of an 8-byte ASCII magic signature (8 B). */                                         // | || [O.3.2] DOC_M8B ||
#define OMNI_BYTES_MAGIC8_BYTES ((size_t)OMNI_U_CONST(8))                                                            // | || [PIN] MAG8_8B   ||
/** @brief Internal helper packing bytes 0..1 of a 4-byte little-endian ASCII magic word. */                         // | || [O.3.2] DOC_MGL ||
#define OMNI_MG4_LO_(a, b) (((uint32_t)(uint8_t)(a)) | (((uint32_t)(uint8_t)(b)) << 8U))                             // | || [O.3.2] MG4_LO  ||
/** @brief Internal helper packing bytes 2..3 of a 4-byte little-endian ASCII magic word. */                         // | || [O.3.2] DOC_MGH ||
#define OMNI_MG4_HI_(c, d) ((((uint32_t)(uint8_t)(c)) << 16U) | (((uint32_t)(uint8_t)(d)) << 24U))                   // | || [O.3.2] MG4_HI  ||
/** @brief Pack four 7-bit ASCII bytes into a canonical little-endian uint32_t magic word. */                        // | || [O.3.2] DOC_MG4 ||
#define OMNI_MAGIC4_LE(a, b, c, d) (OMNI_MG4_LO_(a, b) | OMNI_MG4_HI_(c, d))                                         // | || [PIN] MAGIC4_LE ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Copy-Capacity Corridor, Scrub Lock & Byte Policy POD Ontology | Z=0 FALLBACK ]------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps fixed-copy caps (1..255B), locks mandatory scrub & defines 8B/20B byte PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors bounded zero-libc memory bounds so disarming volatile scrub halts while safe caps await.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps copy/mode rungs; O.4.3 emits Twin-Rail enums & 8B/20B POD cards.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Bytes Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_BYTES_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_BYTES_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_BYTES_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 4B O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_BYTES_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_BYTES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN1 ||
#define OMNI_BYTES_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_BYTES_MIN_CAP) || defined(OMNI_BYTES_IDEAL_CAP)                                                   // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D MIN_CAP or IDEAL_CAP override applied. */                              // | || [O.4.1] DOC_IN2 ||
#define OMNI_BYTES_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_BYTES_MAX_CAP) || defined(OMNI_BYTES_DEF_MODE)                                                    // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D MAX_CAP or DEF_MODE override applied. */                               // | || [O.4.1] DOC_IN3 ||
#define OMNI_BYTES_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_BYTES_BULK_MAX_BYTES)                                                                             // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D BULK_MAX_BYTES override applied. */                                    // | || [O.4.1] DOC_IN4 ||
#define OMNI_BYTES_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON4 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 byte-corridor fallback rungs apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_BYTES_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Copy-Capacity Corridor Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamps ]------------------ | || [O.4.2] RUNGS   ||
#ifndef OMNI_BYTES_MIN_CAP                                                                                           // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined minimum ID/tag copy capacity fallback (default 8B; clamped >= 1B). */                         // | || [O.4.2] DOC_MIN ||
#define OMNI_BYTES_MIN_CAP OMNI_U_CONST(8)                                                                           // | || [PIN] MIN_CAP=8 ||
#endif /* OMNI_BYTES_MIN_CAP */                                                                                      // | || [O.4.2] END_MIN ||
#ifndef OMNI_BYTES_IDEAL_CAP                                                                                         // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal fixed label/ID copy capacity (default 64B; overridable via -D). */                      // | || [O.4.2] DOC_IDL ||
#define OMNI_BYTES_IDEAL_CAP OMNI_U_CONST(64)                                                                        // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_BYTES_IDEAL_CAP */                                                                                    // | || [O.4.2] END_IDL ||
#ifndef OMNI_BYTES_MAX_CAP                                                                                           // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper fixed-copy capacity ceiling (default 255B; clamped <= 255B). */                         // | || [O.4.2] DOC_MAX ||
#define OMNI_BYTES_MAX_CAP OMNI_U_CONST(255)                                                                         // | || [PIN] MAX_C=255 ||
#endif /* OMNI_BYTES_MAX_CAP */                                                                                      // | || [O.4.2] END_MAX ||
#ifndef OMNI_BYTES_DEF_MODE                                                                                          // | || [O.4.2] IF_DFM  ||
/** @brief Quarantined active byte-security mode mask fallback (default 0x0F; must keep SCRUB). */                   // | || [O.4.2] DOC_DFM ||
#define OMNI_BYTES_DEF_MODE OMNI_BYTES_MODE_ALL                                                                      // | || [DFLT] DEF_MODE ||
#endif /* OMNI_BYTES_DEF_MODE */                                                                                     // | || [O.4.2] END_DFM ||
#ifndef OMNI_BYTES_BULK_MAX_BYTES                                                                                    // | || [O.4.2] IF_BMX  ||
/** @brief Quarantined bulk memcpy/memmove ceiling fallback (default 64 MiB; clamped 4K..1 GiB). */                  // | || [O.4.2] DOC_BMX ||
#define OMNI_BYTES_BULK_MAX_BYTES OMNI_U_CONST(67108864)                                                             // | || [DFLT] BULK_64M ||
#endif /* OMNI_BYTES_BULK_MAX_BYTES */                                                                               // | || [O.4.2] END_BMX ||
#if (OMNI_BYTES_BULK_MAX_BYTES < OMNI_BYTES_SPAN_ABS_MAX)                                                            // | || [O.4.2] CLM_BM1 ||
#error "O.4 OMNI_BYTES_BULK_MAX_BYTES breached O.3 4096B bulk floor"                                                 // | || [O.4.2] ERR_BM1 ||
#endif                                                                                                               // | || [O.4.2] END_BM1 ||
#if (OMNI_BYTES_BULK_MAX_BYTES > OMNI_BYTES_BULK_ABS_MAX)                                                            // | || [O.4.2] CLM_BM2 ||
#error "O.4 OMNI_BYTES_BULK_MAX_BYTES breached O.3 1GiB bulk ceiling"                                                // | || [O.4.2] ERR_BM2 ||
#endif                                                                                                               // | || [O.4.2] END_BM2 ||
#if (OMNI_BYTES_MIN_CAP < OMNI_BYTES_SPAN_ABS_MIN)                                                                   // | || [O.4.2] CLM_AMN ||
#error "O.4 OMNI_BYTES_MIN_CAP breached O.3 1B non-empty floor"                                                      // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_BYTES_MIN_CAP > OMNI_BYTES_IDEAL_CAP)                                                                      // | || [O.4.2] CLM_LO  ||
#error "O.4 ordering violated: MIN_CAP must be <= IDEAL_CAP"                                                         // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_BYTES_IDEAL_CAP > OMNI_BYTES_MAX_CAP)                                                                      // | || [O.4.2] CLM_HI  ||
#error "O.4 ordering violated: IDEAL_CAP must be <= MAX_CAP"                                                         // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_BYTES_MAX_CAP > OMNI_BYTES_COPY_ABS_MAX)                                                                   // | || [O.4.2] CLM_AMX ||
#error "O.4 OMNI_BYTES_MAX_CAP breached O.3 255B uint8_t copy ceiling"                                               // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if !(OMNI_BYTES_DEF_MODE & OMNI_BYTES_MODE_SCRUB) || (OMNI_BYTES_DEF_MODE > OMNI_BYTES_MODE_ALL)                    // | || [O.4.2] CLM_DFM ||
#error "O.4 OMNI_BYTES_DEF_MODE must retain mandatory 0x08 SCRUB bit inside 0x08..0x0F"                              // | || [O.4.2] ERR_DFM ||
#endif                                                                                                               // | || [O.4.2] END_CDM ||
// || | ---[ O.4.3: Provenance, Quad-State Twin-Rail & 8B/20B Byte Policy POD Ontology ]------------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_bytes_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_BYTES_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_BYTES_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_BYTES_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                       // | || [O.4.3] SRC_DAT ||
  OMNI_BYTES_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_BTH ||
} omnicode_bytes_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Byte Primitives resolution and gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_bytes_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_BYTES_PROCEED = 1,   /**< Nominal +1:PROCEED: full 0x0F suite, ideal cap & Rev 5 clear. */                    // | || [+1] PROCEED    ||
  OMNI_BYTES_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, step-down, or clean CT mismatch. */                     // | || [0] AWAIT       ||
  OMNI_BYTES_ROLLBACK = -1, /**< Reject -1:ROLLBACK: NULL ptr, stale rev, cap > 255B or bad mask. */                 // | || [-1] ROLLBACK   ||
  OMNI_BYTES_HALT = -2      /**< Fail-closed NULL:HALT (-2): disarmed SCRUB bit or 0/0xFFFF void. */                 // | || [NULL] HALT     ||
} omnicode_bytes_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_bytes_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_BYTES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed buffer ground & upstream 0x17 clear. */                     // | || [+1] CPI_CLEAR  ||
  OMNI_BYTES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected O.4.1 override or fallback. */                 // | || [0] CPI_CATCH   ||
  OMNI_BYTES_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on NULL pointer or over-cap. */                  // | || [-1] CPI_THROW  ||
  OMNI_BYTES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or scrub breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_bytes_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Byte Primitives policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                 // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_bytes_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_BYTES_INTERFACE_REV (bytes 0..3). */                        // | || [POD] VERSION   ||
  uint16_t copy_cap;    /**< Bounded fixed-copy capacity in [MIN_CAP..MAX_CAP] (bytes 4..5). */                      // | || [POD] COPY_CAP  ||
  uint16_t mode_mask;   /**< Active byte-security lanes in 0x08..0x0F (SCRUB mandatory, b6..7). */                   // | || [POD] MODE_MASK ||
} omnicode_bytes_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 4B byte policy, 0x17 & 0x57 baton. */                        // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_bytes_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_BYTES_INTERFACE_REV (bytes 0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t copy_cap;      /**< Resolved fixed-copy capacity in [1..255] (bytes 4..5). */                             // | || [FC] COPY_CAP   ||
  uint16_t mode_mask;     /**< Active 4-primitive byte security mode mask in 0x08..0x0F (b6..7). */                  // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;  /**< Live upstream Leaf 0..3B readiness mask (0x17 = DIA..ORD, b8). */                     // | || [FC] UP_MASK    ||
  uint8_t cfg_injected;   /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                   // | || [FC] CFG_INJ    ||
  uint8_t source;         /**< Provenance omnicode_bytes_source_t (0..3, byte 10). */                                // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/byte caliber verdict in {-2,+1} (byte 12). */                      // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 boundary-edge & Floor 0/2 seam emergence (byte 15). */                    // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 0 branch baton (0x57 on commit_ok=1, else 0). */                     // | || [FC] BATON_MSK  ||
} omnicode_bytes_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Compiled default POD initializer built from O.3 rev, O.4 ideal cap & DEF_MODE. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_BYTES_DEFAULT_CFG {OMNI_BYTES_AXIOM_REV, OMNI_BYTES_IDEAL_CAP, OMNI_BYTES_DEF_MODE}                     // | || [O.4.3] DFLT_CF ||
/** @brief Pure un-overridden in-file fallback POD initializer (Rev 5, 64B cap, mode 0x0F). */                       // | || [O.4.3] DOC_FLB ||
#define OMNI_BYTES_FALLBACK_CFG {OMNI_BYTES_AXIOM_REV, OMNI_U_CONST(64), OMNI_BYTES_MODE_ALL}                        // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Gives every Track 0 module one safe drawer of zero-dependency buffer copy, compare,    : || [O.5] HUMAN     ||
// ||   :   and memory-wipe tools that never silently drop trailing zeroes or leak secret bytes through timing.         : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 4B (Rung 4B over         : || [O.5] ENGINE    ||
// ||   :   order.h 0x17 -> 0x57): 1..255B copy clamps, mandatory 0x08 SCRUB lock & 8B/20B Twin-Rail POD cards.         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 4B); yielding across OPENING --> BODY to zero-libc byte primitives. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Libc Byte Primitives & Policy Cogs   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Copy & Fixed Eq | [B.2] Scrub, CT & Policy | [B.3] Meet & Span | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 4B zero-<string.h> buffer primitives & byte policy cogs.        | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Copy & Fixed Compare: Clamped omni_copy_cstr_fixed (B.1.1) & bounded eq/lit match (B.1.2).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Scrub, CT & Resolve : Volatile memzero/ct_eq (B.2.1) & atomic OMNI_RESTRICT resolver (B.2.2).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Span Gate    : Monotone t4_meet, bounded eval_span & protocol_status (B.3.1).         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 live byte QA bench.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] OMNI_NULL-Safe Fixed Copy & Bounded Span Equality | Z=0 COPY & COMPARE ]----------------------+ || [B.1] COPY_EQ   ||
// || | DOC: WHAT - Copies bounded C-strings with 255B copy clamp & zero-pad (B.1.1) and checks fixed slices (B.1.2).   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Replaces <string.h> cleanly while preventing uint8_t wraparound truncation when cap > 255B.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 clamps copy loop to OMNI_BYTES_COPY_ABS_MAX & wipes tail; B.1.2 checks OMNI_NULL upfront.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bounded Zero-Padded Fixed C-String Copy (uint8_t Wrap-Safe) ]-------------------------------------- | || [B.1.1] CPY_FN  ||
/** @brief Copy src into zero-padded dst[cap] (<= 255B clamp); OMNI_NULL-safe on dst/src. */                         // | || [B.1.1] DOC_CPY ||
static inline uint8_t omni_copy_cstr_fixed(char *dst, size_t cap, const char *src) OMNI_NOEXCEPT {                   // | || [B.1.1] FN_CPY  ||
  const size_t max_copy = (size_t)OMNI_BYTES_COPY_ABS_MAX;                                                           // | || [B.1.1] MAX_CPY ||
  const size_t copy_lim = OMNI_CATCH_OR(cap > max_copy, max_copy, cap);                                              // | || [B.1.1] CPY_LIM ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] CPY_I   ||
  size_t len = 0U;                                                                                                   // | || [B.1.1] CPY_LEN ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.1.1] CPY_NUL ||
    return 0U;                                                                                                       // | || [B.1.1] CPY_RT0 ||
  }                                                                                                                  // | || [B.1.1] CPY_END ||
  while ((src != OMNI_NULL) && (src[len] != '\0') && (len < copy_lim)) {                                             // | || [B.1.1] CPY_LP  ||
    dst[len] = src[len];                                                                                             // | || [B.1.1] CPY_CHR ||
    len += 1U;                                                                                                       // | || [B.1.1] CPY_INC ||
  }                                                                                                                  // | || [B.1.1] CPY_ELP ||
  for (i = len; i < cap; ++i) {                                                                                      // | || [B.1.1] CPY_ZLP ||
    dst[i] = '\0';                                                                                                   // | || [B.1.1] CPY_ZRO ||
  }                                                                                                                  // | || [B.1.1] CPY_EZL ||
  return (uint8_t)len;                                                                                             // ==| || [B.1.1] CPY_RET ||
}                                                                                                                    // | || [B.1.1] END_CPY ||
/** @brief Copy exact non-empty span src[0..len) into zero-padded dst[cap]; 0 on bad/overflow. */                    // | || [B.1.1] DOC_CSP ||
OMNI_NODISCARD static inline uint8_t omni_copy_span_fixed(                                                           // | || [B.1.1] FN_CSP1 ||
    char *dst, size_t cap, const char *src, size_t len) OMNI_NOEXCEPT {                                              // | || [B.1.1] FN_CSP2 ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] CSP_I   ||
  if ((dst == OMNI_NULL) || (cap == 0U) || (src == OMNI_NULL) || (len == 0U)                                         // | || [B.1.1] CSP_CK1 ||
      || (len > cap) || (len > (size_t)OMNI_BYTES_COPY_ABS_MAX)) {                                                   // | || [B.1.1] CSP_CK2 ||
    return 0U;                                                                                                       // | || [B.1.1] CSP_RT0 ||
  }                                                                                                                  // | || [B.1.1] CSP_ECK ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.1] CSP_LP1 ||
    dst[i] = src[i];                                                                                                 // | || [B.1.1] CSP_MOV ||
  }                                                                                                                  // | || [B.1.1] CSP_EL1 ||
  for (i = len; i < cap; ++i) {                                                                                      // | || [B.1.1] CSP_LP2 ||
    dst[i] = '\0';                                                                                                   // | || [B.1.1] CSP_PAD ||
  }                                                                                                                  // | || [B.1.1] CSP_EL2 ||
  return (uint8_t)len;                                                                                             // ==| || [B.1.1] CSP_RET ||
}                                                                                                                    // | || [B.1.1] END_CSP ||
/** @brief Non-overlapping bulk byte copy <= OMNI_BYTES_BULK_MAX_BYTES; -1 on NULL/overlap/cap. */                   // | || [B.1.1] DOC_MCP ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_memcpy_bytes(                                           // | || [B.1.1] FN_MCP1 ||
    void *dst, const void *src, size_t len) OMNI_NOEXCEPT {                                                          // | || [B.1.1] FN_MCP2 ||
  uint8_t *d = (uint8_t *)dst;                                                                                       // | || [B.1.1] MCP_D   ||
  const uint8_t *s = (const uint8_t *)src;                                                                           // | || [B.1.1] MCP_S   ||
  const uintptr_t da = (uintptr_t)dst;                                                                               // | || [B.1.1] MCP_DA  ||
  const uintptr_t sa = (uintptr_t)src;                                                                               // | || [B.1.1] MCP_SA  ||
  const uintptr_t umax = ~((uintptr_t)0U);                                                                           // | || [B.1.1] MCP_UM  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] MCP_I   ||
  OMNI_THROW_IF(len > (size_t)OMNI_BYTES_BULK_MAX_BYTES, OMNI_BYTES_ROLLBACK);                                       // | || [B.1.1] MCP_CAP ||
  if (len == 0U) { return OMNI_BYTES_AWAIT; }                                                                        // | || [B.1.1] MCP_Z0  ||
  OMNI_THROW_IF((d == OMNI_NULL) || (s == OMNI_NULL), OMNI_BYTES_ROLLBACK);                                          // | || [B.1.1] MCP_NUL ||
  OMNI_THROW_IF(((uintptr_t)len > (umax - da)) || ((uintptr_t)len > (umax - sa)),                                    // | || [B.1.1] MCP_WP1 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.1.1] MCP_WRP ||
  OMNI_THROW_IF(((da >= sa) && ((da - sa) < (uintptr_t)len))                                                         // | || [B.1.1] MCP_OV1 ||
      || ((sa >= da) && ((sa - da) < (uintptr_t)len)), OMNI_BYTES_ROLLBACK);                                         // | || [B.1.1] MCP_OV2 ||
  for (i = 0U; i < len; ++i) { d[i] = s[i]; }                                                                        // | || [B.1.1] MCP_LP  ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.1.1] MCP_OK  ||
}                                                                                                                    // | || [B.1.1] END_MCP ||
/** @brief Overlap-safe bulk byte move up to OMNI_BYTES_BULK_MAX_BYTES; -1 on NULL/wrap/cap. */                      // | || [B.1.1] DOC_MMV ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_memmove_bytes(                                          // | || [B.1.1] FN_MMV1 ||
    void *dst, const void *src, size_t len) OMNI_NOEXCEPT {                                                          // | || [B.1.1] FN_MMV2 ||
  uint8_t *d = (uint8_t *)dst;                                                                                       // | || [B.1.1] MMV_D   ||
  const uint8_t *s = (const uint8_t *)src;                                                                           // | || [B.1.1] MMV_S   ||
  const uintptr_t da = (uintptr_t)dst;                                                                               // | || [B.1.1] MMV_DA  ||
  const uintptr_t sa = (uintptr_t)src;                                                                               // | || [B.1.1] MMV_SA  ||
  const uintptr_t umax = ~((uintptr_t)0U);                                                                           // | || [B.1.1] MMV_UM  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] MMV_I   ||
  OMNI_THROW_IF(len > (size_t)OMNI_BYTES_BULK_MAX_BYTES, OMNI_BYTES_ROLLBACK);                                       // | || [B.1.1] MMV_CAP ||
  if (len == 0U) { return OMNI_BYTES_AWAIT; }                                                                        // | || [B.1.1] MMV_Z0  ||
  OMNI_THROW_IF((d == OMNI_NULL) || (s == OMNI_NULL), OMNI_BYTES_ROLLBACK);                                          // | || [B.1.1] MMV_NUL ||
  OMNI_THROW_IF(((uintptr_t)len > (umax - da)) || ((uintptr_t)len > (umax - sa)),                                    // | || [B.1.1] MMV_WP1 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.1.1] MMV_WRP ||
  if (da == sa) { return OMNI_BYTES_PROCEED; }                                                                       // | || [B.1.1] MMV_EQ  ||
  if (da < sa) {                                                                                                     // | || [B.1.1] MMV_FWD ||
    for (i = 0U; i < len; ++i) { d[i] = s[i]; }                                                                      // | || [B.1.1] MMV_L1  ||
  } else {                                                                                                           // | || [B.1.1] MMV_BWD ||
    for (i = len; i > 0U; --i) { d[i - 1U] = s[i - 1U]; }                                                            // | || [B.1.1] MMV_L2  ||
  }                                                                                                                  // | || [B.1.1] MMV_END ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.1.1] MMV_OK  ||
}                                                                                                                    // | || [B.1.1] END_MMV ||
/** @brief Bounded bulk byte fill <= OMNI_BYTES_BULK_MAX_BYTES; -1 on NULL/cap, 0 on len==0. */                      // | || [B.1.1] DOC_MST ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_memset_bytes(                                           // | || [B.1.1] FN_MST1 ||
    void *dst, uint8_t byte_val, size_t len) OMNI_NOEXCEPT {                                                         // | || [B.1.1] FN_MST2 ||
  uint8_t *d = (uint8_t *)dst;                                                                                       // | || [B.1.1] MST_D   ||
  const uintptr_t da = (uintptr_t)dst;                                                                               // | || [B.1.1] MST_DA  ||
  const uintptr_t umax = ~((uintptr_t)0U);                                                                           // | || [B.1.1] MST_UM  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] MST_I   ||
  OMNI_THROW_IF(len > (size_t)OMNI_BYTES_BULK_MAX_BYTES, OMNI_BYTES_ROLLBACK);                                       // | || [B.1.1] MST_CAP ||
  if (len == 0U) { return OMNI_BYTES_AWAIT; }                                                                        // | || [B.1.1] MST_Z0  ||
  OMNI_THROW_IF((d == OMNI_NULL) || ((uintptr_t)len > (umax - da)), OMNI_BYTES_ROLLBACK);                            // | || [B.1.1] MST_NUL ||
  for (i = 0U; i < len; ++i) { d[i] = byte_val; }                                                                    // | || [B.1.1] MST_LP  ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.1.1] MST_OK  ||
}                                                                                                                    // | || [B.1.1] END_MST ||
/** @brief Checked lexicographical byte compare writing {-1, 0, +1} into *out_cmp (atomic). */                       // | || [B.1.1] DOC_MCM ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_memcmp_bytes(                                           // | || [B.1.1] FN_MCM1 ||
    const void *a, const void *b, size_t len, int *OMNI_RESTRICT out_cmp) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_MCM2 ||
  const uint8_t *pa = (const uint8_t *)a;                                                                            // | || [B.1.1] MCM_PA  ||
  const uint8_t *pb = (const uint8_t *)b;                                                                            // | || [B.1.1] MCM_PB  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] MCM_I   ||
  OMNI_THROW_IF((out_cmp == OMNI_NULL) || (len > (size_t)OMNI_BYTES_BULK_MAX_BYTES),                                 // | || [B.1.1] MCM_C1  ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.1.1] MCM_C2  ||
  if (len == 0U) {                                                                                                   // | || [B.1.1] MCM_Z0  ||
    *out_cmp = 0;                                                                                                    // | || [B.1.1] MCM_WZ0 ||
    return OMNI_BYTES_PROCEED;                                                                                       // | || [B.1.1] MCM_RZ0 ||
  }                                                                                                                  // | || [B.1.1] MCM_EZ0 ||
  OMNI_THROW_IF((pa == OMNI_NULL) || (pb == OMNI_NULL), OMNI_BYTES_ROLLBACK);                                        // | || [B.1.1] MCM_NUL ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.1] MCM_LP  ||
    if (pa[i] != pb[i]) {                                                                                            // | || [B.1.1] MCM_DF  ||
      *out_cmp = (pa[i] < pb[i]) ? -1 : 1;                                                                           // | || [B.1.1] MCM_WR  ||
      return OMNI_BYTES_PROCEED;                                                                                     // | || [B.1.1] MCM_RET ||
    }                                                                                                                // | || [B.1.1] MCM_EDF ||
  }                                                                                                                  // | || [B.1.1] MCM_ELP ||
  *out_cmp = 0;                                                                                                      // | || [B.1.1] MCM_EQ  ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.1.1] MCM_OK  ||
}                                                                                                                    // | || [B.1.1] END_MCM ||
// || | ---[ B.1.2: General size_t Span Equality, Fixed Slice Eq & NUL-Terminated Literal Match ]---------------------- | || [B.1.2] CMP_FNS ||
/** @brief Compare two arbitrary-size byte spans of len bytes without calling <string.h>. */                         // | || [B.1.2] DOC_SEQ ||
OMNI_NODISCARD static inline bool omni_span_bytes_eq(                                                                // | || [B.1.2] FN_SEQ  ||
    const void *a,                                                                                                   // | || [B.1.2] SEQ_P1  ||
    const void *b,                                                                                                   // | || [B.1.2] SEQ_P2  ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [B.1.2] SEQ_P3  ||
  const uint8_t *pa = (const uint8_t *)a;                                                                            // | || [B.1.2] SEQ_PA  ||
  const uint8_t *pb = (const uint8_t *)b;                                                                            // | || [B.1.2] SEQ_PB  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] SEQ_I   ||
  if ((pa == OMNI_NULL) || (pb == OMNI_NULL)) {                                                                      // | || [B.1.2] SEQ_CHK ||
    return false;                                                                                                    // | || [B.1.2] SEQ_RT0 ||
  }                                                                                                                  // | || [B.1.2] SEQ_ECH ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.2] SEQ_LP  ||
    if (pa[i] != pb[i]) {                                                                                            // | || [B.1.2] SEQ_DIF ||
      return false;                                                                                                  // | || [B.1.2] SEQ_RT1 ||
    }                                                                                                                // | || [B.1.2] SEQ_EDF ||
  }                                                                                                                  // | || [B.1.2] SEQ_ELP ||
  return true;                                                                                                     // ==| || [B.1.2] SEQ_OK  ||
}                                                                                                                    // | || [B.1.2] END_SEQ ||
/** @brief Compare two uint8_t-bounded POD byte spans via omni_span_bytes_eq without <string.h>. */                  // | || [B.1.2] DOC_BEQ ||
OMNI_NODISCARD static inline bool omni_fixed_bytes_eq(                                                               // | || [B.1.2] FN_BEQ  ||
    const char *a,                                                                                                   // | || [B.1.2] BEQ_P1  ||
    uint8_t alen,                                                                                                    // | || [B.1.2] BEQ_P2  ||
    const char *b,                                                                                                   // | || [B.1.2] BEQ_P3  ||
    uint8_t blen) OMNI_NOEXCEPT {                                                                                    // | || [B.1.2] BEQ_P4  ||
  return (alen == blen) && omni_span_bytes_eq(a, b, (size_t)alen);                                                 // ==| || [B.1.2] BEQ_OK  ||
}                                                                                                                    // | || [B.1.2] END_BEQ ||
/** @brief Verify NUL-terminated literal matches fixed-length string slice cleanly. */                               // | || [B.1.2] DOC_LIT ||
OMNI_NODISCARD static inline bool omni_fixed_matches_lit(                                                            // | || [B.1.2] FN_LIT  ||
    const char *buf,                                                                                                 // | || [B.1.2] LIT_P1  ||
    uint8_t len,                                                                                                     // | || [B.1.2] LIT_P2  ||
    const char *lit) OMNI_NOEXCEPT {                                                                                 // | || [B.1.2] LIT_P3  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] LIT_I   ||
  if ((buf == OMNI_NULL) || (lit == OMNI_NULL)) {                                                                    // | || [B.1.2] LIT_NUL ||
    return false;                                                                                                    // | || [B.1.2] LIT_RT0 ||
  }                                                                                                                  // | || [B.1.2] LIT_ENL ||
  for (i = 0U; i < (size_t)len; ++i) {                                                                               // | || [B.1.2] LIT_LP  ||
    if ((lit[i] == '\0') || (buf[i] != lit[i])) {                                                                    // | || [B.1.2] LIT_CMP ||
      return false;                                                                                                  // | || [B.1.2] LIT_RT1 ||
    }                                                                                                                // | || [B.1.2] LIT_ECM ||
  }                                                                                                                  // | || [B.1.2] LIT_ELP ||
  return lit[len] == '\0';                                                                                         // ==| || [B.1.2] LIT_OK  ||
}                                                                                                                    // | || [B.1.2] END_LIT ||
/** @brief Null-safe O(N) NUL-terminated C-string byte length replacing <string.h> strlen. */                        // | || [B.1.2] DOC_SLN ||
OMNI_NODISCARD static inline size_t omni_cstr_len(const char *s) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_SLN  ||
  size_t n = 0U;                                                                                                     // | || [B.1.2] SLN_N   ||
  if (s == OMNI_NULL) {                                                                                              // | || [B.1.2] SLN_NUL ||
    return 0U;                                                                                                       // | || [B.1.2] SLN_RT0 ||
  }                                                                                                                  // | || [B.1.2] SLN_ENL ||
  while (s[n] != '\0') {                                                                                             // | || [B.1.2] SLN_LP  ||
    n += 1U;                                                                                                         // | || [B.1.2] SLN_INC ||
  }                                                                                                                  // | || [B.1.2] SLN_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] SLN_RET ||
}                                                                                                                    // | || [B.1.2] END_SLN ||
/** @brief Null-safe bounded C-string length (<= max_len) replacing <string.h> strnlen. */                           // | || [B.1.2] DOC_SNL ||
OMNI_NODISCARD static inline size_t omni_cstr_nlen(const char *s, size_t max_len) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_SNL  ||
  size_t n = 0U;                                                                                                     // | || [B.1.2] SNL_N   ||
  if (s == OMNI_NULL) {                                                                                              // | || [B.1.2] SNL_NUL ||
    return 0U;                                                                                                       // | || [B.1.2] SNL_RT0 ||
  }                                                                                                                  // | || [B.1.2] SNL_ENL ||
  while ((n < max_len) && (s[n] != '\0')) {                                                                          // | || [B.1.2] SNL_LP  ||
    n += 1U;                                                                                                         // | || [B.1.2] SNL_INC ||
  }                                                                                                                  // | || [B.1.2] SNL_ELP ||
  return n;                                                                                                        // ==| || [B.1.2] SNL_RET ||
}                                                                                                                    // | || [B.1.2] END_SNL ||
/** @brief Locate first byte target in buf[0..len); writes *out_idx strictly on hit (memchr). */                     // | || [B.1.2] DOC_FBY ||
OMNI_NODISCARD static inline bool omni_span_find_byte(                                                               // | || [B.1.2] FN_FBY1 ||
    const void *buf, size_t len, uint8_t target, size_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_FBY2 ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.1.2] FBY_P   ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] FBY_I   ||
  if ((p == OMNI_NULL) || (out_idx == OMNI_NULL)) {                                                                  // | || [B.1.2] FBY_NUL ||
    return false;                                                                                                    // | || [B.1.2] FBY_F1  ||
  }                                                                                                                  // | || [B.1.2] FBY_EN  ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.2] FBY_LP  ||
    if (p[i] == target) {                                                                                            // | || [B.1.2] FBY_HIT ||
      *out_idx = i;                                                                                                  // | || [B.1.2] FBY_WR  ||
      return true;                                                                                                   // | || [B.1.2] FBY_OK  ||
    }                                                                                                                // | || [B.1.2] FBY_EH  ||
  }                                                                                                                  // | || [B.1.2] FBY_ELP ||
  return false;                                                                                                    // ==| || [B.1.2] FBY_RET ||
}                                                                                                                    // | || [B.1.2] END_FBY ||
/** @brief Locate first non-empty needle span inside hay; writes *out_idx strictly on hit. */                        // | || [B.1.2] DOC_FSP ||
OMNI_NODISCARD static inline bool omni_span_find_span(                                                               // | || [B.1.2] FN_FSP1 ||
    const void *hay, size_t hay_len, const void *needle, size_t needle_len,                                          // | || [B.1.2] FN_FSP2 ||
    size_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                                                   // | || [B.1.2] FN_FSP3 ||
  const uint8_t *ph = (const uint8_t *)hay;                                                                          // | || [B.1.2] FSP_PH  ||
  const uint8_t *pn = (const uint8_t *)needle;                                                                       // | || [B.1.2] FSP_PN  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] FSP_I   ||
  if ((ph == OMNI_NULL) || (pn == OMNI_NULL) || (out_idx == OMNI_NULL) || (needle_len == 0U)                         // | || [B.1.2] FSP_CK1 ||
      || (hay_len < needle_len)) {                                                                                   // | || [B.1.2] FSP_CK2 ||
    return false;                                                                                                    // | || [B.1.2] FSP_F1  ||
  }                                                                                                                  // | || [B.1.2] FSP_ECK ||
  for (i = 0U; i <= (hay_len - needle_len); ++i) {                                                                   // | || [B.1.2] FSP_LP  ||
    if ((ph[i] == pn[0]) && omni_span_bytes_eq(ph + i, pn, needle_len)) {                                            // | || [B.1.2] FSP_HIT ||
      *out_idx = i;                                                                                                  // | || [B.1.2] FSP_WR  ||
      return true;                                                                                                   // | || [B.1.2] FSP_OK  ||
    }                                                                                                                // | || [B.1.2] FSP_EH  ||
  }                                                                                                                  // | || [B.1.2] FSP_ELP ||
  return false;                                                                                                    // ==| || [B.1.2] FSP_RET ||
}                                                                                                                    // | || [B.1.2] END_FSP ||
/** @brief Return true when ch is ASCII horizontal whitespace (' ', '\t', or '\r'). */                               // | || [B.1.2] DOC_HSP ||
OMNI_NODISCARD static inline bool omni_is_ascii_hspace(char ch) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_HSP  ||
  return (ch == (char)OMNI_BYTES_ASCII_SPACE) || (ch == (char)OMNI_BYTES_ASCII_TAB)                                  // | || [B.1.2] HSP_A   ||
      || (ch == (char)OMNI_BYTES_ASCII_CR);                                                                        // ==| || [B.1.2] HSP_B   ||
}                                                                                                                    // | || [B.1.2] END_HSP ||
/** @brief Trim leading/trailing ASCII horizontal whitespace into [*out_lo, *out_hi) atomically. */                  // | || [B.1.2] DOC_TRM ||
OMNI_NODISCARD static inline bool omni_trim_ascii_span(                                                              // | || [B.1.2] FN_TRM1 ||
    const char *ptr, size_t len, size_t *OMNI_RESTRICT out_lo,                                                       // | || [B.1.2] FN_TRM2 ||
    size_t *OMNI_RESTRICT out_hi) OMNI_NOEXCEPT {                                                                    // | || [B.1.2] FN_TRM3 ||
  size_t lo = 0U;                                                                                                    // | || [B.1.2] TRM_LO  ||
  size_t hi = len;                                                                                                   // | || [B.1.2] TRM_HI  ||
  if ((out_lo == OMNI_NULL) || (out_hi == OMNI_NULL) || ((len > 0U) && (ptr == OMNI_NULL))) {                        // | || [B.1.2] TRM_CK  ||
    return false;                                                                                                    // | || [B.1.2] TRM_F1  ||
  }                                                                                                                  // | || [B.1.2] TRM_ECK ||
  while ((lo < hi) && omni_is_ascii_hspace(ptr[lo])) {                                                               // | || [B.1.2] TRM_LP1 ||
    lo += 1U;                                                                                                        // | || [B.1.2] TRM_INC ||
  }                                                                                                                  // | || [B.1.2] TRM_EL1 ||
  while ((hi > lo) && omni_is_ascii_hspace(ptr[hi - 1U])) {                                                          // | || [B.1.2] TRM_LP2 ||
    hi -= 1U;                                                                                                        // | || [B.1.2] TRM_DEC ||
  }                                                                                                                  // | || [B.1.2] TRM_EL2 ||
  *out_lo = lo;                                                                                                      // | || [B.1.2] TRM_WLO ||
  *out_hi = hi;                                                                                                      // | || [B.1.2] TRM_WHI ||
  return true;                                                                                                     // ==| || [B.1.2] TRM_RET ||
}                                                                                                                    // | || [B.1.2] END_TRM ||
/** @brief Return true when ch is ASCII whitespace (' ', '\t', '\r', or '\n'). */                                    // | || [B.1.2] DOC_WSP ||
OMNI_NODISCARD static inline bool omni_is_ascii_ws(char ch) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_WSP  ||
  return omni_is_ascii_hspace(ch) || (ch == (char)OMNI_BYTES_ASCII_LF);                                            // ==| || [B.1.2] WSP_RET ||
}                                                                                                                    // | || [B.1.2] END_WSP ||
/** @brief Trim leading/trailing ASCII whitespace (' ','\t','\r','\n') into [*out_lo, *out_hi). */                   // | || [B.1.2] DOC_TWS ||
OMNI_NODISCARD static inline bool omni_trim_ascii_ws_span(                                                           // | || [B.1.2] FN_TWS1 ||
    const char *ptr, size_t len, size_t *OMNI_RESTRICT out_lo,                                                       // | || [B.1.2] FN_TWS2 ||
    size_t *OMNI_RESTRICT out_hi) OMNI_NOEXCEPT {                                                                    // | || [B.1.2] FN_TWS3 ||
  size_t lo = 0U;                                                                                                    // | || [B.1.2] TWS_LO  ||
  size_t hi = len;                                                                                                   // | || [B.1.2] TWS_HI  ||
  if ((out_lo == OMNI_NULL) || (out_hi == OMNI_NULL) || ((len > 0U) && (ptr == OMNI_NULL))) {                        // | || [B.1.2] TWS_CK  ||
    return false;                                                                                                    // | || [B.1.2] TWS_F1  ||
  }                                                                                                                  // | || [B.1.2] TWS_ECK ||
  while ((lo < hi) && omni_is_ascii_ws(ptr[lo])) { lo += 1U; }                                                       // | || [B.1.2] TWS_LP1 ||
  while ((hi > lo) && omni_is_ascii_ws(ptr[hi - 1U])) { hi -= 1U; }                                                  // | || [B.1.2] TWS_LP2 ||
  *out_lo = lo;                                                                                                      // | || [B.1.2] TWS_WLO ||
  *out_hi = hi;                                                                                                      // | || [B.1.2] TWS_WHI ||
  return true;                                                                                                     // ==| || [B.1.2] TWS_RET ||
}                                                                                                                    // | || [B.1.2] END_TWS ||
/** @brief Return true when ch is an ASCII decimal digit in ['0'..'9']. */                                           // | || [B.1.2] DOC_DIG ||
OMNI_NODISCARD static inline bool omni_is_ascii_digit(char ch) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_DIG  ||
  return (ch >= '0') && (ch <= '9');                                                                               // ==| || [B.1.2] DIG_RET ||
}                                                                                                                    // | || [B.1.2] END_DIG ||
/** @brief Write val as exact width [1..10] zero-padded ASCII digits; atomic on overflow/NULL. */                    // | || [B.1.2] DOC_DWF ||
OMNI_NODISCARD static inline bool omni_dec_write_fixed_u32(                                                          // | || [B.1.2] FN_DWF1 ||
    char *OMNI_RESTRICT dst, size_t width, uint32_t val) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_DWF2 ||
  char tmp[OMNI_BYTES_DEC_U32_MAX_DIGITS];                                                                           // | || [B.1.2] DWF_TMP ||
  size_t i = width;                                                                                                  // | || [B.1.2] DWF_I   ||
  if ((dst == OMNI_NULL) || (width == 0U) || (width > (size_t)OMNI_BYTES_DEC_U32_MAX_DIGITS)) {                      // | || [B.1.2] DWF_CHK ||
    return false;                                                                                                    // | || [B.1.2] DWF_BAD ||
  }                                                                                                                  // | || [B.1.2] DWF_ECK ||
  while (i > 0U) {                                                                                                   // | || [B.1.2] DWF_LP  ||
    --i;                                                                                                             // | || [B.1.2] DWF_DEC ||
    tmp[i] = (char)((unsigned int)'0' + (unsigned int)(val % (uint32_t)OMNI_BYTES_DEC_BASE));                        // | || [B.1.2] DWF_CH  ||
    val /= (uint32_t)OMNI_BYTES_DEC_BASE;                                                                            // | || [B.1.2] DWF_DIV ||
  }                                                                                                                  // | || [B.1.2] DWF_ELP ||
  if (val != 0U) { return false; }                                                                                   // | || [B.1.2] DWF_OVF ||
  for (i = 0U; i < width; ++i) { dst[i] = tmp[i]; }                                                                  // | || [B.1.2] DWF_CPY ||
  return true;                                                                                                     // ==| || [B.1.2] DWF_OK  ||
}                                                                                                                    // | || [B.1.2] END_DWF ||
/** @brief Parse exact width [1..10] strict ASCII decimal digits into *out_val (atomic). */                          // | || [B.1.2] DOC_DPF ||
OMNI_NODISCARD static inline bool omni_dec_parse_fixed_u32(                                                          // | || [B.1.2] FN_DPF1 ||
    const char *src, size_t width, uint32_t *OMNI_RESTRICT out_val) OMNI_NOEXCEPT {                                  // | || [B.1.2] FN_DPF2 ||
  uint32_t acc = 0U;                                                                                                 // | || [B.1.2] DPF_ACC ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] DPF_I   ||
  if ((src == OMNI_NULL) || (out_val == OMNI_NULL) || (width == 0U)                                                  // | || [B.1.2] DPF_CK1 ||
      || (width > (size_t)OMNI_BYTES_DEC_U32_MAX_DIGITS)) {                                                          // | || [B.1.2] DPF_CK2 ||
    return false;                                                                                                    // | || [B.1.2] DPF_BAD ||
  }                                                                                                                  // | || [B.1.2] DPF_ECK ||
  for (i = 0U; i < width; ++i) {                                                                                     // | || [B.1.2] DPF_LP  ||
    uint32_t dig = 0U;                                                                                               // | || [B.1.2] DPF_DIG ||
    if (!omni_is_ascii_digit(src[i])) { return false; }                                                              // | || [B.1.2] DPF_DG  ||
    dig = (uint32_t)((unsigned char)src[i] - (unsigned char)'0');                                                    // | || [B.1.2] DPF_SUB ||
    if ((acc > (uint32_t)OMNI_BYTES_U32_MAX_DIV10)                                                                   // | || [B.1.2] DPF_OV1 ||
        || ((acc == (uint32_t)OMNI_BYTES_U32_MAX_DIV10)                                                              // | || [B.1.2] DPF_OV2 ||
            && (dig > (uint32_t)OMNI_BYTES_U32_MAX_MOD10))) {                                                        // | || [B.1.2] DPF_OV3 ||
      return false;                                                                                                  // | || [B.1.2] DPF_OVR ||
    }                                                                                                                // | || [B.1.2] DPF_EOV ||
    acc = (acc * (uint32_t)OMNI_BYTES_DEC_BASE) + dig;                                                               // | || [B.1.2] DPF_MUL ||
  }                                                                                                                  // | || [B.1.2] DPF_ELP ||
  *out_val = acc;                                                                                                    // | || [B.1.2] DPF_WR  ||
  return true;                                                                                                     // ==| || [B.1.2] DPF_OK  ||
}                                                                                                                    // | || [B.1.2] END_DPF ||
/** @brief Write uint64_t as 1..20 ASCII decimal digits into dst[0..cap) (zero NUL; atomic). */                      // | || [B.1.2] DOC_DW6 ||
OMNI_NODISCARD static inline bool omni_dec_write_u64(                                                                // | || [B.1.2] FN_DW61 ||
    char *OMNI_RESTRICT dst, size_t cap, uint64_t val,                                                               // | || [B.1.2] FN_DW62 ||
    size_t *OMNI_RESTRICT out_len) OMNI_NOEXCEPT {                                                                   // | || [B.1.2] FN_DW63 ||
  char rev[OMNI_BYTES_DEC_U64_MAX_DIGITS];                                                                           // | || [B.1.2] DW6_REV ||
  size_t n = 0U;                                                                                                     // | || [B.1.2] DW6_N   ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] DW6_I   ||
  if ((dst == OMNI_NULL) || (out_len == OMNI_NULL) || (cap == 0U)) { return false; }                                 // | || [B.1.2] DW6_NUL ||
  if (val == 0U) {                                                                                                   // | || [B.1.2] DW6_Z0  ||
    rev[0] = '0';                                                                                                    // | || [B.1.2] DW6_ZW  ||
    n = 1U;                                                                                                          // | || [B.1.2] DW6_ZN  ||
  } else {                                                                                                           // | || [B.1.2] DW6_EL  ||
    while ((val > 0U) && (n < (size_t)OMNI_BYTES_DEC_U64_MAX_DIGITS)) {                                              // | || [B.1.2] DW6_LP  ||
      rev[n] = (char)((unsigned int)'0' + (unsigned int)(val % (uint64_t)OMNI_BYTES_DEC_BASE));                      // | || [B.1.2] DW6_DG  ||
      val /= (uint64_t)OMNI_BYTES_DEC_BASE;                                                                          // | || [B.1.2] DW6_DIV ||
      n += 1U;                                                                                                       // | || [B.1.2] DW6_INC ||
    }                                                                                                                // | || [B.1.2] DW6_ELP ||
  }                                                                                                                  // | || [B.1.2] DW6_EZ  ||
  if (n > cap) { return false; }                                                                                     // | || [B.1.2] DW6_CAP ||
  for (i = 0U; i < n; ++i) { dst[i] = rev[(n - 1U) - i]; }                                                           // | || [B.1.2] DW6_CPY ||
  *out_len = n;                                                                                                      // | || [B.1.2] DW6_WL  ||
  return true;                                                                                                     // ==| || [B.1.2] DW6_OK  ||
}                                                                                                                    // | || [B.1.2] END_DW6 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Volatile Scrub, Constant-Time Compare & Policy Resolver | Z=0 SECURITY SURFACE ]------------+ || [B.2] SCRUB_CT  ||
// || | DOC: WHAT - Wipes stack buffers via volatile stores & compares CT spans (B.2.1); resolves 8B policy cards (B22).| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: disarming 0x08 SCRUB halts (-2) & faults never mutate caller sinks. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 uses order.h write/read_once + launder + barrier; B.2.2 validates before OMNI_RESTRICT writes.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Fast Non-Volatile Zero, Volatile Zero Scrub & Branchless Constant-Time Compare ]------------------  | || [B.2.1] SEC_FNS ||
/** @brief Fast non-volatile zero-fill for non-secret PODs & cursors replacing memset(..., 0, n). */                 // | || [B.2.1] DOC_ZB  ||
static inline void omni_zero_bytes(void *dst, size_t cap) OMNI_NOEXCEPT {                                            // | || [B.2.1] FN_ZB   ||
  uint8_t *p = (uint8_t *)dst;                                                                                       // | || [B.2.1] ZB_PTR  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] ZB_I    ||
  if (p == OMNI_NULL) {                                                                                              // | || [B.2.1] ZB_NULL ||
    return;                                                                                                          // | || [B.2.1] ZB_RET  ||
  }                                                                                                                  // | || [B.2.1] ZB_ENUL ||
  for (i = 0U; i < cap; ++i) {                                                                                       // | || [B.2.1] ZB_LOOP ||
    p[i] = 0U;                                                                                                       // | || [B.2.1] ZB_CLR  ||
  }                                                                                                                  // | || [B.2.1] ZB_ELP  ||
}                                                                                                                    // | || [B.2.1] END_ZB  ||
/** @brief Scrub cap bytes at dst via order.h write_once_u8 + compiler barrier (no dead-store). */                   // | || [B.2.1] DOC_ZM  ||
static inline void omni_memzero_fixed(void *dst, size_t cap) OMNI_NOEXCEPT {                                         // | || [B.2.1] FN_ZM   ||
  uint8_t *p = (uint8_t *)dst;                                                                                       // | || [B.2.1] ZM_PTR  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] ZM_I    ||
  if (p == OMNI_NULL) {                                                                                              // | || [B.2.1] ZM_NULL ||
    return;                                                                                                          // | || [B.2.1] ZM_RET  ||
  }                                                                                                                  // | || [B.2.1] ZM_ENUL ||
  for (i = 0U; i < cap; ++i) {                                                                                       // | || [B.2.1] ZM_LOOP ||
    omni_write_once_u8(&p[i], 0U);                                                                                   // | || [B.2.1] ZM_CLR  ||
  }                                                                                                                  // | || [B.2.1] ZM_ELP  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] ZM_BAR  ||
}                                                                                                                    // | || [B.2.1] END_ZM  ||
/** @brief Compare two uint8_t buffers in constant time via read_once_u8 + order_launder_u8. */                      // | || [B.2.1] DOC_CT  ||
OMNI_NODISCARD static inline bool omni_ct_bytes_eq(                                                                  // | || [B.2.1] FN_CT   ||
    const uint8_t *a,                                                                                                // | || [B.2.1] CT_P1   ||
    const uint8_t *b,                                                                                                // | || [B.2.1] CT_P2   ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [B.2.1] CT_P3   ||
  uint8_t diff = 0U;                                                                                                 // | || [B.2.1] CT_DIFF ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] CT_I    ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.2.1] CT_NULL ||
    return false;                                                                                                    // | || [B.2.1] CT_RET0 ||
  }                                                                                                                  // | || [B.2.1] CT_ENUL ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2.1] CT_LOOP ||
    const uint8_t bx = (uint8_t)(omni_read_once_u8(&a[i]) ^ omni_read_once_u8(&b[i]));                               // | || [B.2.1] CT_RD   ||
    diff = (uint8_t)(diff | bx);                                                                                     // | || [B.2.1] CT_XOR  ||
  }                                                                                                                  // | || [B.2.1] CT_ELP  ||
  diff = omni_order_launder_u8(diff);                                                                                // | || [B.2.1] CT_LND  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] CT_BAR  ||
  return diff == 0U;                                                                                               // ==| || [B.2.1] CT_RET  ||
}                                                                                                                    // | || [B.2.1] END_CT  ||
/** @brief Constant-time all-zero check via read_once_u8 + order_launder_u8 (empty -> true). */                      // | || [B.2.1] DOC_CZ  ||
OMNI_NODISCARD static inline bool omni_ct_is_zero(                                                                   // | || [B.2.1] FN_CZ1  ||
    const void *buf, size_t len) OMNI_NOEXCEPT {                                                                     // | || [B.2.1] FN_CZ2  ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.2.1] CZ_PTR  ||
  uint8_t acc = 0U;                                                                                                  // | || [B.2.1] CZ_ACC  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] CZ_I    ||
  if (len == 0U) {                                                                                                   // | || [B.2.1] CZ_Z0   ||
    return true;                                                                                                     // | || [B.2.1] CZ_Z0R  ||
  }                                                                                                                  // | || [B.2.1] CZ_EZ0  ||
  if (p == OMNI_NULL) {                                                                                              // | || [B.2.1] CZ_NUL  ||
    return false;                                                                                                    // | || [B.2.1] CZ_NR   ||
  }                                                                                                                  // | || [B.2.1] CZ_ENL  ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2.1] CZ_LP   ||
    acc = (uint8_t)(acc | omni_read_once_u8(&p[i]));                                                                 // | || [B.2.1] CZ_OR   ||
  }                                                                                                                  // | || [B.2.1] CZ_ELP  ||
  acc = omni_order_launder_u8(acc);                                                                                  // | || [B.2.1] CZ_LND  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] CZ_BAR  ||
  return acc == 0U;                                                                                                // ==| || [B.2.1] CZ_RET  ||
}                                                                                                                    // | || [B.2.1] END_CZ  ||
/** @brief Branchless constant-time strict-lowercase hex nibble decode ('0'..'9','a'..'f'). */                       // | || [B.2.1] DOC_HL  ||
OMNI_NODISCARD static inline bool omni_hex_decode_lower_nibble(                                                      // | || [B.2.1] FN_HL1  ||
    uint8_t ch, uint8_t *OMNI_RESTRICT out_nib) OMNI_NOEXCEPT {                                                      // | || [B.2.1] FN_HL2  ||
  const uint32_t c = (uint32_t)omni_order_launder_u8(ch);                                                            // | || [B.2.1] HL_C    ||
  const unsigned int s31 = (unsigned int)OMNI_BYTES_U32_SIGN_SHIFT;                                                  // | || [B.2.1] HL_S31  ||
  const uint32_t abase = (uint32_t)OMNI_BYTES_HEX_ALPHA_BASE;                                                        // | || [B.2.1] HL_A10  ||
  const uint32_t in_d = (~((c - (uint32_t)'0') | ((uint32_t)'9' - c))) >> s31;                                       // | || [B.2.1] HL_ID   ||
  const uint32_t in_lo = (~((c - (uint32_t)'a') | ((uint32_t)'f' - c))) >> s31;                                      // | || [B.2.1] HL_IL   ||
  const uint8_t m_d = (uint8_t)((in_d ^ 1U) - 1U);                                                                   // | || [B.2.1] HL_MD   ||
  const uint8_t m_lo = (uint8_t)((in_lo ^ 1U) - 1U);                                                                 // | || [B.2.1] HL_ML   ||
  const uint8_t val = (uint8_t)((m_d & (uint8_t)(c - (uint32_t)'0'))                                                 // | || [B.2.1] HL_V1   ||
      | (m_lo & (uint8_t)((c - (uint32_t)'a') + abase)));                                                            // | || [B.2.1] HL_V2   ||
  const uint8_t valid = omni_order_launder_u8((uint8_t)((in_d | in_lo) & 1U));                                       // | || [B.2.1] HL_VLD  ||
  if ((out_nib == OMNI_NULL) || (valid == 0U)) {                                                                     // | || [B.2.1] HL_BAD  ||
    return false;                                                                                                    // | || [B.2.1] HL_BR   ||
  }                                                                                                                  // | || [B.2.1] HL_EBD  ||
  *out_nib = val;                                                                                                    // | || [B.2.1] HL_WR   ||
  return true;                                                                                                     // ==| || [B.2.1] HL_OK   ||
}                                                                                                                    // | || [B.2.1] END_HL  ||
/** @brief Branchless constant-time hex nibble decode ('0'..'9', 'a'..'f', 'A'..'F'). */                             // | || [B.2.1] DOC_HD  ||
OMNI_NODISCARD static inline bool omni_hex_decode_nibble(                                                            // | || [B.2.1] FN_HD1  ||
    uint8_t ch, uint8_t *OMNI_RESTRICT out_nib) OMNI_NOEXCEPT {                                                      // | || [B.2.1] FN_HD2  ||
  const uint32_t c = (uint32_t)omni_order_launder_u8(ch);                                                            // | || [B.2.1] HD_C    ||
  const unsigned int s31 = (unsigned int)OMNI_BYTES_U32_SIGN_SHIFT;                                                  // | || [B.2.1] HD_S31  ||
  const uint32_t abase = (uint32_t)OMNI_BYTES_HEX_ALPHA_BASE;                                                        // | || [B.2.1] HD_A10  ||
  const uint32_t in_d = (~((c - (uint32_t)'0') | ((uint32_t)'9' - c))) >> s31;                                       // | || [B.2.1] HD_ID   ||
  const uint32_t in_lo = (~((c - (uint32_t)'a') | ((uint32_t)'f' - c))) >> s31;                                      // | || [B.2.1] HD_IL   ||
  const uint32_t in_hi = (~((c - (uint32_t)'A') | ((uint32_t)'F' - c))) >> s31;                                      // | || [B.2.1] HD_IH   ||
  const uint8_t m_d = (uint8_t)((in_d ^ 1U) - 1U);                                                                   // | || [B.2.1] HD_MD   ||
  const uint8_t m_lo = (uint8_t)((in_lo ^ 1U) - 1U);                                                                 // | || [B.2.1] HD_ML   ||
  const uint8_t m_hi = (uint8_t)((in_hi ^ 1U) - 1U);                                                                 // | || [B.2.1] HD_MH   ||
  const uint8_t val = (uint8_t)((m_d & (uint8_t)(c - (uint32_t)'0'))                                                 // | || [B.2.1] HD_V1   ||
      | (m_lo & (uint8_t)((c - (uint32_t)'a') + abase))                                                              // | || [B.2.1] HD_V2   ||
      | (m_hi & (uint8_t)((c - (uint32_t)'A') + abase)));                                                            // | || [B.2.1] HD_V3   ||
  const uint8_t valid = omni_order_launder_u8((uint8_t)((in_d | in_lo | in_hi) & 1U));                               // | || [B.2.1] HD_VLD  ||
  if ((out_nib == OMNI_NULL) || (valid == 0U)) {                                                                     // | || [B.2.1] HD_BAD  ||
    return false;                                                                                                    // | || [B.2.1] HD_BR   ||
  }                                                                                                                  // | || [B.2.1] HD_EBD  ||
  *out_nib = val;                                                                                                    // | || [B.2.1] HD_WR   ||
  return true;                                                                                                     // ==| || [B.2.1] HD_OK   ||
}                                                                                                                    // | || [B.2.1] END_HD  ||
/** @brief Encode one byte into 2 lowercase ASCII hex digits via omni_index_nospec(..., 16). */                      // | || [B.2.1] DOC_HE  ||
OMNI_NODISCARD static inline bool omni_hex_encode_byte_lower(                                                        // | || [B.2.1] FN_HE1  ||
    uint8_t byte_val, char *OMNI_RESTRICT out2) OMNI_NOEXCEPT {                                                      // | || [B.2.1] FN_HE2  ||
  static const char k_hex[OMNI_BYTES_HEX_LUT_LEN] = {                                                                // | || [B.2.1] HE_LUT1 ||
      '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f'};                               // | || [B.2.1] HE_LUT2 ||
  const size_t hi_i = omni_index_nospec(                                                                             // | || [B.2.1] HE_HI1  ||
      (size_t)((byte_val >> OMNI_BYTES_HEX_NIB_SHIFT) & OMNI_BYTES_HEX_NIB_MASK),                                    // | || [B.2.1] HE_HI2  ||
      (size_t)OMNI_BYTES_HEX_LUT_LEN);                                                                               // | || [B.2.1] HE_HI3  ||
  const size_t lo_i = omni_index_nospec(                                                                             // | || [B.2.1] HE_LO1  ||
      (size_t)(byte_val & OMNI_BYTES_HEX_NIB_MASK), (size_t)OMNI_BYTES_HEX_LUT_LEN);                                 // | || [B.2.1] HE_LO2  ||
  if (out2 == OMNI_NULL) {                                                                                           // | || [B.2.1] HE_NUL  ||
    return false;                                                                                                    // | || [B.2.1] HE_NR   ||
  }                                                                                                                  // | || [B.2.1] HE_ENL  ||
  out2[0] = k_hex[hi_i];                                                                                             // | || [B.2.1] HE_W0   ||
  out2[1] = k_hex[lo_i];                                                                                             // | || [B.2.1] HE_W1   ||
  return true;                                                                                                     // ==| || [B.2.1] HE_OK   ||
}                                                                                                                    // | || [B.2.1] END_HE  ||
/** @brief Deterministic 3-way unsigned-byte comparator (-1, 0, +1) over two spans. */                               // | || [B.2.1] DOC_SCM ||
OMNI_NODISCARD static inline int8_t omni_span_bytes_cmp(                                                             // | || [B.2.1] FN_SCM1 ||
    const void *a, size_t a_len, const void *b, size_t b_len) OMNI_NOEXCEPT {                                        // | || [B.2.1] FN_SCM2 ||
  const uint8_t *pa = (const uint8_t *)a;                                                                            // | || [B.2.1] SCM_PA  ||
  const uint8_t *pb = (const uint8_t *)b;                                                                            // | || [B.2.1] SCM_PB  ||
  const size_t n = (a_len < b_len) ? a_len : b_len;                                                                  // | || [B.2.1] SCM_N   ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] SCM_I   ||
  if ((a_len == 0U) && (b_len == 0U)) { return (int8_t)0; }                                                          // | || [B.2.1] SCM_Z0  ||
  if ((pa == OMNI_NULL) && (pb == OMNI_NULL)) {                                                                      // | || [B.2.1] SCM_NN  ||
    if (a_len < b_len) { return (int8_t)-1; }                                                                        // | || [B.2.1] SCM_NL  ||
    if (a_len > b_len) { return (int8_t)1; }                                                                         // | || [B.2.1] SCM_NG  ||
    return (int8_t)0;                                                                                                // | || [B.2.1] SCM_NE  ||
  }                                                                                                                  // | || [B.2.1] SCM_ENN ||
  if ((pa == OMNI_NULL) && (a_len > 0U)) { return (int8_t)-1; }                                                      // | || [B.2.1] SCM_AN  ||
  if ((pb == OMNI_NULL) && (b_len > 0U)) { return (int8_t)1; }                                                       // | || [B.2.1] SCM_BN  ||
  for (i = 0U; i < n; ++i) {                                                                                         // | || [B.2.1] SCM_LP  ||
    if (pa[i] < pb[i]) { return (int8_t)-1; }                                                                        // | || [B.2.1] SCM_LT  ||
    if (pa[i] > pb[i]) { return (int8_t)1; }                                                                         // | || [B.2.1] SCM_GT  ||
  }                                                                                                                  // | || [B.2.1] SCM_ELP ||
  if (a_len < b_len) { return (int8_t)-1; }                                                                          // | || [B.2.1] SCM_LL  ||
  if (a_len > b_len) { return (int8_t)1; }                                                                           // | || [B.2.1] SCM_LG  ||
  return (int8_t)0;                                                                                                // ==| || [B.2.1] SCM_EQ  ||
}                                                                                                                    // | || [B.2.1] END_SCM ||
/** @brief Return true iff byte span [buf, buf_len) begins with prefix [pfx, pfx_len). */                            // | || [B.2.1] DOC_SW  ||
OMNI_NODISCARD static inline bool omni_span_starts_with(                                                             // | || [B.2.1] FN_SW1  ||
    const void *buf, size_t buf_len, const void *pfx, size_t pfx_len) OMNI_NOEXCEPT {                                // | || [B.2.1] FN_SW2  ||
  if (pfx_len == 0U) { return (buf != OMNI_NULL) || (buf_len == 0U); }                                               // | || [B.2.1] SW_Z0   ||
  if ((buf == OMNI_NULL) || (pfx == OMNI_NULL) || (pfx_len > buf_len)) { return false; }                             // | || [B.2.1] SW_BAD  ||
  return omni_span_bytes_eq(buf, pfx, pfx_len);                                                                    // ==| || [B.2.1] SW_RET  ||
}                                                                                                                    // | || [B.2.1] END_SW  ||
/** @brief Return true iff byte span [buf, buf_len) ends with suffix [sfx, sfx_len). */                              // | || [B.2.1] DOC_EW  ||
OMNI_NODISCARD static inline bool omni_span_ends_with(                                                               // | || [B.2.1] FN_EW1  ||
    const void *buf, size_t buf_len, const void *sfx, size_t sfx_len) OMNI_NOEXCEPT {                                // | || [B.2.1] FN_EW2  ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.2.1] EW_P    ||
  if (sfx_len == 0U) { return (buf != OMNI_NULL) || (buf_len == 0U); }                                               // | || [B.2.1] EW_Z0   ||
  if ((buf == OMNI_NULL) || (sfx == OMNI_NULL) || (sfx_len > buf_len)) { return false; }                             // | || [B.2.1] EW_BAD  ||
  return omni_span_bytes_eq(p + (buf_len - sfx_len), sfx, sfx_len);                                                // ==| || [B.2.1] EW_RET  ||
}                                                                                                                    // | || [B.2.1] END_EW  ||
/** @brief Encode src[0..src_len) into 2*src_len lowercase ASCII hex chars (no extra NUL). */                        // | || [B.2.1] DOC_HEB ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_hex_encode_bytes_lower(                                 // | || [B.2.1] FN_HEB1 ||
    const uint8_t *src, size_t src_len, char *OMNI_RESTRICT dst, size_t dst_cap) OMNI_NOEXCEPT {                     // | || [B.2.1] FN_HEB2 ||
  const size_t cpb = (size_t)OMNI_BYTES_HEX_CHARS_PER_BYTE;                                                          // | || [B.2.1] HEB_CPB ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] HEB_I   ||
  if (src_len == 0U) { return OMNI_BYTES_PROCEED; }                                                                  // | || [B.2.1] HEB_Z0  ||
  OMNI_TRIPWIRE_GATE((src != OMNI_NULL) && (dst != OMNI_NULL), OMNI_BYTES_HALT);                                     // | || [B.2.1] HEB_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] HEB_CK1 ||
      (src_len > (size_t)OMNI_BYTES_SPAN_ABS_MAX) || (dst_cap < (src_len * cpb)),                                    // | || [B.2.1] HEB_CK2 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.2.1] HEB_RBK ||
  for (i = 0U; i < src_len; ++i) {                                                                                   // | || [B.2.1] HEB_LP  ||
    if (!omni_hex_encode_byte_lower(src[i], dst + (i * cpb))) {                                                      // | || [B.2.1] HEB_WR  ||
      return OMNI_BYTES_ROLLBACK;                                                                                    // | || [B.2.1] HEB_WRB ||
    }                                                                                                                // | || [B.2.1] HEB_EWR ||
  }                                                                                                                  // | || [B.2.1] HEB_ELP ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.2.1] HEB_OK  ||
}                                                                                                                    // | || [B.2.1] END_HEB ||
/** @brief Validate-before-write lowercase hex decoder: 2*N ASCII hex chars -> N raw bytes. */                       // | || [B.2.1] DOC_HDB ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_hex_decode_bytes_lower(                                 // | || [B.2.1] FN_HDB1 ||
    const char *src, size_t src_hex_len, uint8_t *OMNI_RESTRICT dst, size_t dst_cap) OMNI_NOEXCEPT {                 // | || [B.2.1] FN_HDB2 ||
  const size_t cpb = (size_t)OMNI_BYTES_HEX_CHARS_PER_BYTE;                                                          // | || [B.2.1] HDB_CPB ||
  size_t byte_len = 0U;                                                                                              // | || [B.2.1] HDB_BL  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] HDB_I   ||
  uint8_t hi = 0U;                                                                                                   // | || [B.2.1] HDB_HI  ||
  uint8_t lo = 0U;                                                                                                   // | || [B.2.1] HDB_LO  ||
  if (src_hex_len == 0U) { return OMNI_BYTES_PROCEED; }                                                              // | || [B.2.1] HDB_Z0  ||
  OMNI_TRIPWIRE_GATE((src != OMNI_NULL) && (dst != OMNI_NULL), OMNI_BYTES_HALT);                                     // | || [B.2.1] HDB_HLT ||
  byte_len = src_hex_len / cpb;                                                                                      // | || [B.2.1] HDB_LEN ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] HDB_CK1 ||
      ((src_hex_len & 1U) != 0U) || (byte_len > (size_t)OMNI_BYTES_SPAN_ABS_MAX)                                     // | || [B.2.1] HDB_CK2 ||
          || (dst_cap < byte_len),                                                                                   // | || [B.2.1] HDB_CK3 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.2.1] HDB_RBK ||
  for (i = 0U; i < src_hex_len; ++i) {                                                                               // | || [B.2.1] HDB_VP  ||
    if (!omni_hex_decode_lower_nibble((uint8_t)src[i], &hi)) {                                                       // | || [B.2.1] HDB_VCK ||
      return OMNI_BYTES_ROLLBACK;                                                                                    // | || [B.2.1] HDB_VRB ||
    }                                                                                                                // | || [B.2.1] HDB_EV  ||
  }                                                                                                                  // | || [B.2.1] HDB_EVP ||
  for (i = 0U; i < byte_len; ++i) {                                                                                  // | || [B.2.1] HDB_WP  ||
    if (!omni_hex_decode_lower_nibble((uint8_t)src[i * cpb], &hi)                                                    // | || [B.2.1] HDB_WH  ||
        || !omni_hex_decode_lower_nibble((uint8_t)src[(i * cpb) + 1U], &lo)) {                                       // | || [B.2.1] HDB_WL  ||
      return OMNI_BYTES_ROLLBACK;                                                                                    // | || [B.2.1] HDB_WRB ||
    }                                                                                                                // | || [B.2.1] HDB_EWL ||
    dst[i] = (uint8_t)((hi << OMNI_BYTES_HEX_NIB_SHIFT) | lo);                                                       // | || [B.2.1] HDB_WR  ||
  }                                                                                                                  // | || [B.2.1] HDB_EWP ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.2.1] HDB_OK  ||
}                                                                                                                    // | || [B.2.1] END_HDB ||
/** @brief Single-read volatile TOCTOU snapshot into dst with overlap guard & zero-tail pad. */                      // | || [B.2.1] DOC_FRZ ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_freeze_span_once(                                       // | || [B.2.1] FN_FRZ1 ||
    void *dst,                                                                                                       // | || [B.2.1] FRZ_P1  ||
    size_t dst_cap,                                                                                                  // | || [B.2.1] FRZ_P2  ||
    const volatile void *src,                                                                                        // | || [B.2.1] FRZ_P3  ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [B.2.1] FRZ_P4  ||
  uint8_t *d = (uint8_t *)dst;                                                                                       // | || [B.2.1] FRZ_DP  ||
  const volatile uint8_t *s = (const volatile uint8_t *)src;                                                         // | || [B.2.1] FRZ_SP  ||
  const uintptr_t d_addr = (uintptr_t)dst;                                                                           // | || [B.2.1] FRZ_DA  ||
  const uintptr_t s_addr = (uintptr_t)src;                                                                           // | || [B.2.1] FRZ_SA  ||
  const uintptr_t umax = ~((uintptr_t)0U);                                                                           // | || [B.2.1] FRZ_UM  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] FRZ_I   ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] FRZ_CK1 ||
      (dst == OMNI_NULL) || (src == OMNI_NULL) || (len > dst_cap)                                                    // | || [B.2.1] FRZ_CK2 ||
          || (len > (size_t)OMNI_BYTES_SPAN_ABS_MAX)                                                                 // | || [B.2.1] FRZ_CK3 ||
          || (dst_cap > (size_t)OMNI_BYTES_SPAN_ABS_MAX),                                                            // | || [B.2.1] FRZ_CK4 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.2.1] FRZ_THW ||
  if ((dst_cap > 0U) && (len > 0U)) {                                                                                // | || [B.2.1] FRZ_OV1 ||
    const bool d_wrap = ((uintptr_t)dst_cap > (umax - d_addr));                                                      // | || [B.2.1] FRZ_DW  ||
    const bool s_wrap = ((uintptr_t)len > (umax - s_addr));                                                          // | || [B.2.1] FRZ_SW  ||
    const bool overlap =                                                                                             // | || [B.2.1] FRZ_OV2 ||
        ((d_addr >= s_addr) && ((d_addr - s_addr) < (uintptr_t)len))                                                 // | || [B.2.1] FRZ_OV3 ||
        || ((s_addr >= d_addr) && ((s_addr - d_addr) < (uintptr_t)dst_cap));                                         // | || [B.2.1] FRZ_OV4 ||
    OMNI_THROW_IF(d_wrap || s_wrap || overlap, OMNI_BYTES_ROLLBACK);                                                 // | || [B.2.1] FRZ_OTH ||
  }                                                                                                                  // | || [B.2.1] FRZ_EOV ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.2.1] FRZ_LP1 ||
    d[i] = s[i];                                                                                                     // | || [B.2.1] FRZ_RD  ||
  }                                                                                                                  // | || [B.2.1] FRZ_EL1 ||
  for (; i < dst_cap; ++i) {                                                                                         // | || [B.2.1] FRZ_LP2 ||
    d[i] = 0U;                                                                                                       // | || [B.2.1] FRZ_PAD ||
  }                                                                                                                  // | || [B.2.1] FRZ_EL2 ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] FRZ_BAR ||
  OMNI_CLEAR_IF(len > 0U, OMNI_BYTES_PROCEED);                                                                       // | || [B.2.1] FRZ_CLR ||
  return OMNI_BYTES_AWAIT;                                                                                         // ==| || [B.2.1] FRZ_AWT ||
}                                                                                                                    // | || [B.2.1] END_FRZ ||
/** @brief Constant-time 4-byte ASCII magic match (returns false on OMNI_NULL). */                                   // | || [B.2.1] DOC_M4M ||
OMNI_NODISCARD static inline bool omni_magic4_matches(                                                               // | || [B.2.1] FN_M4M1 ||
    const void *buf4, char c0, char c1, char c2, char c3) OMNI_NOEXCEPT {                                            // | || [B.2.1] FN_M4M2 ||
  const uint8_t exp[OMNI_BYTES_MAGIC4_BYTES] = {                                                                     // | || [B.2.1] M4M_EX1 ||
      (uint8_t)c0, (uint8_t)c1, (uint8_t)c2, (uint8_t)c3};                                                           // | || [B.2.1] M4M_EX2 ||
  if (buf4 == OMNI_NULL) { return false; }                                                                           // | || [B.2.1] M4M_NL  ||
  return omni_ct_bytes_eq((const uint8_t *)buf4, exp, OMNI_BYTES_MAGIC4_BYTES);                                    // ==| || [B.2.1] M4M_RET ||
}                                                                                                                    // | || [B.2.1] END_M4M ||
/** @brief Constant-time 8-byte ASCII magic match (returns false on OMNI_NULL). */                                   // | || [B.2.1] DOC_M8M ||
OMNI_NODISCARD static inline bool omni_magic8_matches(                                                               // | || [B.2.1] FN_M8M1 ||
    const void *buf8, const char *magic8) OMNI_NOEXCEPT {                                                            // | || [B.2.1] FN_M8M2 ||
  if ((buf8 == OMNI_NULL) || (magic8 == OMNI_NULL)) { return false; }                                                // | || [B.2.1] M8M_NL  ||
  return omni_ct_bytes_eq((const uint8_t *)buf8,                                                                     // | || [B.2.1] M8M_RT1 ||
      (const uint8_t *)(const void *)magic8, OMNI_BYTES_MAGIC8_BYTES);                                             // ==| || [B.2.1] M8M_RT2 ||
}                                                                                                                    // | || [B.2.1] END_M8M ||
/** @brief Constant-time all-zero span check delegating canonically to omni_ct_is_zero(). */                         // | || [B.2.1] DOC_AZR ||
OMNI_NODISCARD static inline bool omni_bytes_is_all_zero(                                                            // | || [B.2.1] FN_AZR1 ||
    const void *buf, size_t len) OMNI_NOEXCEPT {                                                                     // | || [B.2.1] FN_AZR2 ||
  return omni_ct_is_zero(buf, len);                                                                                // ==| || [B.2.1] AZR_RET ||
}                                                                                                                    // | || [B.2.1] END_AZR ||
// || | ---[ B.2.2: Stack-Only 8B Byte Policy Validator & Validate-Before-Write Atomic Resolver ]---------------------- | || [B.2.2] RESOLVE ||
/** @brief Validate 8B byte policy card: +1 PROCEED, -1 ROLLBACK (skew/cap), -2 HALT (no scrub). */                  // | || [B.2.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [B.2.2] RET_VAL ||
omni_bytes_validate_cfg(const omnicode_bytes_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.2] FN_VAL  ||
  unsigned int mmask;                                                                                                // | || [B.2.2] VAR_MM  ||
  unsigned int scrub_bit;                                                                                            // | || [B.2.2] VAR_SB  ||
  bool healthy;                                                                                                      // | || [B.2.2] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_BYTES_ROLLBACK);                                                              // | || [B.2.2] NUL_THW ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.2] GET_MM  ||
  scrub_bit = (unsigned int)OMNI_BYTES_MODE_SCRUB;                                                                   // | || [B.2.2] GET_SB  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_BYTES_VOID_REV32)                                  // | || [B.2.2] HL_1    ||
      && (cfg->copy_cap != 0U) && (cfg->copy_cap != OMNI_BYTES_VOID_U16)                                             // | || [B.2.2] HL_2    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_BYTES_VOID_U16)                                           // | || [B.2.2] HL_3    ||
      && ((mmask & scrub_bit) != 0U);                                                                                // | || [B.2.2] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_BYTES_HALT);                                                                      // | || [B.2.2] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_BYTES_INTERFACE_REV)                                                       // | || [B.2.2] REV_CHK ||
          || (cfg->copy_cap < (uint16_t)OMNI_BYTES_MIN_CAP)                                                          // | || [B.2.2] MIN_CHK ||
          || (cfg->copy_cap > (uint16_t)OMNI_BYTES_MAX_CAP)                                                          // | || [B.2.2] MAX_CHK ||
          || (mmask > (unsigned int)OMNI_BYTES_MODE_ALL),                                                            // | || [B.2.2] MM_CHK  ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.2.2] BAD_THW ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.2.2] OK_RET  ||
}                                                                                                                    // | || [B.2.2] END_VAL ||
/** @brief Return true iff src is a legal 2-bit bytes provenance tag in {0,1,2,3}. */                                // | || [B.2.2] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SVL  ||
omni_bytes_source_is_valid(omnicode_bytes_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_BYTES_SRC_CONFIG_DATA);                                          // ==| || [B.2.2] SVL_RET ||
}                                                                                                                    // | || [B.2.2] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.2] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SFB  ||
omni_bytes_source_is_fallback(omnicode_bytes_source_t src) OMNI_NOEXCEPT {                                           // | || [B.2.2] FN_SFB  ||
  return (src == OMNI_BYTES_SRC_FALLBACK);                                                                         // ==| || [B.2.2] SFB_RET ||
}                                                                                                                    // | || [B.2.2] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.2] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SCG  ||
omni_bytes_source_has_config(omnicode_bytes_source_t src) OMNI_NOEXCEPT {                                            // | || [B.2.2] FN_SCG  ||
  return omni_bytes_source_is_valid(src)                                                                             // | || [B.2.2] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_BYTES_SRC_CONFIG)) != 0U);                                    // ==| || [B.2.2] SCG_RET ||
}                                                                                                                    // | || [B.2.2] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.2] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SDT  ||
omni_bytes_source_has_data(omnicode_bytes_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SDT  ||
  return omni_bytes_source_is_valid(src)                                                                             // | || [B.2.2] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_BYTES_SRC_DATA)) != 0U);                                      // ==| || [B.2.2] SDT_RET ||
}                                                                                                                    // | || [B.2.2] END_SDT ||
/** @brief Return active compiled default Leaf 4B byte-policy card reflecting O.4.1/O.4.2 valves. */                 // | || [B.2.2] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_bytes_cfg_t omni_bytes_default_cfg(void) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_DCF  ||
  const omnicode_bytes_cfg_t cfg = OMNI_BYTES_DEFAULT_CFG;                                                           // | || [B.2.2] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] DCF_RET ||
}                                                                                                                    // | || [B.2.2] END_DCF ||
/** @brief Return pure un-overridden in-file fallback Leaf 4B byte-policy card (64B cap, 0x0F). */                   // | || [B.2.2] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_bytes_cfg_t omni_bytes_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [B.2.2] FN_FCF  ||
  const omnicode_bytes_cfg_t cfg = OMNI_BYTES_FALLBACK_CFG;                                                          // | || [B.2.2] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] FCF_RET ||
}                                                                                                                    // | || [B.2.2] END_FCF ||
/** @brief Resolve Leaf 4B byte-primitive policy card & explicit 2-bit provenance into sinks. */                     // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_bytes_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_bytes_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_bytes_source_t caller_src,                                                                              // | || [B.2.2] PF_CSRC ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_bytes_cfg_t def_cfg = OMNI_BYTES_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_BYTES_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  const unsigned int full_m = (unsigned int)OMNI_BYTES_MODE_ALL;                                                     // | || [B.2.2] FULL_M  ||
  enum omnicode_bytes_status v_st;                                                                                   // | || [B.2.2] VAR_VST ||
  omnicode_bytes_source_t eff_src;                                                                                   // | || [B.2.2] EFF_SRC ||
  unsigned int req_m;                                                                                                // | || [B.2.2] VAR_RM  ||
  bool ideal_ok;                                                                                                     // | || [B.2.2] VAR_IDL ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.2] SNK_W1  ||
      (raw_cfg == OMNI_NULL) || (omni_bytes_validate_cfg(raw_cfg) != OMNI_BYTES_HALT),                               // | || [B.2.2] SNK_W2  ||
      OMNI_BYTES_HALT);                                                                                              // | || [B.2.2] SNK_W3  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_bytes_source_is_valid(caller_src),                                   // | || [B.2.2] SINK_R1 ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [B.2.2] SINK_RB ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_BYTES_SRC_CONFIG, OMNI_BYTES_SRC_FALLBACK);                            // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_BYTES_AWAIT;                                                                                       // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_bytes_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_BYTES_HALT, OMNI_BYTES_HALT);                                                      // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_BYTES_PROCEED, v_st);                                                                   // | || [B.2.2] VAL_THW ||
  req_m = (unsigned int)raw_cfg->mode_mask;                                                                          // | || [B.2.2] GET_RM  ||
  OMNI_THROW_IF(req_m > full_m, OMNI_BYTES_ROLLBACK);                                                                // | || [B.2.2] OVR_M   ||
  eff_src = omni_bytes_source_is_fallback(caller_src) ? OMNI_BYTES_SRC_DATA : caller_src;                            // | || [B.2.2] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.2] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.2] SRC_DAT ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (omni_bytes_source_has_config(eff_src)) {                                                                       // | || [B.2.2] CFG_IF  ||
    return OMNI_BYTES_AWAIT;                                                                                         // | || [B.2.2] CFG_AWT ||
  }                                                                                                                  // | || [B.2.2] CFG_EN  ||
  ideal_ok = (raw_cfg->copy_cap >= (uint16_t)OMNI_BYTES_IDEAL_CAP);                                                  // | || [B.2.2] CHK_IDL ||
  OMNI_CLEAR_IF(ideal_ok && (req_m == full_m), OMNI_BYTES_PROCEED);                                                  // | || [B.2.2] CLR_OUT ||
  return OMNI_BYTES_AWAIT;                                                                                         // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Resolve Leaf 4B byte-primitive policy card assuming SRC_DATA for raw_cfg. */                              // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_bytes_resolve_cfg(                                      // | || [B.2.2] FN_RES1 ||
    const omnicode_bytes_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_bytes_resolve_cfg_from(raw_cfg, OMNI_BYTES_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DLG ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Bounded Span Gate & Protocol Selector | Z=0 DISPATCH SURFACE ]--------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, bounded CT span evaluator & pure stack-only protocol_status selector.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates CT match (+1), CT mismatch (0) & NULL/over-4K wall (-1) cleanly with zero heap or UB.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.2 CT compare & resolver into pure header-only inline helpers for Block 4..Floor 7. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Bounded CT Span Evaluator & Pure Protocol Selector ]-------------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 byte states via meet-semilattice (-2 < -1 < 0 < +1). */                                    // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [B.3.1] RET_MET ||
omni_bytes_t4_meet(enum omnicode_bytes_status a, enum omnicode_bytes_status b) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_BYTES_HALT) || ((int)b <= (int)OMNI_BYTES_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_BYTES_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_BYTES_ROLLBACK) || ((int)b == (int)OMNI_BYTES_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_BYTES_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_BYTES_AWAIT) || ((int)b == (int)OMNI_BYTES_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_BYTES_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Evaluate CT byte spans: +1 match, 0 mismatch, -1 NULL pointer or len > 65536B wall. */                    // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [B.3.1] RET_EVL ||
omni_bytes_eval_span(const uint8_t *a, const uint8_t *b, size_t len) OMNI_NOEXCEPT {                                 // | || [B.3.1] FN_EVL  ||
  const bool bad = (a == OMNI_NULL) || (b == OMNI_NULL) || (len > (size_t)OMNI_BYTES_SPAN_ABS_MAX);                  // | || [B.3.1] EVL_BAD ||
  OMNI_THROW_IF(bad, OMNI_BYTES_ROLLBACK);                                                                           // | || [B.3.1] EVL_THW ||
  OMNI_CLEAR_IF(omni_ct_bytes_eq(a, b, len), OMNI_BYTES_PROCEED);                                                    // | || [B.3.1] EVL_CLR ||
  return OMNI_BYTES_AWAIT;                                                                                         // ==| || [B.3.1] EVL_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Evaluate pure quad-state T4 bytes status (+1/0/-1/-2) over optional policy cfg card. */                   // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [B.3.1] RET_PRO ||
omni_bytes_protocol_status(const omnicode_bytes_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_bytes_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_bytes_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_bytes_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Copies strings cleanly with zero-padding, wipes sensitive memory without compiler      : || [B.4] HUMAN     ||
// ||   :   shortcuts, and compares byte spans safely with zero standard C library dependencies.                        : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering 255B-clamped copy, bounded slice/literal eq,      : || [B.4] ENGINE    ||
// ||   :   order-hardened scrub/CT compare, atomic OMNI_RESTRICT policy & 4096B-clamped eval_span over order.h (0x57). : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Bytes 4x4 State Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Bytes 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4B T4 bench (domain=prelude | subsystems=3). | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (0x17 indep of width/bits).  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 no-scrub), 255B clamp & self_audit().  | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & triad_gate check byte provenance & 4096B wall (+1/0/-1/-2)| || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : 0B/1B/4097B edges, t4_meet laws, Floor 0/2/3 seams & DAR_MAP table.       | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Span Walls & Scrub Lock Pins) | Z=0 ALWAYS_PASS ]--------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over 0x17 baton & 0x08 SCRUB.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, uint8_t=1B, disarmed 0x08 SCRUB, or Leaf 0..3B fracture halts at compile/t0.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 checks 0x17 (no width/bits) to keep 0x57 DAG pure.  | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..3B batons + 0x08 SCRUB lock) | 0=AWAIT (O.4.1 injected hold)   | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (copy-cap corridor ordering skew) | NULL=HALT (Leaf 0..3B unready, Rev 5 or no SCRUB)  | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, Byte Walls, Mode Bits, Baton, POD & Twin-Rail Lattice Calipers ]---------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_BYTES_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_BYTES_REV == OMNI_U_CONST(5)),                    // | || [A.1.1] REV_A   ||
    prelude_bytes_rev_pin, "Floor 0 Leaf 4B bytes must preserve Rev 5 ABI parity"                                    // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] U8_OPN  ||
    (sizeof(uint8_t) == 1U) && (sizeof(char) == 1U),                                                                 // | || [A.1.1] U8_A    ||
    prelude_bytes_u8_pin, "Track 0 addressable byte types uint8_t and char require 1-byte span"                      // | || [A.1.1] U8_MSG  ||
);                                                                                                                 // ==| || [A.1.1] U8_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] WLL_OPN ||
    (OMNI_BYTES_EMPTY_LEN == OMNI_U_CONST(0)) && (OMNI_BYTES_SPAN_ABS_MIN == OMNI_U_CONST(1))                        // | || [A.1.1] WLL_A   ||
        && (OMNI_BYTES_COPY_ABS_MAX == OMNI_U_CONST(255))                                                            // | || [A.1.1] WLL_B   ||
        && (OMNI_BYTES_SPAN_ABS_MAX == OMNI_U_CONST(65536))                                                          // | || [A.1.1] WLL_C   ||
        && (OMNI_BYTES_BULK_ABS_MAX == OMNI_U_CONST(1073741824))                                                     // | || [A.1.1] WLL_D   ||
        && (OMNI_BYTES_BULK_MAX_BYTES >= OMNI_BYTES_SPAN_ABS_MAX)                                                    // | || [A.1.1] WLL_E   ||
        && (OMNI_BYTES_BULK_MAX_BYTES <= OMNI_BYTES_BULK_ABS_MAX),                                                   // | || [A.1.1] WLL_F   ||
    prelude_bytes_walls_pin, "Byte walls 0B/1B/255B/65536B/bulk 1GiB must stay pinned"                               // | || [A.1.1] WLL_MSG ||
);                                                                                                                 // ==| || [A.1.1] WLL_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] MOD_OPN ||
    (OMNI_BYTES_MODE_COPY == OMNI_U_CONST(1)) && (OMNI_BYTES_MODE_SLICE_EQ == OMNI_U_CONST(2))                       // | || [A.1.1] MOD_A   ||
        && (OMNI_BYTES_MODE_CT_EQ == OMNI_U_CONST(4)) && (OMNI_BYTES_MODE_SCRUB == OMNI_U_CONST(8))                  // | || [A.1.1] MOD_B   ||
        && (OMNI_BYTES_MODE_ALL == OMNI_U_CONST(15)),                                                                // | || [A.1.1] MOD_C   ||
    prelude_bytes_modes_pin, "Byte primitive mode bits 0x01..0x08 and 0x0F mask must stay pinned"                    // | || [A.1.1] MOD_MSG ||
);                                                                                                                 // ==| || [A.1.1] MOD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] DFM_OPN ||
    ((OMNI_BYTES_DEF_MODE & OMNI_BYTES_MODE_SCRUB) != OMNI_U_CONST(0))                                               // | || [A.1.1] DFM_A   ||
        && (OMNI_BYTES_DEF_MODE <= OMNI_BYTES_MODE_ALL),                                                             // | || [A.1.1] DFM_B   ||
    prelude_bytes_def_mode_pin, "OMNI_BYTES_DEF_MODE must retain mandatory 0x08 SCRUB inside 0x0F"                   // | || [A.1.1] DFM_MSG ||
);                                                                                                                 // ==| || [A.1.1] DFM_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_BYTES_SPAN_ABS_MIN <= OMNI_BYTES_MIN_CAP) && (OMNI_BYTES_MIN_CAP <= OMNI_BYTES_IDEAL_CAP)                  // | || [A.1.1] COR_A   ||
        && (OMNI_BYTES_IDEAL_CAP <= OMNI_BYTES_MAX_CAP)                                                              // | || [A.1.1] COR_B   ||
        && (OMNI_BYTES_MAX_CAP <= OMNI_BYTES_COPY_ABS_MAX),                                                          // | || [A.1.1] COR_C   ||
    prelude_bytes_corridor_pin, "Copy-cap corridor 1 <= MIN <= IDEAL <= MAX <= 255 must hold"                        // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (OMNI_BYTES_BATON_BIT == OMNI_U_CONST(64)) && (OMNI_BYTES_UPSTREAM_MASK == OMNI_U_CONST(23))                     // | || [A.1.1] POD_A   ||
        && (OMNI_BYTES_CUMULATIVE_MASK == OMNI_U_CONST(87))                                                          // | || [A.1.1] POD_B   ||
        && (sizeof(omnicode_bytes_cfg_t) == OMNI_BYTES_CFG_BYTES)                                                    // | || [A.1.1] POD_C   ||
        && (sizeof(omnicode_bytes_flight_card_t) == OMNI_BYTES_FLIGHT_CARD_BYTES),                                   // | || [A.1.1] POD_D   ||
    bytes_pod_baton_pin, "Leaf 4B baton 0x40 over 0x17=0x57 and 8B/20B POD sizes must hold"                          // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_BYTES_HALT == -2) && (OMNI_BYTES_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_BYTES_AWAIT == 0) && (OMNI_BYTES_PROCEED == 1),                                                     // | || [A.1.1] SI_POS  ||
    prelude_bytes_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                         // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_BYTES_CPI_TRIP == -2) && (OMNI_BYTES_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_BYTES_CPI_CATCH == 0) && (OMNI_BYTES_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    prelude_bytes_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..3B Baton Evaluator (0x57 Branch) ]----------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 4B health, 0x17 batons (no width/bits) & 0x08 SCRUB. @return T4. */                  // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.1.2] RET_S1  ||
omni_bytes_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_BYTES_REV;                                                             // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [A.1.2] S1_TRD  ||
  const uint32_t ord_seal = (uint32_t)OMNI_PRELUDE_ORDER_SEALED;                                                     // | || [A.1.2] S1_ORD  ||
  const uint16_t c_min = (uint16_t)OMNI_BYTES_MIN_CAP;                                                               // | || [A.1.2] S1_CMN  ||
  const uint16_t c_idl = (uint16_t)OMNI_BYTES_IDEAL_CAP;                                                             // | || [A.1.2] S1_CID  ||
  const uint16_t c_max = (uint16_t)OMNI_BYTES_MAX_CAP;                                                               // | || [A.1.2] S1_CMX  ||
  const unsigned int def_m = (unsigned int)OMNI_BYTES_DEF_MODE;                                                      // | || [A.1.2] S1_DFM  ||
  const unsigned int scb_b = (unsigned int)OMNI_BYTES_MODE_SCRUB;                                                    // | || [A.1.2] S1_SCB  ||
  const bool injected = (OMNI_BYTES_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U) && (ord_seal != 0U)                  // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_BYTES_AXIOM_REV) && ((def_m & scb_b) != 0U);                                         // | || [A.1.2] S1_BS4  ||
  const bool ord_bad = (c_min > c_idl) || (c_idl > c_max)                                                            // | || [A.1.2] S1_ORD1 ||
      || (def_m > (unsigned int)OMNI_BYTES_MODE_ALL);                                                                // | || [A.1.2] S1_ORD2 ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_BYTES_HALT);                                                                      // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(ord_bad, OMNI_BYTES_ROLLBACK);                                                                       // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_BYTES_PROCEED);                                            // | || [A.1.2] S1_CLR  ||
  return OMNI_BYTES_AWAIT;                                                                                         // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, 255B Clamp & Scrub Audit) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/no-scrub/poison (-2) & null/rev/256B/5-bit/4097B (-1) + verifies 255B clamp & scrub.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves disarming 0x08 SCRUB halts, cap>255B never wraps uint8_t & faults never mutate caller sinks. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & legacy omni_prelude_bytes_self_audit().     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, 255B clamp, scrub & sinks clean) | 0=AWAIT (OMNI_NULL -> 0)    | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class or helper skew) | NULL=HALT (no-scrub/poison passed >=0 or mutated sink)  | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, 255B Wrap-Safety, Scrub/CT Suite & Legacy Bridge ]--------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK, 255B wraparound clamp, CT & scrub. @return T4 status. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.2.1] RET_S2  ||
omni_bytes_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_bytes_cfg_t seed = OMNI_BYTES_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_BYTES_AXIOM_REV;                                                              // | || [A.2.1] REV5    ||
  omnicode_bytes_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_bytes_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_bytes_source_t guard_src = OMNI_BYTES_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_bytes_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_bytes_cfg_t no_scrub;                                                                                     // | || [A.2.1] NS_DCL  ||
  omnicode_bytes_cfg_t poison_cfg;                                                                                   // | || [A.2.1] PS_DCL  ||
  omnicode_bytes_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_bytes_cfg_t over_cap;                                                                                     // | || [A.2.1] OC_DCL  ||
  omnicode_bytes_cfg_t over_mode;                                                                                    // | || [A.2.1] OM_DCL  ||
  char buf[8];                                                                                                       // | || [A.2.1] BUF_8   ||
  char long_src[260];                                                                                                // | || [A.2.1] LSRC    ||
  char long_dst[264];                                                                                                // | || [A.2.1] LDST    ||
  uint8_t raw_a[4];                                                                                                  // | || [A.2.1] RAW_A   ||
  uint8_t raw_b[4];                                                                                                  // | || [A.2.1] RAW_B   ||
  size_t i = 0U;                                                                                                     // | || [A.2.1] IDX_I   ||
  uint8_t len = 0U;                                                                                                  // | || [A.2.1] LEN_V   ||
  uint8_t clen = 0U;                                                                                                 // | || [A.2.1] CLEN_V  ||
  enum omnicode_bytes_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_bytes_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_bytes_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_bytes_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool ops_a;                                                                                                        // | || [A.2.1] OPS_A   ||
  bool ops_b;                                                                                                        // | || [A.2.1] OPS_B   ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.copy_cap = 0U; zero_void.mode_mask = 0U;                                     // | || [A.2.1] ZV_SET  ||
  no_scrub.version_tag = rev5;                                                                                       // | || [A.2.1] NS_V    ||
  no_scrub.copy_cap = seed.copy_cap; no_scrub.mode_mask = OMNI_BYTES_NO_SCRUB_MASK7;                                 // | || [A.2.1] NS_CM   ||
  poison_cfg.version_tag = rev5;                                                                                     // | || [A.2.1] PS_V    ||
  poison_cfg.copy_cap = OMNI_BYTES_VOID_U16; poison_cfg.mode_mask = seed.mode_mask;                                  // | || [A.2.1] PS_CM   ||
  stale_cfg.version_tag = OMNI_BYTES_STALE_REV4;                                                                     // | || [A.2.1] ST_V    ||
  stale_cfg.copy_cap = seed.copy_cap; stale_cfg.mode_mask = seed.mode_mask;                                          // | || [A.2.1] ST_CM   ||
  over_cap.version_tag = rev5;                                                                                       // | || [A.2.1] OC_V    ||
  over_cap.copy_cap = OMNI_BYTES_OVER_COPY256; over_cap.mode_mask = seed.mode_mask;                                  // | || [A.2.1] OC_CM   ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.2.1] OM_V    ||
  over_mode.copy_cap = seed.copy_cap; over_mode.mode_mask = OMNI_BYTES_OVER_MODE31;                                  // | || [A.2.1] OM_CM   ||
  raw_a[0] = 1U; raw_a[1] = 2U; raw_a[2] = 3U; raw_a[3] = 4U;                                                        // | || [A.2.1] SET_A   ||
  raw_b[0] = 1U; raw_b[1] = 2U; raw_b[2] = 3U; raw_b[3] = 4U;                                                        // | || [A.2.1] SET_B   ||
  h1 = omni_bytes_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_bytes_resolve_cfg(&no_scrub, &guard_cfg, &guard_src);                                                    // | || [A.2.1] RUN_H2  ||
  h3 = omni_bytes_protocol_status(&poison_cfg);                                                                      // | || [A.2.1] RUN_H3  ||
  h4 = omni_bytes_resolve_cfg(&no_scrub, OMNI_NULL, &guard_src);                                                     // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_bytes_validate_cfg(OMNI_NULL) == OMNI_BYTES_ROLLBACK)                                               // | || [A.2.1] RBK_1   ||
      && (omni_bytes_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_BYTES_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_bytes_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_BYTES_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_bytes_resolve_cfg(&over_cap, &guard_cfg, &guard_src) == OMNI_BYTES_ROLLBACK)                          // | || [A.2.1] RBK_4   ||
      && (omni_bytes_resolve_cfg(&over_mode, &guard_cfg, &guard_src) == OMNI_BYTES_ROLLBACK)                         // | || [A.2.1] RBK_5   ||
      && (omni_bytes_eval_span((const uint8_t *)OMNI_NULL, raw_b, 4U) == OMNI_BYTES_ROLLBACK)                        // | || [A.2.1] RBK_6   ||
      && (omni_bytes_eval_span(raw_a, raw_b, OMNI_BYTES_OVER_SPAN4097) == OMNI_BYTES_ROLLBACK);                      // | || [A.2.1] RBK_7   ||
  opt_ok = (omni_bytes_protocol_status(OMNI_NULL) == OMNI_BYTES_AWAIT)                                               // | || [A.2.1] OPT_1   ||
      && (omni_bytes_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_BYTES_AWAIT)                                // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.copy_cap == seed.copy_cap) && (tmp_cfg.mode_mask == seed.mode_mask);                               // | || [A.2.1] OPT_3   ||
  len = omni_copy_cstr_fixed(buf, sizeof(buf), "OMNI");                                                              // | || [A.2.1] DO_CPY  ||
  ops_a = (omni_copy_cstr_fixed((char *)OMNI_NULL, 8U, "x") == 0U)                                                   // | || [A.2.1] OP_NUL  ||
      && (len == 4U) && (buf[7] == '\0') && omni_fixed_matches_lit(buf, len, "OMNI")                                 // | || [A.2.1] OP_LIT  ||
      && omni_fixed_bytes_eq(buf, len, "OMNI", 4U) && !omni_fixed_bytes_eq(buf, len, "OMN", 3U)                      // | || [A.2.1] OP_FEQ  ||
      && omni_span_bytes_eq(buf, "OMNI", 4U) && !omni_span_bytes_eq(OMNI_NULL, buf, 4U)                              // | || [A.2.1] OP_SEQ  ||
      && (omni_cstr_len("OMNI") == 4U) && (omni_cstr_len((const char *)OMNI_NULL) == 0U)                             // | || [A.2.1] OP_SLN  ||
      && (omni_cstr_nlen("OMNI", 2U) == 2U) && (omni_cstr_nlen("OMNI", 8U) == 4U)                                    // | || [A.2.1] OP_SNL  ||
      && omni_ct_bytes_eq(raw_a, raw_b, sizeof(raw_a));                                                              // | || [A.2.1] OP_CT1  ||
  {                                                                                                                  // | || [A.2.1] EXT_OPN ||
    char sp_buf[8];                                                                                                  // | || [A.2.1] SP_BUF  ||
    size_t f_idx = 99U;                                                                                              // | || [A.2.1] F_IDX   ||
    size_t t_lo = 0U;                                                                                                // | || [A.2.1] T_LO    ||
    size_t t_hi = 0U;                                                                                                // | || [A.2.1] T_HI    ||
    uint8_t sp_n = omni_copy_span_fixed(sp_buf, sizeof(sp_buf), "OMNI!", 4U);                                        // | || [A.2.1] SP_CPY  ||
    ops_a = ops_a && (sp_n == 4U) && (sp_buf[4] == '\0') && (sp_buf[7] == '\0')                                      // | || [A.2.1] SP_CK1  ||
        && omni_span_bytes_eq(sp_buf, "OMNI", 4U)                                                                    // | || [A.2.1] SP_CK2  ||
        && (omni_copy_span_fixed(sp_buf, 3U, "OMNI", 4U) == 0U) && (sp_buf[0] == 'O')                                // | || [A.2.1] SP_CNY  ||
        && omni_span_find_byte("OMNI", 4U, (uint8_t)'N', &f_idx) && (f_idx == 2U)                                    // | || [A.2.1] SP_FBY  ||
        && !omni_span_find_byte("OMNI", 4U, (uint8_t)'Z', &f_idx) && (f_idx == 2U)                                   // | || [A.2.1] SP_FBM  ||
        && omni_span_find_span("OMNI", 4U, "NI", 2U, &f_idx) && (f_idx == 2U)                                        // | || [A.2.1] SP_FSP  ||
        && !omni_span_find_span("OMNI", 4U, "XX", 2U, &f_idx) && (f_idx == 2U)                                       // | || [A.2.1] SP_FSM  ||
        && omni_trim_ascii_span(" \tOK\r ", 6U, &t_lo, &t_hi) && (t_lo == 2U) && (t_hi == 4U)                        // | || [A.2.1] SP_TRM  ||
        && omni_trim_ascii_ws_span("\n\tOK\r\n", 6U, &t_lo, &t_hi) && (t_lo == 2U) && (t_hi == 4U);                  // | || [A.2.1] SP_TWS  ||
    {                                                                                                                // | || [A.2.1] BLK_OPN ||
      uint8_t mv[8];                                                                                                 // | || [A.2.1] BLK_MV  ||
      uint8_t cp[8];                                                                                                 // | || [A.2.1] BLK_CP  ||
      mv[0] = 1U; mv[1] = 2U; mv[2] = 3U; mv[3] = 4U;                                                                // | || [A.2.1] BLK_ST1 ||
      mv[4] = 5U; mv[5] = 6U; mv[6] = 7U; mv[7] = 8U;                                                                // | || [A.2.1] BLK_ST2 ||
      ops_a = ops_a && (omni_memcpy_bytes(cp, mv, 8U) == OMNI_BYTES_PROCEED)                                         // | || [A.2.1] BLK_C1  ||
          && omni_span_bytes_eq(cp, mv, 8U)                                                                          // | || [A.2.1] BLK_C2  ||
          && (omni_memcpy_bytes(mv + 2U, mv, 4U) == OMNI_BYTES_ROLLBACK) && (mv[2] == 3U)                            // | || [A.2.1] BLK_OVL ||
          && (omni_memcpy_bytes(OMNI_NULL, mv, 4U) == OMNI_BYTES_ROLLBACK)                                           // | || [A.2.1] BLK_NL  ||
          && (omni_memcpy_bytes(cp, mv, 0U) == OMNI_BYTES_AWAIT)                                                     // | || [A.2.1] BLK_Z0  ||
          && (omni_memmove_bytes(mv + 2U, mv, 4U) == OMNI_BYTES_PROCEED)                                             // | || [A.2.1] BLK_MB  ||
          && (mv[2] == 1U) && (mv[5] == 4U)                                                                          // | || [A.2.1] BLK_MBV ||
          && (omni_memmove_bytes(mv, mv + 2U, 4U) == OMNI_BYTES_PROCEED)                                             // | || [A.2.1] BLK_MF  ||
          && (mv[0] == 1U) && (mv[3] == 4U)                                                                          // | || [A.2.1] BLK_MFV ||
          && (omni_memmove_bytes(OMNI_NULL, mv, 4U) == OMNI_BYTES_ROLLBACK);                                         // | || [A.2.1] BLK_MNL ||
      {                                                                                                              // | || [A.2.1] MC_OPN  ||
        int cmp_v = 7;                                                                                               // | || [A.2.1] MC_V    ||
        char dbuf[24];                                                                                               // | || [A.2.1] MC_DB   ||
        uint32_t dval = 77U;                                                                                         // | || [A.2.1] MC_DV   ||
        size_t dlen = 99U;                                                                                           // | || [A.2.1] MC_DL   ||
        dbuf[0] = 'X';                                                                                               // | || [A.2.1] MC_CNY  ||
        ops_a = ops_a                                                                                                // | || [A.2.1] MC_CK0  ||
            && (omni_memset_bytes(cp, 0x5AU, 4U) == OMNI_BYTES_PROCEED)                                              // | || [A.2.1] MC_MS1  ||
            && (cp[0] == 0x5AU) && (cp[3] == 0x5AU)                                                                  // | || [A.2.1] MC_MS1B ||
            && (omni_memset_bytes(cp, 0U, 0U) == OMNI_BYTES_AWAIT)                                                   // | || [A.2.1] MC_MS0  ||
            && (omni_memset_bytes(OMNI_NULL, 1U, 4U) == OMNI_BYTES_ROLLBACK)                                         // | || [A.2.1] MC_MSN  ||
            && (omni_memcmp_bytes("ABC", "ABD", 3U, &cmp_v) == OMNI_BYTES_PROCEED) && (cmp_v == -1)                  // | || [A.2.1] MC_LT   ||
            && (omni_memcmp_bytes("ABD", "ABC", 3U, &cmp_v) == OMNI_BYTES_PROCEED) && (cmp_v == 1)                   // | || [A.2.1] MC_GT   ||
            && (omni_memcmp_bytes("ABC", "ABC", 3U, &cmp_v) == OMNI_BYTES_PROCEED) && (cmp_v == 0)                   // | || [A.2.1] MC_EQ   ||
            && (omni_memcmp_bytes(OMNI_NULL, "A", 1U, &cmp_v) == OMNI_BYTES_ROLLBACK)                                // | || [A.2.1] MC_NL   ||
            && (cmp_v == 0)                                                                                          // | || [A.2.1] MC_NLB  ||
            && omni_is_ascii_digit('0') && omni_is_ascii_digit('9') && !omni_is_ascii_digit('a')                     // | || [A.2.1] MC_DG   ||
            && !omni_dec_write_fixed_u32(dbuf, 2U, 100U) && (dbuf[0] == 'X')                                         // | || [A.2.1] MC_DFO  ||
            && omni_dec_write_fixed_u32(dbuf, 4U, 42U) && omni_span_bytes_eq(dbuf, "0042", 4U)                       // | || [A.2.1] MC_DFW  ||
            && omni_dec_parse_fixed_u32("0042", 4U, &dval) && (dval == 42U)                                          // | || [A.2.1] MC_DFP  ||
            && !omni_dec_parse_fixed_u32("4294967296", 10U, &dval) && (dval == 42U)                                  // | || [A.2.1] MC_DPO  ||
            && !omni_dec_parse_fixed_u32("12x4", 4U, &dval) && (dval == 42U)                                         // | || [A.2.1] MC_DPB  ||
            && omni_dec_write_u64(dbuf, sizeof(dbuf), 0U, &dlen) && (dlen == 1U) && (dbuf[0] == '0')                 // | || [A.2.1] MC_D60  ||
            && omni_dec_write_u64(dbuf, sizeof(dbuf), 123456U, &dlen) && (dlen == 6U)                                // | || [A.2.1] MC_D61  ||
            && omni_span_bytes_eq(dbuf, "123456", 6U)                                                                // | || [A.2.1] MC_D62  ||
            && !omni_dec_write_u64(dbuf, 2U, 100U, &dlen) && (dlen == 6U);                                           // | || [A.2.1] MC_D6O  ||
      }                                                                                                              // | || [A.2.1] MC_CLS  ||
    }                                                                                                                // | || [A.2.1] BLK_CLS ||
    omni_zero_bytes(sp_buf, sizeof(sp_buf));                                                                         // | || [A.2.1] SP_ZRO  ||
    ops_a = ops_a && (sp_buf[0] == '\0') && (sp_buf[3] == '\0')                                                      // | || [A.2.1] SP_ZCK  ||
        && omni_ct_is_zero(sp_buf, sizeof(sp_buf)) && omni_ct_is_zero(OMNI_NULL, 0U)                                 // | || [A.2.1] CZ_OK   ||
        && !omni_ct_is_zero(OMNI_NULL, 4U) && !omni_ct_is_zero(raw_a, sizeof(raw_a))                                 // | || [A.2.1] CZ_BAD  ||
        && omni_bytes_is_all_zero(sp_buf, sizeof(sp_buf)) && !omni_bytes_is_all_zero(raw_a, 4U)                      // | || [A.2.1] AZ_CK   ||
        && (OMNI_MAGIC4_LE('P', 'R', 'E', '5') == (uint32_t)0x35455250U)                                             // | || [A.2.1] MG4_LE  ||
        && omni_magic4_matches("PRE5", 'P', 'R', 'E', '5')                                                           // | || [A.2.1] MG4_OK  ||
        && !omni_magic4_matches("PRE4", 'P', 'R', 'E', '5')                                                          // | || [A.2.1] MG4_NO  ||
        && !omni_magic4_matches(OMNI_NULL, 'P', 'R', 'E', '5')                                                       // | || [A.2.1] MG4_NL  ||
        && omni_magic8_matches("OMNI0123", "OMNI0123")                                                               // | || [A.2.1] MG8_OK  ||
        && !omni_magic8_matches("OMNI0124", "OMNI0123");                                                             // | || [A.2.1] MG8_NO  ||
    {                                                                                                                // | || [A.2.1] HX_OPN  ||
      uint8_t nib = 0x5AU;                                                                                           // | || [A.2.1] HX_NIB  ||
      char hx2[2] = {'?', '?'};                                                                                      // | || [A.2.1] HX_H2   ||
      ops_a = ops_a && omni_hex_decode_nibble((uint8_t)'a', &nib) && (nib == 10U)                                    // | || [A.2.1] HX_D1   ||
          && omni_hex_decode_nibble((uint8_t)'F', &nib) && (nib == 15U)                                              // | || [A.2.1] HX_D2   ||
          && !omni_hex_decode_nibble((uint8_t)'g', &nib) && (nib == 15U)                                             // | || [A.2.1] HX_DB   ||
          && omni_hex_decode_lower_nibble((uint8_t)'9', &nib) && (nib == 9U)                                         // | || [A.2.1] HX_DL   ||
          && !omni_hex_decode_lower_nibble((uint8_t)'A', &nib) && (nib == 9U)                                        // | || [A.2.1] HX_DU   ||
          && omni_hex_encode_byte_lower(0xA5U, hx2) && (hx2[0] == 'a') && (hx2[1] == '5')                            // | || [A.2.1] HX_EN   ||
          && !omni_hex_encode_byte_lower(0xA5U, (char *)OMNI_NULL);                                                  // | || [A.2.1] HX_ENL  ||
      {                                                                                                              // | || [A.2.1] HX_EX1  ||
        const uint8_t hx_raw[2] = {0xDEU, 0xADU};                                                                    // | || [A.2.1] HX_RAW  ||
        char hx_str[4] = {'?', '?', '?', '?'};                                                                       // | || [A.2.1] HX_STR  ||
        uint8_t hx_out[2] = {0x11U, 0x22U};                                                                          // | || [A.2.1] HX_OUT  ||
        ops_a = ops_a                                                                                                // | || [A.2.1] HX_B0   ||
            && (omni_span_bytes_cmp("ab", 2U, "ac", 2U) == (int8_t)-1)                                               // | || [A.2.1] SC_LT   ||
            && (omni_span_bytes_cmp("ab", 2U, "ab", 2U) == (int8_t)0)                                                // | || [A.2.1] SC_EQ   ||
            && (omni_span_bytes_cmp("abc", 3U, "ab", 2U) == (int8_t)1)                                               // | || [A.2.1] SC_GT   ||
            && omni_span_starts_with("vaultfs://a", 11U, "vaultfs://", 10U)                                          // | || [A.2.1] SW_OK   ||
            && !omni_span_starts_with("rom://a", 7U, "vaultfs://", 10U)                                              // | || [A.2.1] SW_NO   ||
            && omni_span_ends_with("std.tablet", 10U, ".tablet", 7U)                                                 // | || [A.2.1] EW_OK   ||
            && !omni_span_ends_with("std.toml", 8U, ".tablet", 7U)                                                   // | || [A.2.1] EW_NO   ||
            && (omni_hex_encode_bytes_lower(hx_raw, 2U, hx_str, 4U) == OMNI_BYTES_PROCEED)                           // | || [A.2.1] HEB_OK  ||
            && omni_span_bytes_eq(hx_str, "dead", 4U)                                                                // | || [A.2.1] HEB_EQ  ||
            && (omni_hex_encode_bytes_lower(hx_raw, 2U, hx_str, 3U) == OMNI_BYTES_ROLLBACK)                          // | || [A.2.1] HEB_SM  ||
            && (omni_hex_decode_bytes_lower("dead", 4U, hx_out, 2U) == OMNI_BYTES_PROCEED)                           // | || [A.2.1] HDB_OK  ||
            && (hx_out[0] == 0xDEU) && (hx_out[1] == 0xADU)                                                          // | || [A.2.1] HDB_EQ  ||
            && (omni_hex_decode_bytes_lower("deAD", 4U, hx_out, 2U) == OMNI_BYTES_ROLLBACK)                          // | || [A.2.1] HDB_UP  ||
            && (hx_out[0] == 0xDEU) && (hx_out[1] == 0xADU);                                                         // | || [A.2.1] HDB_AT  ||
      }                                                                                                              // | || [A.2.1] HX_EX2  ||
    }                                                                                                                // | || [A.2.1] HX_CLS  ||
    {                                                                                                                // | || [A.2.1] FRZ_OPN ||
      uint8_t fz_src[4];                                                                                             // | || [A.2.1] FZ_SRC  ||
      uint8_t fz_dst[8];                                                                                             // | || [A.2.1] FZ_DST  ||
      fz_src[0] = 1U; fz_src[1] = 2U; fz_src[2] = 3U; fz_src[3] = 4U;                                                // | || [A.2.1] FZ_SET  ||
      fz_dst[0] = 9U; fz_dst[7] = 9U;                                                                                // | || [A.2.1] FZ_CNY  ||
      ops_a = ops_a                                                                                                  // | || [A.2.1] FZ_C0   ||
          && (omni_freeze_span_once(fz_dst, 2U, fz_src, 4U) == OMNI_BYTES_ROLLBACK)                                  // | || [A.2.1] FZ_OVC  ||
          && (fz_dst[0] == 9U)                                                                                       // | || [A.2.1] FZ_CN1  ||
          && (omni_freeze_span_once(fz_dst, sizeof(fz_dst), fz_dst, 4U) == OMNI_BYTES_ROLLBACK)                      // | || [A.2.1] FZ_OVL  ||
          && (fz_dst[0] == 9U)                                                                                       // | || [A.2.1] FZ_CN2  ||
          && (omni_freeze_span_once(fz_dst, sizeof(fz_dst), fz_src, 4U) == OMNI_BYTES_PROCEED)                       // | || [A.2.1] FZ_OK   ||
          && (fz_dst[0] == 1U) && (fz_dst[3] == 4U) && (fz_dst[4] == 0U) && (fz_dst[7] == 0U)                        // | || [A.2.1] FZ_PAD  ||
          && (omni_freeze_span_once(fz_dst, sizeof(fz_dst), fz_src, 0U) == OMNI_BYTES_AWAIT)                         // | || [A.2.1] FZ_AWT  ||
          && (fz_dst[0] == 0U);                                                                                      // | || [A.2.1] FZ_Z0   ||
    }                                                                                                                // | || [A.2.1] FRZ_CLS ||
  }                                                                                                                  // | || [A.2.1] EXT_CLS ||
  raw_b[3] = 9U;                                                                                                     // | || [A.2.1] FLIP_B  ||
  for (i = 0U; i < 259U; ++i) {                                                                                      // | || [A.2.1] LP_LS1  ||
    long_src[i] = 'A';                                                                                               // | || [A.2.1] LP_LS2  ||
  }                                                                                                                  // | || [A.2.1] LP_LSE  ||
  long_src[259] = '\0';                                                                                              // | || [A.2.1] LS_NUL  ||
  for (i = 0U; i < sizeof(long_dst); ++i) {                                                                          // | || [A.2.1] LP_LD1  ||
    long_dst[i] = 'Z';                                                                                               // | || [A.2.1] LP_LD2  ||
  }                                                                                                                  // | || [A.2.1] LP_LDE  ||
  clen = omni_copy_cstr_fixed(long_dst, sizeof(long_dst), long_src);                                                 // | || [A.2.1] DO_255  ||
  ops_b = !omni_ct_bytes_eq(raw_a, raw_b, sizeof(raw_a))                                                             // | || [A.2.1] OP_CT2  ||
      && (clen == (uint8_t)OMNI_BYTES_COPY_ABS_MAX) && (long_dst[254] == 'A')                                        // | || [A.2.1] OP_C255 ||
      && (long_dst[255] == '\0') && (long_dst[263] == '\0');                                                         // | || [A.2.1] OP_ZPAD ||
  omni_memzero_fixed((void *)OMNI_NULL, 4U);                                                                         // | || [A.2.1] Z_NUL   ||
  omni_memzero_fixed(raw_a, sizeof(raw_a));                                                                          // | || [A.2.1] Z_RA    ||
  omni_memzero_fixed(buf, sizeof(buf));                                                                              // | || [A.2.1] Z_BUF   ||
  omni_memzero_fixed(long_src, sizeof(long_src));                                                                    // | || [A.2.1] Z_LSRC  ||
  omni_memzero_fixed(long_dst, sizeof(long_dst));                                                                    // | || [A.2.1] Z_LDST  ||
  ops_b = ops_b && (raw_a[0] == 0U) && (raw_a[3] == 0U)                                                              // | || [A.2.1] Z_CHK1  ||
      && (buf[0] == '\0') && (long_dst[0] == '\0');                                                                  // | || [A.2.1] Z_CHK2  ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.copy_cap == seed.copy_cap)                                                                       // | || [A.2.1] SNK_2   ||
      && (guard_cfg.mode_mask == seed.mode_mask) && (guard_src == OMNI_BYTES_SRC_DATA);                              // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_BYTES_AWAIT) && (h2 < OMNI_BYTES_AWAIT)                                                  // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_BYTES_AWAIT) && (h4 < OMNI_BYTES_AWAIT),                                                     // | || [A.2.1] HLT_C2  ||
      OMNI_BYTES_HALT);                                                                                              // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_BYTES_HALT) || (h2 != OMNI_BYTES_HALT) || (h3 != OMNI_BYTES_HALT)                                  // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_BYTES_HALT) || !rbk_ok || !opt_ok || !ops_a || !ops_b,                                      // | || [A.2.1] RBK_C2  ||
      OMNI_BYTES_ROLLBACK);                                                                                          // | || [A.2.1] S2_RBK  ||
  return OMNI_BYTES_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 bytes self-audit combining Section 1 & Section 2 via T4 meet. */                        // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.2.1] RET_SA  ||
omni_bytes_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_bytes_t4_meet(omni_bytes_sec1_always_pass(true), omni_bytes_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool self-audit bridge for Floor 0 prelude.h & c_prelude_test.c consumers. */                      // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_prelude_bytes_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2.1] FN_LEG  ||
  return ((unsigned int)OMNI_PRELUDE_ORDER_SEALED != 0U)                                                             // | || [A.2.1] LEG_UP  ||
      && (omni_bytes_self_audit() == OMNI_BYTES_PROCEED);                                                          // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live byte-policy provenance + 4096B CT span gate via 4-Signal Quad.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops scrub disarming, provenance drift or >4096B spans.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F mode + ideal cap + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or step-down)   | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, >255B/5-bit) | NULL=HALT (self_audit!=+1 or 0x07 scrub)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Bounded CT Span Gate ]-------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (sizeof(uint8_t) == 1U) && (OMNI_PRELUDE_BYTES_REV == OMNI_U_CONST(5))                                           // | || [A.3.1] WIRE_2A ||
        && ((OMNI_BYTES_DEF_MODE & OMNI_BYTES_MODE_SCRUB) != OMNI_U_CONST(0)),                                       // | || [A.3.1] WIRE_2B ||
    prelude_bytes_leaf_wire,                                                                                         // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 0 bytes 1B byte, Rev 5 & mandatory 0x08 SCRUB invariant must hold"                              // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass internal bytes triad-gate core reusing caller-verified self_audit status. */                  // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_bytes_triad_gate_core_(                                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_bytes_cfg_t *probe_cfg,                                                                           // | || [A.3.1] FN_TGC2 ||
    omnicode_bytes_source_t caller_src,                                                                              // | || [A.3.1] FN_TCS  ||
    bool self_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC4 ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_bytes_cfg_t def_cfg = OMNI_BYTES_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_BYTES_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_bytes_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_BYTES_SRC_CONFIG, OMNI_BYTES_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  omnicode_bytes_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_bytes_source_t src = OMNI_BYTES_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_bytes_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(self_ok, OMNI_BYTES_HALT);                                                                      // | || [A.3.1] S3_HLT  ||
  st = omni_bytes_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_BYTES_HALT, OMNI_BYTES_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_BYTES_ROLLBACK, OMNI_BYTES_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_bytes_source_t exp_src = omni_bytes_source_is_fallback(caller_src)                                // | || [A.3.1] PRV_S1  ||
        ? OMNI_BYTES_SRC_DATA : caller_src;                                                                          // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.copy_cap == probe_cfg->copy_cap)                                                                // | || [A.3.1] PRV_D2  ||
        && (resolved.mode_mask == probe_cfg->mode_mask);                                                             // | || [A.3.1] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.copy_cap == def_cfg.copy_cap)                                                                   // | || [A.3.1] PRV_F2  ||
        && (resolved.mode_mask == def_cfg.mode_mask);                                                                // | || [A.3.1] PRV_F3  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_BYTES_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_BYTES_PROCEED, OMNI_BYTES_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_BYTES_PROCEED, OMNI_BYTES_PROCEED, OMNI_BYTES_AWAIT);                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 4B's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed byte policy card (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 full 0x0F suite), AWAIT (0 fallback/step-down), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.3.1] RET_TG  ||
omni_bytes_triad_gate(const omnicode_bytes_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  return omni_bytes_triad_gate_core_(probe_cfg, OMNI_BYTES_SRC_DATA,                                                 // | || [A.3.1] TG_DL1  ||
      omni_bytes_self_audit() == OMNI_BYTES_PROCEED,                                                                 // | || [A.3.1] TG_DL1B ||
      (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_DL2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live byte assertions to omni_bytes_triad_gate(). */                            // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.3.1] RET_S3  ||
omni_bytes_sec3_assertions(const omnicode_bytes_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_bytes_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Legacy int CT span triad gate delegating to omni_bytes_eval_span (4096B wall). */                         // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_prelude_bytes_triad_gate(                                                      // | || [A.3.1] FN_LTG  ||
    const uint8_t *a,                                                                                                // | || [A.3.1] PAR_A   ||
    const uint8_t *b,                                                                                                // | || [A.3.1] PAR_B   ||
    size_t len) OMNI_NOEXCEPT {                                                                                      // | || [A.3.1] PAR_LEN ||
  OMNI_TRIPWIRE_GATE(omni_prelude_bytes_self_audit(), -2);                                                           // | || [A.3.1] LTG_HLT ||
  return (int)omni_bytes_eval_span(a, b, len);                                                                     // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Span/Mode Edges & DAR_MAP | Z=0 EMERGENCE ]-----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes 0B/1B/4097B span edges, t4_meet laws, triad_gate convergence & publishes DAR_MAP pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Leaky span walls or disarmed scrub fracture sentinels/table.h, scan/parse.h & registers/types.h.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_bytes_edge_probe() + legacy bridge; A.4.2 binds DAR_MAP to error_codes.  | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (span edges + meet laws + 4-state triad_gate clear) | 0=AWAIT (scrub-only step-down)    | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (4097B or 0x1F mode leak) | NULL=HALT (disarmed 0x07 scrub passed 1-up triad_gate)     | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Span Corridor Edges, Semilattice Laws & 1-Layer-Up Convergence Probe ]----------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe 0B/1B/4097B span edges, t4_meet laws & 4-state triad_gate convergence. */                           // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.4.1] RET_EDG ||
omni_bytes_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_BYTES_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const uint16_t idl_c = (uint16_t)OMNI_BYTES_IDEAL_CAP;                                                             // | || [A.4.1] IDL_C   ||
  const unsigned int act_m = (unsigned int)OMNI_BYTES_DEF_MODE;                                                      // | || [A.4.1] ACT_M   ||
  const unsigned int full_m = (unsigned int)OMNI_BYTES_MODE_ALL;                                                     // | || [A.4.1] FULL_M  ||
  const omnicode_bytes_cfg_t act_cfg = OMNI_BYTES_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const enum omnicode_bytes_status exp_act = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_A1  ||
      act_m == full_m, OMNI_BYTES_PROCEED, OMNI_BYTES_AWAIT);                                                        // | || [A.4.1] EXP_A2  ||
  omnicode_bytes_cfg_t scrub_only;                                                                                   // | || [A.4.1] SCB_CF  ||
  omnicode_bytes_cfg_t over_mode;                                                                                    // | || [A.4.1] OVM_CF  ||
  omnicode_bytes_cfg_t no_scrub;                                                                                     // | || [A.4.1] NSC_CF  ||
  uint8_t raw_a[4];                                                                                                  // | || [A.4.1] RAW_A   ||
  uint8_t raw_b[4];                                                                                                  // | || [A.4.1] RAW_B   ||
  enum omnicode_bytes_status nsc_st;                                                                                 // | || [A.4.1] NSC_ST  ||
  bool span_ok;                                                                                                      // | || [A.4.1] SPN_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  scrub_only.version_tag = rev5;                                                                                     // | || [A.4.1] SCB_V   ||
  scrub_only.copy_cap = idl_c; scrub_only.mode_mask = (uint16_t)OMNI_BYTES_MODE_SCRUB;                               // | || [A.4.1] SCB_CM  ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.4.1] OVM_V   ||
  over_mode.copy_cap = idl_c; over_mode.mode_mask = OMNI_BYTES_OVER_MODE31;                                          // | || [A.4.1] OVM_CM  ||
  no_scrub.version_tag = rev5;                                                                                       // | || [A.4.1] NSC_V   ||
  no_scrub.copy_cap = idl_c; no_scrub.mode_mask = OMNI_BYTES_NO_SCRUB_MASK7;                                         // | || [A.4.1] NSC_CM  ||
  raw_a[0] = 7U; raw_a[1] = 8U; raw_a[2] = 9U; raw_a[3] = 10U;                                                       // | || [A.4.1] SET_A   ||
  raw_b[0] = 7U; raw_b[1] = 8U; raw_b[2] = 9U; raw_b[3] = 10U;                                                       // | || [A.4.1] SET_B   ||
  span_ok = (omni_bytes_eval_span(raw_a, raw_a, (size_t)OMNI_BYTES_EMPTY_LEN) == OMNI_BYTES_PROCEED)                 // | || [A.4.1] SP_0B   ||
      && (omni_bytes_eval_span(raw_a, raw_b, (size_t)OMNI_BYTES_SPAN_ABS_MIN)                                        // | || [A.4.1] SP_1E1  ||
          == OMNI_BYTES_PROCEED);                                                                                    // | || [A.4.1] SP_1E2  ||
  raw_b[0] = 99U;                                                                                                    // | || [A.4.1] FLIP_B0 ||
  span_ok = span_ok                                                                                                  // | || [A.4.1] SP_C2   ||
      && (omni_bytes_eval_span(raw_a, raw_b, (size_t)OMNI_BYTES_SPAN_ABS_MIN) == OMNI_BYTES_AWAIT)                   // | || [A.4.1] SP_1DF  ||
      && (omni_bytes_eval_span(raw_a, raw_a, OMNI_BYTES_OVER_SPAN65537) == OMNI_BYTES_ROLLBACK)                      // | || [A.4.1] SP_65K  ||
      && (omni_bytes_eval_span((const uint8_t *)OMNI_NULL, raw_b, 1U) == OMNI_BYTES_ROLLBACK);                       // | || [A.4.1] SP_NUL  ||
  meet_ok = (omni_bytes_t4_meet(OMNI_BYTES_PROCEED, OMNI_BYTES_HALT) == OMNI_BYTES_HALT)                             // | || [A.4.1] M_HLT   ||
      && (omni_bytes_t4_meet(OMNI_BYTES_AWAIT, OMNI_BYTES_ROLLBACK) == OMNI_BYTES_ROLLBACK)                          // | || [A.4.1] M_RBK   ||
      && (omni_bytes_t4_meet(OMNI_BYTES_PROCEED, OMNI_BYTES_AWAIT) == OMNI_BYTES_AWAIT)                              // | || [A.4.1] M_AWT   ||
      && (omni_bytes_t4_meet(OMNI_BYTES_PROCEED, OMNI_BYTES_PROCEED) == OMNI_BYTES_PROCEED);                         // | || [A.4.1] M_PRD   ||
  nsc_st = omni_bytes_triad_gate_core_(&no_scrub, OMNI_BYTES_SRC_DATA, true,                                         // | || [A.4.1] RUN_NS1 ||
      (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL);                                      // | || [A.4.1] RUN_NS2 ||
  OMNI_TRIPWIRE_GATE(nsc_st == OMNI_BYTES_HALT, OMNI_BYTES_HALT);                                                    // | || [A.4.1] EDG_HLT ||
  state_ok = (omni_bytes_triad_gate_core_(&act_cfg, OMNI_BYTES_SRC_DATA, true,                                       // | || [A.4.1] ST_AC1  ||
                  (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL)                           // | || [A.4.1] ST_AC2  ||
              == exp_act)                                                                                            // | || [A.4.1] ST_AC3  ||
      && (omni_bytes_triad_gate_core_(OMNI_NULL, OMNI_BYTES_SRC_DATA, true,                                          // | || [A.4.1] ST_NL1  ||
              (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL)                               // | || [A.4.1] ST_NL2  ||
          == OMNI_BYTES_AWAIT)                                                                                       // | || [A.4.1] ST_NL3  ||
      && (omni_bytes_triad_gate_core_(&scrub_only, OMNI_BYTES_SRC_DATA, true,                                        // | || [A.4.1] ST_SC1  ||
              (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL)                               // | || [A.4.1] ST_SC2  ||
          == OMNI_BYTES_AWAIT)                                                                                       // | || [A.4.1] ST_SC3  ||
      && (omni_bytes_triad_gate_core_(&over_mode, OMNI_BYTES_SRC_DATA, true,                                         // | || [A.4.1] ST_OV1  ||
              (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL)                               // | || [A.4.1] ST_OV2  ||
          == OMNI_BYTES_ROLLBACK);                                                                                   // | || [A.4.1] ST_OV3  ||
  all_ok = span_ok && meet_ok && state_ok;                                                                           // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_BYTES_PROCEED, OMNI_BYTES_ROLLBACK);                                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
/** @brief Legacy bool emergence bridge for Floor 0 prelude.h omni_prelude_edge_probe(). */                          // | || [A.4.1] DOC_LEP ||
OMNI_NODISCARD static inline bool omni_prelude_bytes_edge_probe(void) OMNI_NOEXCEPT {                                // | || [A.4.1] FN_LEP  ||
  return omni_bytes_edge_probe() == OMNI_BYTES_PROCEED;                                                            // ==| || [A.4.1] LEP_RET ||
}                                                                                                                    // | || [A.4.1] END_LEP ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=bytes.h:O.3..O.4    | res=R20 | code=T0.F0.BYTES.ERR_DISARMED_SCRUB_LOCK | 0xF3     | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=bytes.h:B.1..B.2    | res=R10 | code=T0.F0.BYTES.ERR_VOID_INTERFACE_REV | 0xFF      | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=bytes.h:resolve     | res=R15 | code=T0.F0.BYTES.ERR_SPAN_CEILING_BOUNDS | 0xF9     | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=sentinels+scan+reg  | res=R5  | code=T0.F0.BYTES.ERR_NULL_BUFFER_OR_SINK | 0xF4     | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_bytes_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI bytes control state into its corresponding CPI- clarity signal. */                        // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_bytes_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_bytes_si_to_cpi(enum omnicode_bytes_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_BYTES_PROCEED, OMNI_BYTES_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_BYTES_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_BYTES_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_BYTES_ROLLBACK, OMNI_BYTES_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_BYTES_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI bytes control rail value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.5.1] RET_C2S ||
omni_bytes_cpi_to_si(enum omnicode_bytes_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_BYTES_CPI_CLEAR, OMNI_BYTES_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_BYTES_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_BYTES_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_BYTES_CPI_THROW, OMNI_BYTES_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_BYTES_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_bytes_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_bytes_macro_from_ground(enum omnicode_bytes_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_BYTES_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_BYTES_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_BYTES_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_bytes_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_bytes_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_bytes_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] MAC_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_ORDER_SEALED != 0U) && omni_order_is_ready();                                       // | || [A.5.1] MAC_UP3 ||
  enum omnicode_bytes_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_bytes_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_BYTES_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_bytes_t4_meet(omni_bytes_sec2_never_fail(), omni_bytes_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_bytes_t4_meet(omni_bytes_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_bytes_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 bytes proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [A.5.1] RET_VRD ||
omni_bytes_audit_verdict(const omnicode_bytes_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] VRD_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_ORDER_SEALED != 0U) && omni_order_is_ready();                                       // | || [A.5.1] VRD_UP3 ||
  const enum omnicode_bytes_status s1 =                                                                              // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_bytes_sec1_always_pass(true), OMNI_BYTES_HALT);                                      // | || [A.5.1] VRD_S1B ||
  const enum omnicode_bytes_status s2 = omni_bytes_sec2_never_fail();                                                // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_bytes_t4_meet(s1, s2) >= OMNI_BYTES_AWAIT);                                               // | || [A.5.1] VRD_SA  ||
  const enum omnicode_bytes_status s3 = omni_bytes_triad_gate_core_(cfg, OMNI_BYTES_SRC_DATA, sa_ok,                 // | || [A.5.1] VRD_S3A ||
      (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL);                                      // | || [A.5.1] VRD_S3B ||
  const enum omnicode_bytes_status s4 = omni_bytes_edge_probe();                                                     // | || [A.5.1] VRD_S4  ||
  const enum omnicode_bytes_status gnd = omni_bytes_t4_meet(s1, omni_bytes_t4_meet(s2, s4));                         // | || [A.5.1] VRD_GN  ||
  const enum omnicode_bytes_cpi_signal mc =                                                                          // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_bytes_macro_from_ground(gnd), OMNI_BYTES_CPI_TRIP);                                  // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_bytes_t4_meet(omni_bytes_cpi_to_si(mc), s3), OMNI_BYTES_HALT);                  // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves fixed copy never wraps past 255B, volatile wipes clear stack memory cleanly,    : || [A.6] HUMAN     ||
// ||   :   and constant-time checks stop >4096B or null inputs without mutating caller memory before Block 5 seals out.: || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 4B [BYTES] 4x4 state-machine bench pinning 9 static asserts,  : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, 0x57 independence, Macro CPI- clarity & DAR_MAP. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 4B Baton   | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4B closing port (baton 0x57 -> prelude/scan).| || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Byte Primitives Execution & 20B Flight Card | Z=0 EXECUTION ]------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x57 passes independently of width/bits only after 0x08 SCRUB & Leaf 0..3B ready.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & Leaf 0..3B batons single-pass| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 4B Flight Card synthesizer returning resolved cfg/src (1x resolve). */                   // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_bytes_status omni_bytes_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_bytes_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_bytes_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_bytes_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_bytes_cfg_t res_cfg = OMNI_BYTES_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_bytes_source_t res_src = OMNI_BYTES_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [C.1.1] TRD_SL  ||
  const uint32_t ord_seal = (uint32_t)OMNI_PRELUDE_ORDER_SEALED;                                                     // | || [C.1.1] ORD_SL  ||
  const bool ord_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                       // | || [C.1.1] ORD_OK1 ||
      && (ord_seal != 0U) && omni_order_is_ready();                                                                  // | || [C.1.1] ORD_OK2 ||
  const uint8_t up_mask = (uint8_t)OMNI_CATCH_OR(ord_ok, OMNI_BYTES_UPSTREAM_MASK, 0U);                              // | || [C.1.1] UP_MSK  ||
  const bool up_ok = (up_mask == (uint8_t)OMNI_BYTES_UPSTREAM_MASK);                                                 // | || [C.1.1] UP_OK   ||
  enum omnicode_bytes_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_bytes_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_bytes_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_bytes_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_bytes_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_bytes_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_bytes_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_bytes_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_bytes_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_bytes_triad_gate_core_(cfg, caller_src, s2 == OMNI_BYTES_PROCEED, &res_cfg, &res_src);                   // | || [C.1.1] RUN_S3  ||
  s4 = omni_bytes_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_bytes_macro_from_ground(omni_bytes_t4_meet(s1, omni_bytes_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_BYTES_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_BYTES_HALT;                                                                                            // | || [C.1.1] UP_CL2  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_bytes_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_bytes_t4_meet(macro_st, s3), OMNI_BYTES_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_bytes_t4_meet(final_st, OMNI_BYTES_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_BYTES_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_BYTES_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_BYTES_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->copy_cap = res_cfg.copy_cap;                                                                             // | || [C.1.1] ST_CAP  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = up_mask;                                                                                 // | || [C.1.1] ST_UPM  ||
  out_card->cfg_injected = (uint8_t)OMNI_BYTES_CFG_INJECTED;                                                         // | || [C.1.1] ST_INJ  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 4B 20B Flight Card preserving caller 2-bit provenance (0..3). */                            // | || [C.1.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [C.1.1] RET_FF  ||
omni_bytes_flight_card_from(                                                                                         // | || [C.1.1] FN_FF1  ||
    const omnicode_bytes_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_bytes_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_bytes_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_bytes_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FF_DL1  ||
      (omnicode_bytes_cfg_t *)OMNI_NULL, (omnicode_bytes_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 4B 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x17 batons. */                  // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [C.1.1] RET_FC  ||
omni_bytes_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_bytes_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_bytes_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_bytes_flight_card_from(cfg, OMNI_BYTES_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [C.1.1] RET_EF  ||
omni_bytes_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_bytes_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_bytes_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF4  ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_bytes_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_bytes_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_bytes_cfg_t res_cfg = OMNI_BYTES_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_bytes_source_t res_src = OMNI_BYTES_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_bytes_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_bytes_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_bytes_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_BYTES_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_bytes_t4_meet(card_st, OMNI_BYTES_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_BYTES_HALT, OMNI_BYTES_ROLLBACK);                           // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_bytes_status                                                              // | || [C.1.1] RET_EX  ||
omni_bytes_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_bytes_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_bytes_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_bytes_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_bytes_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_bytes_execute_from(cfg, OMNI_BYTES_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 4B Flight Card commits baton 0x57 cleanly. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_bytes_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_bytes_cfg_t act_cfg = OMNI_BYTES_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_bytes_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_bytes_status st = omni_bytes_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_BYTES_AWAIT) && (card.upstream_mask == (uint8_t)OMNI_BYTES_UPSTREAM_MASK)                       // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_BYTES_CUMULATIVE_MASK);                       // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 4B ABI) ]-------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F suite, ideal cap & 0x17 clear; pass baton 0x57 )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, scrub-only or CT diff; rest 0x57 )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, >255B/4097B/null; baton 0 )     | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> disarmed 0x08 SCRUB, 0xFFFF poison or 0x17 baton breach )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 4B seal macros, and closes extern "C".  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream floors and ASM TUs verifiable header identity and clean C++ linkage closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[prelude.h, sentinels/table.h, scan/parse.h, reg]    | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 4B identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_BYTES_HEADER_ID "omnicode.track0.bedrock.prelude.bytes.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 4B Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_BYTES_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x57 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving safe 255B copy, 4096B CT spans & mandatory wipes   : || [C.5] HUMAN     ||
// ||   :   hold cleanly before handing baton 0x57 forward to prelude.h, sentinels, scan/parse.h & registers/types.h.   : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0x17 Leaf 0..3B readiness (width/bits-free 0x57 DAG), exporting HEADER_ID/SEALED and closing extern "C".    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, ideal cap & 0x17 clear, baton 0x57 passed.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, scrub-only or CT diff rests safely.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, >255B/4097B, 5-bit or null sink refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; disarmed 0x08 SCRUB, 0xFFFF poison or 0x17 baton breach locked.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Luke 11:38 (open:WEB) [C104.179[+-0++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_BYTES_H */
