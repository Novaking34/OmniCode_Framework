// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Leaf 1 208-Byte Packed RegBank ABI & Ops (C/C++)       | OUTER HULL       || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 3 Leaf 1 208-Byte Packed RegBank Struct, Init, Read & Write (bank.h) ]========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/bank.h                   | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.registers.bank.h                                                         | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 1 (Packed 208B RegBank Struct, 5 Offset Pins & Zero-Sink R/W)     | ||                 ||
// || | @archetype     bedrock_header | atomic_registers_leaf_1                                                         | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-28                                                                                       | ||                 ||
// || | @updated       2026-11-28                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` 208-byte snapshot)                            | ||                 ||
// || | @role          Own omnicode_regbank_t POD, 5 Compile-Time Layout Pins & O(1) Z0-Drop Read/Write Ops             | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 1)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust #[repr(C)] RegBank ABI Parity                      | ||                 ||
// || | @scale         O(1) 26-slot RAM R/W inside 208B (< half 512B sector); O(26) zero-heap bank clear                | ||                 ||
// || | @seams         in: registers/types.h | out: registers/{table,registers}.h, bedrock/registers/bank.rs            | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Exact 208B footprint (exec @ 0, csr @ 104, ext @ 168); zero libc & zero scan/ dependency.     | ||                 ||
// || |                3. Z0 discard sink reads 0 and drops writes silently; NULL or |idx| > 13 fails closed.           | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Micah 7:2                                                                                      : || [KJV 0] ANCHOR  ||
// ||   :   "The good man is perished out of the earth: and there is none upright among men: they all lie in wait for"  : ||                 ||
// ||   : @scripture_web John 3:29                                                                                      : || [WEB +1] LIGHT  ||
// ||   :   "He who has the bride is the bridegroom; but the friend of the bridegroom, who stands and hears him,"       : ||                 ||
// ||   : @principle     Pack 26 backed register slots into exact 208B silicon storage while keeping Z0 clean zero      : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d4a2274a6d6e6fa23fa6dcfc:459d8a355c750f589f44c501d0be5c4fe3a348cc043dba4c      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Provides the actual 208-byte pocket cabinet where live register values live while    : || [M.8] HUMAN     ||
// ||   :     keeping slot 0 (`discard`) permanently clean at zero.                                                     : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 1 isolating omnicode_regbank_t, 5 static ABI      : || [M.8] ENGINE    ||
// ||   :     offset pins, init/read/write primitives & self-audit atop Leaf 0 types.h cleanly without table overhead.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Packed 208B RegBank POD         | [Z:+1] OPN       || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 RegBank POD | O.5 Model | O.6 Gate                      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H                                                                     // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H                                                                     // | || [PIN] ONCE_GRD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 3 Leaf 0 Foundation & Extern C Firewall | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/registers/types.h"                                                                                 // | || [O.2] TYPES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Bank Stride & Sector Alignment Constants | Z=0 PINS ]-----------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Word byte stride separating consecutive stored RegBank slots (8 bytes). */                                // | || [O.3] DOC_STRD  ||
#define OMNI_REG_BANK_WORD_STRIDE OMNI_REG_WORD_BYTES                                                                // | || [O.3] STRIDE    ||
/** @brief Stored RegBank span in bytes matching OMNI_REGBANK_SIZE_BYTES (208 bytes). */                             // | || [O.3] DOC_SPAN  ||
#define OMNI_REG_BANK_BYTE_SPAN OMNI_REGBANK_SIZE_BYTES                                                              // | || [O.3] SPAN      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Packed 208-Byte C/C++/Rust/ASM ABI Snapshot Struct | Z=0 SURFACE ]-------------------------------------+ || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Packed 208-byte C/Rust ABI snapshot storing all 26 non-zero register slots. */                            // | || [O.4] DOC_BANK  ||
struct omnicode_regbank {                                                                                            // | || [O.4] ST_BANK   ||
  uint64_t exec[OMNI_REG_EXEC_COUNT];                                                                                // | || [O.4] BANK_EX   ||
  uint64_t csr[OMNI_REG_CSR_COUNT];                                                                                  // | || [O.4] BANK_CR   ||
  uint64_t ext[OMNI_REG_EXT_COUNT];                                                                                  // | || [O.4] BANK_ET   ||
};                                                                                                                   // | || [O.4] BANK_END  ||
typedef struct omnicode_regbank omnicode_regbank_t;                                                                  // | || [O.4] TD_BANK   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_SURFACE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Houses 26 live 64-bit pockets in one compact 208B struct (< half a disk sector).       : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Guarantees exact C99..C++23/Rust #[repr(C)] field layout (0/104/168).   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|zero_scan_dep=true                                 : || [O.6] POSTURE2  ||
// ||   : 208B RegBank layout anchored atop types.h; yielding cleanly to Block 3 init, read & write accessors.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Heap RegBank Init, Read & Write     | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Init Clear | [B.2] Checked Read & Write Ops | [B.3] WHY & Contract                || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Zero-Init Clear  : `omni_regbank_init` wipes all 26 stored slots with OMNI_NULL guard.       | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Checked R/W Ops  : `omni_regbank_read` & `omni_regbank_write` with Z0 drop & bounds traps.   | || [B.0] COG_2     ||
// || |  For Everyday Builders: Clears, reads, and writes register pockets cleanly while dropping `discard` writes.     | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Pure inline leaf bank accessors avoiding dynamic allocation and table coupling.       | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Zero-Heap RegBank Initialization | Z=0 COGS ]-------------------------------------------------+ || [B.1] INIT      ||
/** @brief Zero-initializes all 26 RAM-backed register slots inside a RegBank cleanly. */                            // | || [B.1] DOC_INIT  ||
static inline void omni_regbank_init(omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                       // | || [B.1] FN_INIT   ||
  size_t i = 0U;                                                                                                     // | || [B.1] INIT_I    ||
  if (bank == OMNI_NULL) { return; }                                                                                 // | || [B.1] INIT_NULL ||
  for (i = 0U; i < OMNI_REG_EXEC_COUNT; ++i) { bank->exec[i] = 0U; }                                                 // | || [B.1] LP_EXEC   ||
  for (i = 0U; i < OMNI_REG_CSR_COUNT; ++i) { bank->csr[i] = 0U; }                                                   // | || [B.1] LP_CSR    ||
  for (i = 0U; i < OMNI_REG_EXT_COUNT; ++i) { bank->ext[i] = 0U; }                                                   // | || [B.1] LP_EXT    ||
}                                                                                                                    // | || [B.1] END_INIT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: {Circle} Signed Index RegBank Read & Write Accessors | Z=0 COGS ]--------------------------------------+ || [B.2] RW_OPS    ||
/** @brief Reads slot index (-13..+13); Z0 always reads 0, out-of-bounds or NULL returns false. */                   // | || [B.2] DOC_READ  ||
OMNI_NODISCARD static inline bool omni_regbank_read(                                                                 // | || [B.2] FN_READ   ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.2] RD_P1     ||
    int8_t index,                                                                                                    // | || [B.2] RD_P2     ||
    uint64_t *out_val) OMNI_NOEXCEPT {                                                                               // | || [B.2] RD_P3     ||
  if (bank == OMNI_NULL || out_val == OMNI_NULL) { return false; }                                                   // | || [B.2] RD_NULL   ||
  if (index == 0) {                                                                                                  // | || [B.2] RD_ZERO   ||
    *out_val = 0U;                                                                                                   // | || [B.2] RD_SET0   ||
    return true;                                                                                                     // | || [B.2] RD_RET0   ||
  }                                                                                                                  // | || [B.2] RD_END0   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.2] RD_EXEC   ||
    *out_val = bank->exec[(size_t)(index - 1)];                                                                      // | || [B.2] RD_SETE   ||
    return true;                                                                                                     // | || [B.2] RD_RETE   ||
  }                                                                                                                  // | || [B.2] RD_ENDE   ||
  if (index <= -1 && index >= -8) {                                                                                  // | || [B.2] RD_CSR    ||
    *out_val = bank->csr[(size_t)((-index) - 1)];                                                                    // | || [B.2] RD_SETC   ||
    return true;                                                                                                     // | || [B.2] RD_RETC   ||
  }                                                                                                                  // | || [B.2] RD_ENDC   ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.2] RD_EXT    ||
    *out_val = bank->ext[(size_t)((-index) - 9)];                                                                    // | || [B.2] RD_SETX   ||
    return true;                                                                                                     // | || [B.2] RD_RETX   ||
  }                                                                                                                  // | || [B.2] RD_ENDX   ||
  return false;                                                                                                      // | || [B.2] RD_BAD    ||
}                                                                                                                    // | || [B.2] END_READ  ||
/** @brief Writes value into slot index; Z0 drops silently, out-of-bounds or NULL returns false. */                  // | || [B.2] DOC_WRITE ||
OMNI_NODISCARD static inline bool omni_regbank_write(                                                                // | || [B.2] FN_WRITE  ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.2] WR_P1     ||
    int8_t index,                                                                                                    // | || [B.2] WR_P2     ||
    uint64_t value) OMNI_NOEXCEPT {                                                                                  // | || [B.2] WR_P3     ||
  if (bank == OMNI_NULL) { return false; }                                                                           // | || [B.2] WR_NULL   ||
  if (index == 0) { return true; }                                                                                   // | || [B.2] WR_ZERO   ||
  if (index >= 1 && index <= OMNI_REG_ADDR_MAX) {                                                                    // | || [B.2] WR_EXEC   ||
    bank->exec[(size_t)(index - 1)] = value;                                                                         // | || [B.2] WR_SETE   ||
    return true;                                                                                                     // | || [B.2] WR_RETE   ||
  }                                                                                                                  // | || [B.2] WR_ENDE   ||
  if (index <= -1 && index >= -8) {                                                                                  // | || [B.2] WR_CSR    ||
    bank->csr[(size_t)((-index) - 1)] = value;                                                                       // | || [B.2] WR_SETC   ||
    return true;                                                                                                     // | || [B.2] WR_RETC   ||
  }                                                                                                                  // | || [B.2] WR_ENDC   ||
  if (index <= -9 && index >= OMNI_REG_ADDR_MIN) {                                                                   // | || [B.2] WR_EXT    ||
    bank->ext[(size_t)((-index) - 9)] = value;                                                                       // | || [B.2] WR_SETX   ||
    return true;                                                                                                     // | || [B.2] WR_RETX   ||
  }                                                                                                                  // | || [B.2] WR_ENDX   ||
  return false;                                                                                                      // | || [B.2] WR_BAD    ||
}                                                                                                                    // | || [B.2] END_WRITE ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_BODY    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ WHY: Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Keeps fast CPU pocket reads and writes isolated cleanly from table validation rules.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap, OMNI_NULL-guarded 208B RegBank accessors with Z0 drop.       : || [Z:-1] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [Z:-1] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] 5 Layout Pins, Self-Audit & Triad                    | OUTER HULL      || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] 5 ABI Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] 5 Static 208B ABI Pins : Locks exact size=208, exec=0, csr=104, ext=168, and <=256B fit.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Leaf 1 Self-Audit    : Proves Z0 sink drop, +4/-6/-13 R/W, OOB +/-14 & OMNI_NULL traps.      | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire : OMNI_TRIPWIRE + omni_reg_bank_triad_gate (NULL/OOB fail-closed).      | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Compile-Time 208B Size, Offset & Half-Sector Pins | Z=0 PINS ]--------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_1A ||
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES,                                                           // | || [A.1] ASSERT_1B ||
    regbank_exact_size_208,                                                                                          // | || [A.1] ASSERT_1C ||
    "omnicode_regbank_t must occupy exactly 208 bytes");                                                             // | || [A.1] ASSERT_1D ||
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
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] ASSERT_5A ||
    (sizeof(omnicode_regbank_t) * 2U) <= OMNI_SECTOR_SIZE_BYTES,                                                     // | || [A.1] ASSERT_5B ||
    regbank_fits_half_sector,                                                                                        // | || [A.1] ASSERT_5C ||
    "omnicode_regbank_t must fit inside half a 512-byte sector");                                                    // | || [A.1] ASSERT_5D ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Leaf 1 Zero-Heap RegBank Self-Audit | Z=0 AUDIT ]-------------------------------------------+ || [A.2] AUDIT     ||
/** @brief Audits Z0 zero-sink drop, +4/-6/-13 round-trips, OOB +/-14 & OMNI_NULL guards. */                         // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool omni_reg_bank_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.2] FN_SA     ||
  omnicode_regbank_t bank;                                                                                           // | || [A.2] VAR_BANK  ||
  uint64_t val = 999ULL;                                                                                             // | || [A.2] VAR_VAL   ||
  omni_regbank_init(&bank);                                                                                          // | || [A.2] INIT_BNK  ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_DISCARD, 0xCAFEULL) ||                                             // | || [A.2] CHK_Z0W   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_DISCARD, &val) || val != 0ULL) {                                    // | || [A.2] CHK_Z0R   ||
    return false;                                                                                                    // | || [A.2] RET_F1    ||
  }                                                                                                                  // | || [A.2] END_F1    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_IT, 42ULL) ||                                                      // | || [A.2] CHK_ITW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val) || val != 42ULL) {                                        // | || [A.2] CHK_ITR   ||
    return false;                                                                                                    // | || [A.2] RET_F2    ||
  }                                                                                                                  // | || [A.2] END_F2    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_CLOCK, 0x1234ULL) ||                                               // | || [A.2] CHK_CKW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_CLOCK, &val) || val != 0x1234ULL) {                                 // | || [A.2] CHK_CKR   ||
    return false;                                                                                                    // | || [A.2] RET_F3    ||
  }                                                                                                                  // | || [A.2] END_F3    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_EXT5, 0xBEEFULL) ||                                                // | || [A.2] CHK_EXW   ||
      !omni_regbank_read(&bank, (int8_t)OMNI_REG_EXT5, &val) || val != 0xBEEFULL) {                                  // | || [A.2] CHK_EXR   ||
    return false;                                                                                                    // | || [A.2] RET_F4    ||
  }                                                                                                                  // | || [A.2] END_F4    ||
  if (omni_regbank_read(&bank, (int8_t)14, &val) || omni_regbank_read(&bank, (int8_t)-14, &val) ||                   // | || [A.2] CHK_OOB   ||
      omni_regbank_write(OMNI_NULL, (int8_t)OMNI_REG_IT, 1ULL) ||                                                    // | || [A.2] CHK_NULL1 ||
      omni_regbank_read(OMNI_NULL, (int8_t)OMNI_REG_IT, &val)) {                                                     // | || [A.2] CHK_NULL2 ||
    return false;                                                                                                    // | || [A.2] RET_F5    ||
  }                                                                                                                  // | || [A.2] END_F5    ||
  return true;                                                                                                       // | || [A.2] RET_OK    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Leaf 1 RegBank Catch / Throw / Tripwire Gate | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: val!=0 (+1) | Await: val==0 or Z0 (0) | Throw: NULL/OOB read (-1) | Tripwire: 208B bank audit (-2)     : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (sizeof(omnicode_regbank_t) == OMNI_U_CONST(208)) &&                                                             // | || [A.3] WIRE_2    ||
        (OMNI_REGISTERS_INTERFACE_REV == OMNI_U_CONST(5)),                                                           // | || [A.3] WIRE_3    ||
    reg_bank_208b_wire,                                                                                              // | || [A.3] WIRE_4    ||
    "Tripwire: Floor 3 registers/bank.h must lock 208B omnicode_regbank_t and Rev 5"                                 // | || [A.3] WIRE_5    ||
);                                                                                                                   // | || [A.3] WIRE_E    ||
/** @brief Probes bank slot: +1 non-zero, 0 zero/Z0, -1 bad ptr/OOB, -2 audit halt. */                               // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int omni_reg_bank_triad_gate(                                                           // | || [A.3] FN_TG     ||
    const omnicode_regbank_t *bank,                                                                                  // | || [A.3] TG_P1     ||
    int8_t index) OMNI_NOEXCEPT {                                                                                    // | || [A.3] TG_P2     ||
  uint64_t val = 0ULL;                                                                                               // | || [A.3] TG_V      ||
  OMNI_TRIPWIRE_GATE(omni_reg_bank_self_audit(), -2);                                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(!omni_regbank_read(bank, index, &val), -1);                                                          // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(val != 0ULL, 1, 0);                                                                           // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms all 27 register pockets add up to 208B cleanly and Z0 stays safely zeroed.    : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 6 compile pins (5 layout asserts + 1 wire) & Leaf 1 self-audit.   : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=6             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Register Bank Close  | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Exports 208B RegBank POD & checked R/W ops only (no main()).       | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_REG_BANK_HEADER_ID & +1/0/-1/NULL switch states.              | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly ahead of table.h.   | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Closes OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H cleanly.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 3 Leaf 1 | Z=0 EXEC ]-----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 3 Leaf 1 omits runtime entrypoints & passes cleanly to table.h.       | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
// /** @brief Canonical Track 0 Floor 3 Leaf 1 identity seal matching Block 1 @id. */                                // | || [C.2] DOC_ID    ||
#define OMNI_REG_BANK_HEADER_ID "omnicode.track0.bedrock.registers.bank.h"                                           // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 208B omnicode_regbank_t layout offsets & read/write round-trips cleanly )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Zeroed pocket or Z0 discard read returned 0 safely awaiting next VM write )         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-bounds index (+/-14) or OMNI_NULL pointer failed closed cleanly )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static 208B layout assertion or Rev 5 pin drift locks RegBank storage cleanly )     | || [C.2] POS_4     ||
// || | - batons   : registers/{table,registers}.h | readers/ | chassis/probe.h | registers/bank.rs                     | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - --+ || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms live 208B CPU pocket storage fits cleanly in half a sector with safe Z0 drop. : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly ahead of table.h & registers.h. : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key John 13:35 (open:WEB) [C109.186[+-++-]]                                                  : || [C.5] THIRD_REF ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H */
