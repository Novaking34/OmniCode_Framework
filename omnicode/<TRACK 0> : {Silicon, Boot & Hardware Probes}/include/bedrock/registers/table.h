// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 3 Leaf 2 27-Slot RegisterTable, Verifier & Parity (C/C++)  | OUTER HULL     || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 3 Leaf 2 Canonical 27-Slot RegisterTable, Verifier & Equality (table.h) ]=====+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/table.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.registers.table.h                                                        | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 2 (27-Slot RegisterTable POD, ROM Seed, Verifier & Comparators)   | ||                 ||
// || | @archetype     bedrock_header | atomic_registers_leaf_2                                                         | ||                 ||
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
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_reg_table_t` 27-slot contract)                           | ||                 ||
// || | @role          Own PlaneSpec, RegSpec, RegTable, Seed Init, 13/13 Symmetry Prover & Table Equality Comparators  | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 2)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust RegisterTable POD Parity                           | ||                 ||
// || | @scale         O(27) compact ROM seed init, O(27^2) uniqueness/13-pair proof & byte-exact table equality check  | ||                 ||
// || | @seams         in: prelude/bytes.h, registers/{types,bank}.h | out: registers.h, readers/, registers/table.rs   | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero scan/ dependency; reuses Floor 0 omni_copy_cstr_fixed & Leaf 0 omni_reg_bytes_eq cleanly.| ||                 ||
// || |                3. Houses canonical omni_reg_spec_equal & omni_reg_tables_equal cleanly for readers & tests.     | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - --+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 21:16                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "And Ishbibenob, which was of the sons of the giant, the weight of whose spear weighed three hundred..."    : ||                 ||
// ||   : @scripture_web John 4:6                                                                                       : || [WEB +1] LIGHT  ||
// ||   :   "Jacob's well was there. Jesus therefore, being tired from his journey, sat down by the well. It was about" : ||                 ||
// ||   : @principle     Seed, verify, and compare all 27 register descriptors byte-for-byte with zero scan coupling    : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:240f6382cd9409ccac07e3d4:e03fe0a473393984ec2c83447ce3d91deef32496fa90131c      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Builds and checks the full 27-slot register blueprint table so disk schemas and VM   : || [M.8] HUMAN     ||
// ||   :     slots match cleanly in code names, offsets, and multi-CPU targets.                                        : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 2 owning RegisterTable PODs, ROM canonical seed,  : || [M.8] ENGINE    ||
// ||   :     13/13 symmetry verifier & moved equality comparators (using omni_reg_bytes_eq with zero scan/ import).    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Caps & RegisterTable PODs        | [Z:+1] OPN      || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Caps | O.4 Table PODs | O.5 Model | O.6 Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                    // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                    // | || [PIN] ONCE_GRD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Bytes & Floor 3 Lower Leaves Firewall (Zero scan/) | Z=0 FIREWALL ]----------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude/bytes.h"                                                                                   // | || [O.2] BYTES     ||
#include "bedrock/registers/types.h"                                                                                 // | || [O.2] TYPES     ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] BANK      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Fixed String Buffer Capacities | Z=0 PINS ]---------------------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Fixed capacity (4 B) for 3-trit NUL-terminated balanced tribble string. */                                // | || [O.3] DOC_TCAP  ||
#define OMNI_REG_TRIBBLE_CAP OMNI_U_CONST(4)                                                                         // | || [O.3] TCAP      ||
/** @brief Fixed capacity (8 B) for short register slot code ("Z0", "X+1", ...). */                                  // | || [O.3] DOC_CCAP  ||
#define OMNI_REG_CODE_CAP OMNI_U_CONST(8)                                                                            // | || [O.3] CCAP      ||
/** @brief Fixed capacity (16 B) for register name, group & multi-ISA label strings. */                              // | || [O.3] DOC_LCAP  ||
#define OMNI_REG_LABEL_CAP OMNI_U_CONST(16)                                                                          // | || [O.3] LCAP      ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Zero-Heap PlaneSpec, RegSpec, RegisterTable & Seed PODs | Z=0 SURFACE ]--------------------------------+ || [O.4] SURFACE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Contiguous polarity plane descriptor parsed from .toml or .tablet schemas. */                             // | || [O.4] DOC_PSPEC ||
struct omnicode_plane_spec {                                                                                         // | || [O.4] ST_PSPEC  ||
  uint8_t plane;                                                                                                     // | || [O.4] PS_PLANE  ||
  int8_t polarity;                                                                                                   // | || [O.4] PS_POL    ||
  int8_t index_min;                                                                                                  // | || [O.4] PS_IMIN   ||
  int8_t index_max;                                                                                                  // | || [O.4] PS_IMAX   ||
};                                                                                                                   // | || [O.4] PS_END    ||
typedef struct omnicode_plane_spec omnicode_plane_spec_t;                                                            // | || [O.4] TD_PSPEC  ||
/** @brief Fixed-size descriptor for one architectural register slot (-13..+13). */                                  // | || [O.4] DOC_RSPEC ||
struct omnicode_reg_spec {                                                                                           // | || [O.4] ST_RSPEC  ||
  int8_t index;                                                                                                      // | || [O.4] RS_IDX    ||
  char tribble[4];                                                                                                   // | || [O.4] RS_TRI    ||
  uint8_t plane;                                                                                                     // | || [O.4] RS_PLN    ||
  int16_t storage_offset_bytes;                                                                                      // | || [O.4] RS_OFF    ||
  uint8_t code_len;                                                                                                  // | || [O.4] RS_CLEN   ||
  char code[8];                                                                                                      // | || [O.4] RS_CODE   ||
  uint8_t name_len;                                                                                                  // | || [O.4] RS_NLEN   ||
  char name[16];                                                                                                     // | || [O.4] RS_NAME   ||
  uint8_t group_len;                                                                                                 // | || [O.4] RS_GLEN   ||
  char group[16];                                                                                                    // | || [O.4] RS_GRP    ||
  uint8_t x86_64_len;                                                                                                // | || [O.4] RS_XLEN   ||
  char x86_64[16];                                                                                                   // | || [O.4] RS_X86    ||
  uint8_t arm64_len;                                                                                                 // | || [O.4] RS_ALEN   ||
  char arm64[16];                                                                                                    // | || [O.4] RS_ARM    ||
  uint8_t riscv64_len;                                                                                               // | || [O.4] RS_RLEN   ||
  char riscv64[16];                                                                                                  // | || [O.4] RS_RV     ||
};                                                                                                                   // | || [O.4] RS_END    ||
typedef struct omnicode_reg_spec omnicode_reg_spec_t;                                                                // | || [O.4] TD_RSPEC  ||
/** @brief Full 27-slot register contract verified against .toml and .tablet ABI files. */                           // | || [O.4] DOC_TBL   ||
struct omnicode_reg_table {                                                                                          // | || [O.4] ST_TBL    ||
  int8_t address_min;                                                                                                // | || [O.4] TB_AMIN   ||
  int8_t address_max;                                                                                                // | || [O.4] TB_AMAX   ||
  uint8_t slots_total;                                                                                               // | || [O.4] TB_TOT    ||
  uint8_t stored_slots;                                                                                              // | || [O.4] TB_STOR   ||
  uint8_t word_bytes;                                                                                                // | || [O.4] TB_WBYTE  ||
  uint16_t regbank_size_bytes;                                                                                       // | || [O.4] TB_RBSZ   ||
  omnicode_plane_spec_t planes[OMNI_REG_PLANE_COUNT];                                                                // | || [O.4] TB_PLANES ||
  omnicode_reg_spec_t entries[OMNI_REG_SLOTS_TOTAL];                                                                 // | || [O.4] TB_ENTS   ||
};                                                                                                                   // | || [O.4] TB_END    ||
typedef struct omnicode_reg_table omnicode_reg_table_t;                                                              // | || [O.4] TD_TBL    ||
/** @brief Compact ROM seed row used by omni_reg_table_canonical without double-zeroing. */                          // | || [O.4] DOC_SEED  ||
struct omnicode_reg_seed {                                                                                           // | || [O.4] ST_SEED   ||
  int8_t index;                                                                                                      // | || [O.4] SD_IDX    ||
  uint8_t plane;                                                                                                     // | || [O.4] SD_PLN    ||
  int16_t storage_offset_bytes;                                                                                      // | || [O.4] SD_OFF    ||
  const char *tribble;                                                                                               // | || [O.4] SD_TRI    ||
  const char *code;                                                                                                  // | || [O.4] SD_CODE   ||
  const char *name;                                                                                                  // | || [O.4] SD_NAME   ||
  const char *group;                                                                                                 // | || [O.4] SD_GRP    ||
  const char *x86_64;                                                                                                // | || [O.4] SD_X86    ||
  const char *arm64;                                                                                                 // | || [O.4] SD_ARM    ||
  const char *riscv64;                                                                                               // | || [O.4] SD_RV     ||
};                                                                                                                   // | || [O.4] SD_END    ||
typedef struct omnicode_reg_seed omnicode_reg_seed_t;                                                                // | || [O.4] TD_SEED   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_SURFACE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Groups all 27 register definitions into one fixed-size table ready for validation.     : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Zero-heap PODs populated via Floor 0 omni_copy_cstr_fixed & compared    : || [O.5] ENGINE    ||
// ||   :   via omni_reg_bytes_eq cleanly with zero scan/ coupling.                                                     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|zero_scan_dep=true                                 : || [O.6] POSTURE2  ||
// ||   : RegisterTable & seed PODs anchored atop types.h + bank.h; yielding to Block 3 seed, verifier & equality.      : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Canonical Seed, Verifier & Equality      | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Seed & Init | [B.2] Verifier & Byte Comparators | [B.3] WHY & Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Seed & Init   : omni_set_reg_entry, omni_reg_table_zero, omni_reg_table_canonical.           | || [B.0] COG_1     ||
// || | - [B.2] {Circle}   Prove & Eq    : omni_reg_table_is_valid, omni_reg_spec_equal & omni_reg_tables_equal.        | || [B.0] COG_2     ||
// || |  For Everyday Builders: Builds the 27-slot register ledger and proves two blueprints match line for line.       | || [B.0] HUMAN     ||
// || |  For Systems Programmers: Zero-heap ROM seed builders + moved table comparators without scan/ headers.          | || [B.0] SYSTEMS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Fixed-Capacity Slot Entry Builder, Zero & Canonical Table Seed | Z=0 COGS ]-------------------+ || [B.1] SEED_INIT ||
/** @brief Populates one fixed-width register specification entry safely with OMNI_NULL guards. */                   // | || [B.1] DOC_SET   ||
static inline void omni_set_reg_entry(                                                                               // | || [B.1] FN_SET    ||
    omnicode_reg_spec_t *dst,                                                                                        // | || [B.1] ST_DST    ||
    int8_t index,                                                                                                    // | || [B.1] ST_IDX    ||
    const char *tribble,                                                                                             // | || [B.1] ST_TRI    ||
    const char *code,                                                                                                // | || [B.1] ST_CODE   ||
    const char *name,                                                                                                // | || [B.1] ST_NAME   ||
    uint8_t plane,                                                                                                   // | || [B.1] ST_PLN    ||
    const char *group,                                                                                               // | || [B.1] ST_GRP    ||
    int16_t storage_offset_bytes,                                                                                    // | || [B.1] ST_OFF    ||
    const char *x86_64,                                                                                              // | || [B.1] ST_X86    ||
    const char *arm64,                                                                                               // | || [B.1] ST_ARM    ||
    const char *riscv64) OMNI_NOEXCEPT {                                                                             // | || [B.1] ST_RV     ||
  if (dst == OMNI_NULL || tribble == OMNI_NULL) { return; }                                                          // | || [B.1] ST_NULL   ||
  dst->index = index;                                                                                                // | || [B.1] SET_IDX   ||
  dst->tribble[0] = tribble[0];                                                                                      // | || [B.1] SET_T0    ||
  dst->tribble[1] = tribble[1];                                                                                      // | || [B.1] SET_T1    ||
  dst->tribble[2] = tribble[2];                                                                                      // | || [B.1] SET_T2    ||
  dst->tribble[3] = '\0';                                                                                            // | || [B.1] SET_T3    ||
  dst->plane = plane;                                                                                                // | || [B.1] SET_PLN   ||
  dst->storage_offset_bytes = storage_offset_bytes;                                                                  // | || [B.1] SET_OFF   ||
  dst->code_len = omni_copy_cstr_fixed(dst->code, 8U, code);                                                         // | || [B.1] SET_CODE  ||
  dst->name_len = omni_copy_cstr_fixed(dst->name, 16U, name);                                                        // | || [B.1] SET_NAME  ||
  dst->group_len = omni_copy_cstr_fixed(dst->group, 16U, group);                                                     // | || [B.1] SET_GRP   ||
  dst->x86_64_len = omni_copy_cstr_fixed(dst->x86_64, 16U, x86_64);                                                  // | || [B.1] SET_X86   ||
  dst->arm64_len = omni_copy_cstr_fixed(dst->arm64, 16U, arm64);                                                     // | || [B.1] SET_ARM   ||
  dst->riscv64_len = omni_copy_cstr_fixed(dst->riscv64, 16U, riscv64);                                               // | || [B.1] SET_RV    ||
}                                                                                                                    // | || [B.1] END_SET   ||
/** @brief Zero-fills an omnicode_reg_table_t directly without redundant fixed-string copies. */                     // | || [B.1] DOC_ZRO   ||
static inline void omni_reg_table_zero(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                    // | || [B.1] FN_ZRO    ||
  size_t i = 0U;                                                                                                     // | || [B.1] ZR_I      ||
  size_t j = 0U;                                                                                                     // | || [B.1] ZR_J      ||
  if (out == OMNI_NULL) { return; }                                                                                  // | || [B.1] ZR_NULL   ||
  out->address_min = 0;                                                                                              // | || [B.1] ZR_AMIN   ||
  out->address_max = 0;                                                                                              // | || [B.1] ZR_AMAX   ||
  out->slots_total = 0U;                                                                                             // | || [B.1] ZR_TOT    ||
  out->stored_slots = 0U;                                                                                            // | || [B.1] ZR_STOR   ||
  out->word_bytes = 0U;                                                                                              // | || [B.1] ZR_WB     ||
  out->regbank_size_bytes = 0U;                                                                                      // | || [B.1] ZR_RBSZ   ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.1] ZR_PLP    ||
    out->planes[i].plane = 0U;                                                                                       // | || [B.1] ZR_P_ID   ||
    out->planes[i].polarity = 0;                                                                                     // | || [B.1] ZR_P_POL  ||
    out->planes[i].index_min = 0;                                                                                    // | || [B.1] ZR_P_MIN  ||
    out->planes[i].index_max = 0;                                                                                    // | || [B.1] ZR_P_MAX  ||
  }                                                                                                                  // | || [B.1] ZR_PEND   ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.1] ZR_ELP    ||
    omnicode_reg_spec_t *e = &out->entries[i];                                                                       // | || [B.1] ZR_E_PTR  ||
    e->index = 0;                                                                                                    // | || [B.1] ZR_E_IDX  ||
    e->tribble[0] = '0';                                                                                             // | || [B.1] ZR_E_T0   ||
    e->tribble[1] = '0';                                                                                             // | || [B.1] ZR_E_T1   ||
    e->tribble[2] = '0';                                                                                             // | || [B.1] ZR_E_T2   ||
    e->tribble[3] = '\0';                                                                                            // | || [B.1] ZR_E_T3   ||
    e->plane = 0U;                                                                                                   // | || [B.1] ZR_E_PLN  ||
    e->storage_offset_bytes = -1;                                                                                    // | || [B.1] ZR_E_OFF  ||
    e->code_len = 0U;                                                                                                // | || [B.1] ZR_E_CLN  ||
    e->name_len = 0U;                                                                                                // | || [B.1] ZR_E_NLN  ||
    e->group_len = 0U;                                                                                               // | || [B.1] ZR_E_GLN  ||
    e->x86_64_len = 0U;                                                                                              // | || [B.1] ZR_E_XLN  ||
    e->arm64_len = 0U;                                                                                               // | || [B.1] ZR_E_ALN  ||
    e->riscv64_len = 0U;                                                                                             // | || [B.1] ZR_E_RLN  ||
    for (j = 0U; j < 8U; ++j) { e->code[j] = '\0'; }                                                                 // | || [B.1] ZR_E_CLP  ||
    for (j = 0U; j < 16U; ++j) {                                                                                     // | || [B.1] ZR_E_SLP  ||
      e->name[j] = '\0';                                                                                             // | || [B.1] ZR_E_NM   ||
      e->group[j] = '\0';                                                                                            // | || [B.1] ZR_E_GR   ||
      e->x86_64[j] = '\0';                                                                                           // | || [B.1] ZR_E_X86  ||
      e->arm64[j] = '\0';                                                                                            // | || [B.1] ZR_E_ARM  ||
      e->riscv64[j] = '\0';                                                                                          // | || [B.1] ZR_E_RV   ||
    }                                                                                                                // | || [B.1] ZR_E_SEND ||
  }                                                                                                                  // | || [B.1] ZR_ELPEND ||
}                                                                                                                    // | || [B.1] END_ZRO   ||
/** @brief Populates canonical 27-slot ABI table matching registers.toml & registers.tablet 1:1. */                  // | || [B.1] DOC_CANON ||
static inline void omni_reg_table_canonical(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                               // | || [B.1] FN_CANON  ||
  static const omnicode_reg_seed_t seeds[OMNI_REG_SLOTS_TOTAL] = {                                                   // | || [B.1] SD_ARR    ||
      {0, 0U, -1, "000", "Z0", "discard", "zero_sink", "xor/drop", "XZR", "x0"},                                     // | || [B.1] SD_0      ||
      {1, 1U, 0, "00+", "X+1", "head", "nav", "RBX/RIP", "X19", "s1"},                                               // | || [B.1] SD_P1     ||
      {2, 1U, 8, "0+-", "X+2", "home", "nav", "RBP", "X29/FP", "s0/fp"},                                             // | || [B.1] SD_P2     ||
      {3, 1U, 16, "0+0", "X+3", "spool", "nav", "R12", "X20", "s2"},                                                 // | || [B.1] SD_P3     ||
      {4, 1U, 24, "0++", "X+4", "it", "value", "RAX", "X0/X21", "a0/s3"},                                            // | || [B.1] SD_P4     ||
      {5, 1U, 32, "+--", "X+5", "self", "pronoun", "RDI", "X22", "s4"},                                              // | || [B.1] SD_P5     ||
      {6, 1U, 40, "+-0", "X+6", "caller", "pronoun", "RSI", "X23", "s5"},                                            // | || [B.1] SD_P6     ||
      {7, 1U, 48, "+-+", "X+7", "other", "pronoun", "RDX", "X24", "s6"},                                             // | || [B.1] SD_P7     ||
      {8, 1U, 56, "+0-", "X+8", "state", "state", "RCX", "X25", "s7"},                                               // | || [B.1] SD_P8     ||
      {9, 1U, 64, "+00", "X+9", "turn", "state", "R8", "X26", "s8"},                                                 // | || [B.1] SD_P9     ||
      {10, 1U, 72, "+0+", "X+10", "bound", "state", "R9", "X27", "s9"},                                              // | || [B.1] SD_P10    ||
      {11, 1U, 80, "++-", "X+11", "from", "flow", "R10", "X28", "s10"},                                              // | || [B.1] SD_P11    ||
      {12, 1U, 88, "++0", "X+12", "into", "flow", "R11", "X9", "s11"},                                               // | || [B.1] SD_P12    ||
      {13, 1U, 96, "+++", "X+13", "link", "link", "R13", "X30/LR", "ra/x1"},                                         // | || [B.1] SD_P13    ||
      {-1, 2U, 104, "00-", "S-1", "root", "csr", "CR3/ptr", "TTBR0_EL1", "satp"},                                    // | || [B.1] SD_N1     ||
      {-2, 2U, 112, "0-+", "S-2", "part", "csr", "GDT/ptr", "VBAR/ptr", "region_base"},                              // | || [B.1] SD_N2     ||
      {-3, 2U, 120, "0-0", "S-3", "trans", "csr", "csr_slot", "csr_slot", "csr_slot"},                               // | || [B.1] SD_N3     ||
      {-4, 2U, 128, "0--", "S-4", "truth", "csr", "RFLAGS/err", "NZCV/ESR", "scause"},                               // | || [B.1] SD_N4     ||
      {-5, 2U, 136, "-++", "S-5", "guard", "csr", "CR0/CR4", "SCTLR_EL1", "mstatus"},                                // | || [B.1] SD_N5     ||
      {-6, 2U, 144, "-+0", "S-6", "clock", "csr", "RDTSC", "CNTVCT_EL0", "rdcycle"},                                 // | || [B.1] SD_N6     ||
      {-7, 2U, 152, "-+-", "S-7", "bus", "csr", "hal_ptr", "hal_ptr", "hal_ptr"},                                    // | || [B.1] SD_N7     ||
      {-8, 2U, 160, "-0+", "S-8", "cap", "csr", "u64_flags", "u64_flags", "u64_flags"},                              // | || [B.1] SD_N8     ||
      {-9, 3U, 168, "-00", "E-9", "ext1", "ext", "XMM/IRQ", "NEON/IRQ", "RVV/IRQ"},                                  // | || [B.1] SD_N9     ||
      {-10, 3U, 176, "-0-", "E-10", "ext2", "ext", "XMM/DMA", "NEON/DMA", "RVV/DMA"},                                // | || [B.1] SD_N10    ||
      {-11, 3U, 184, "--+", "E-11", "ext3", "ext", "XMM/AVX", "NEON/SVE", "RVV"},                                    // | || [B.1] SD_N11    ||
      {-12, 3U, 192, "--0", "E-12", "ext4", "ext", "gpu_cap", "gpu_cap", "gpu_cap"},                                 // | || [B.1] SD_N12    ||
      {-13, 3U, 200, "---", "E-13", "ext5", "ext", "pwr_csr", "pwr_csr", "pwr_csr"}                                  // | || [B.1] SD_N13    ||
  };                                                                                                                 // | || [B.1] SD_END    ||
  size_t i = 0U;                                                                                                     // | || [B.1] CN_I      ||
  if (out == OMNI_NULL) { return; }                                                                                  // | || [B.1] CN_NULL   ||
  out->address_min = OMNI_REG_ADDR_MIN;                                                                              // | || [B.1] CN_AMIN   ||
  out->address_max = OMNI_REG_ADDR_MAX;                                                                              // | || [B.1] CN_AMAX   ||
  out->slots_total = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                                  // | || [B.1] CN_TOT    ||
  out->stored_slots = (uint8_t)OMNI_REG_STORED_SLOTS;                                                                // | || [B.1] CN_STOR   ||
  out->word_bytes = (uint8_t)OMNI_REG_WORD_BYTES;                                                                    // | || [B.1] CN_WB     ||
  out->regbank_size_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [B.1] CN_RBSZ   ||
  out->planes[0].plane = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                     // | || [B.1] CN_P0_ID  ||
  out->planes[0].polarity = 0;                                                                                       // | || [B.1] CN_P0_PL  ||
  out->planes[0].index_min = 0;                                                                                      // | || [B.1] CN_P0_MN  ||
  out->planes[0].index_max = 0;                                                                                      // | || [B.1] CN_P0_MX  ||
  out->planes[1].plane = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                          // | || [B.1] CN_P1_ID  ||
  out->planes[1].polarity = 1;                                                                                       // | || [B.1] CN_P1_PL  ||
  out->planes[1].index_min = 1;                                                                                      // | || [B.1] CN_P1_MN  ||
  out->planes[1].index_max = 13;                                                                                     // | || [B.1] CN_P1_MX  ||
  out->planes[2].plane = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                           // | || [B.1] CN_P2_ID  ||
  out->planes[2].polarity = -1;                                                                                      // | || [B.1] CN_P2_PL  ||
  out->planes[2].index_min = -8;                                                                                     // | || [B.1] CN_P2_MN  ||
  out->planes[2].index_max = -1;                                                                                     // | || [B.1] CN_P2_MX  ||
  out->planes[3].plane = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                           // | || [B.1] CN_P3_ID  ||
  out->planes[3].polarity = -1;                                                                                      // | || [B.1] CN_P3_PL  ||
  out->planes[3].index_min = -13;                                                                                    // | || [B.1] CN_P3_MN  ||
  out->planes[3].index_max = -9;                                                                                     // | || [B.1] CN_P3_MX  ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.1] CN_LOOP   ||
    const omnicode_reg_seed_t *s = &seeds[i];                                                                        // | || [B.1] CN_PTR    ||
    omni_set_reg_entry(&out->entries[i], s->index, s->tribble, s->code, s->name, s->plane, s->group,                 // | || [B.1] CN_CALL1  ||
                       s->storage_offset_bytes, s->x86_64, s->arm64, s->riscv64);                                    // | || [B.1] CN_CALL2  ||
  }                                                                                                                  // | || [B.1] CN_ENDLP  ||
}                                                                                                                    // | || [B.1] END_CANON ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: {Circle} RegisterTable Verifier & Moved Byte Comparators | Z=0 COGS ]----------------------------------+ || [B.2] VERIFY_EQ ||
/** @brief Verifies 208B ABI layout, plane polarities, 13/13 tribble negation, and uniqueness. */                    // | || [B.2] DOC_VAL   ||
OMNI_NODISCARD static inline bool omni_reg_table_is_valid(                                                           // | || [B.2] FN_VAL    ||
    const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                                   // | || [B.2] FN_VAL_P  ||
  size_t i = 0U;                                                                                                     // | || [B.2] VL_I      ||
  size_t j = 0U;                                                                                                     // | || [B.2] VL_J      ||
  int8_t k = 0;                                                                                                      // | || [B.2] VL_K      ||
  if (t == OMNI_NULL) { return false; }                                                                              // | || [B.2] VL_NULL   ||
  if (t->address_min != OMNI_REG_ADDR_MIN || t->address_max != OMNI_REG_ADDR_MAX ||                                  // | || [B.2] VL_HDR1   ||
      t->slots_total != OMNI_REG_SLOTS_TOTAL || t->stored_slots != OMNI_REG_STORED_SLOTS ||                          // | || [B.2] VL_HDR2   ||
      t->word_bytes != OMNI_REG_WORD_BYTES || t->regbank_size_bytes != OMNI_REGBANK_SIZE_BYTES) {                    // | || [B.2] VL_HDR3   ||
    return false;                                                                                                    // | || [B.2] VL_RETH   ||
  }                                                                                                                  // | || [B.2] VL_ENDH   ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.2] VL_PLP    ||
    const omnicode_plane_spec_t *p = &t->planes[i];                                                                  // | || [B.2] VL_PPTR   ||
    if (p->plane != (uint8_t)i || p->polarity != omni_reg_plane_polarity((uint8_t)i) ||                              // | || [B.2] VL_PCHK1  ||
        p->index_min > p->index_max) {                                                                               // | || [B.2] VL_PCHK2  ||
      return false;                                                                                                  // | || [B.2] VL_RETP   ||
    }                                                                                                                // | || [B.2] VL_PEND   ||
  }                                                                                                                  // | || [B.2] VL_PLPEND ||
  if (t->entries[0].index != 0 || t->entries[0].plane != (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM ||                   // | || [B.2] VL_Z0_1   ||
      t->entries[0].storage_offset_bytes != -1 ||                                                                    // | || [B.2] VL_Z0_2   ||
      !omni_reg_bytes_eq(t->entries[0].tribble, "000", 3U)) {                                                        // | || [B.2] VL_Z0_3   ||
    return false;                                                                                                    // | || [B.2] VL_RETZ   ||
  }                                                                                                                  // | || [B.2] VL_ENDZ   ||
  for (k = 1; k <= 13; ++k) {                                                                                        // | || [B.2] VL_KLP    ||
    const omnicode_reg_spec_t *pos = &t->entries[(size_t)k];                                                         // | || [B.2] VL_PP     ||
    const omnicode_reg_spec_t *neg = &t->entries[(size_t)(13 + k)];                                                  // | || [B.2] VL_NP     ||
    char flip[4];                                                                                                    // | || [B.2] VL_FLIP1  ||
    char back[4];                                                                                                    // | || [B.2] VL_FLIP2  ||
    if (pos->index != k || neg->index != (int8_t)(-k) ||                                                             // | || [B.2] VL_KCHK1  ||
        pos->storage_offset_bytes != omni_reg_storage_offset(k) ||                                                   // | || [B.2] VL_KCHK2  ||
        neg->storage_offset_bytes != omni_reg_storage_offset((int8_t)(-k))) {                                        // | || [B.2] VL_KCHK3  ||
      return false;                                                                                                  // | || [B.2] VL_RETK1  ||
    }                                                                                                                // | || [B.2] VL_ENDK1  ||
    omni_tribble_negate(pos->tribble, flip);                                                                         // | || [B.2] VL_NEG1   ||
    omni_tribble_negate(neg->tribble, back);                                                                         // | || [B.2] VL_NEG2   ||
    if (!omni_reg_bytes_eq(flip, neg->tribble, 3U) || !omni_reg_bytes_eq(back, pos->tribble, 3U)) {                  // | || [B.2] VL_TCHK   ||
      return false;                                                                                                  // | || [B.2] VL_RETK2  ||
    }                                                                                                                // | || [B.2] VL_ENDK2  ||
  }                                                                                                                  // | || [B.2] VL_KLPEND ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] VL_ULP1   ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.2] VL_EPTR   ||
    if (e->plane != omni_reg_plane_for_index(e->index) || e->code_len == 0U || e->name_len == 0U ||                  // | || [B.2] VL_ECHK1  ||
        e->group_len == 0U || e->x86_64_len == 0U || e->arm64_len == 0U || e->riscv64_len == 0U) {                   // | || [B.2] VL_ECHK2  ||
      return false;                                                                                                  // | || [B.2] VL_RETE1  ||
    }                                                                                                                // | || [B.2] VL_ENDE1  ||
    for (j = i + 1U; j < OMNI_REG_SLOTS_TOTAL; ++j) {                                                                // | || [B.2] VL_ULP2   ||
      const omnicode_reg_spec_t *o = &t->entries[j];                                                                 // | || [B.2] VL_OPTR   ||
      if ((e->name_len == o->name_len && omni_reg_bytes_eq(e->name, o->name, e->name_len)) ||                        // | || [B.2] VL_UNQ1   ||
          (e->code_len == o->code_len && omni_reg_bytes_eq(e->code, o->code, e->code_len))) {                        // | || [B.2] VL_UNQ2   ||
        return false;                                                                                                // | || [B.2] VL_RETU   ||
      }                                                                                                              // | || [B.2] VL_ENDU   ||
    }                                                                                                                // | || [B.2] VL_ULP2E  ||
  }                                                                                                                  // | || [B.2] VL_ULP1E  ||
  return true;                                                                                                       // | || [B.2] VL_RETOK  ||
}                                                                                                                    // | || [B.2] END_VAL   ||
/** @brief Compares two omnicode_reg_spec_t slots over their active fields and lengths. */                           // | || [B.2] DOC_SEQ   ||
OMNI_NODISCARD static inline bool omni_reg_spec_equal(                                                               // | || [B.2] FN_SEQ    ||
    const omnicode_reg_spec_t *x,                                                                                    // | || [B.2] SEQ_P1    ||
    const omnicode_reg_spec_t *y) OMNI_NOEXCEPT {                                                                    // | || [B.2] SEQ_P2    ||
  if (x == OMNI_NULL || y == OMNI_NULL) { return false; }                                                            // | || [B.2] SEQ_NULL  ||
  if (x->index != y->index || x->plane != y->plane ||                                                                // | || [B.2] SEQ_HDR1  ||
      x->storage_offset_bytes != y->storage_offset_bytes ||                                                          // | || [B.2] SEQ_HDR2  ||
      !omni_reg_bytes_eq(x->tribble, y->tribble, 3U)) {                                                              // | || [B.2] SEQ_HDR3  ||
    return false;                                                                                                    // | || [B.2] SEQ_RETH  ||
  }                                                                                                                  // | || [B.2] SEQ_ENDH  ||
  if (x->code_len != y->code_len || x->name_len != y->name_len || x->group_len != y->group_len ||                    // | || [B.2] SEQ_LEN1  ||
      x->x86_64_len != y->x86_64_len || x->arm64_len != y->arm64_len ||                                              // | || [B.2] SEQ_LEN2A ||
      x->riscv64_len != y->riscv64_len) {                                                                            // | || [B.2] SEQ_LEN2B ||
    return false;                                                                                                    // | || [B.2] SEQ_RETL  ||
  }                                                                                                                  // | || [B.2] SEQ_ENDL  ||
  return omni_reg_bytes_eq(x->code, y->code, x->code_len) &&                                                         // | || [B.2] SEQ_CMP1  ||
         omni_reg_bytes_eq(x->name, y->name, x->name_len) &&                                                         // | || [B.2] SEQ_CMP2  ||
         omni_reg_bytes_eq(x->group, y->group, x->group_len) &&                                                      // | || [B.2] SEQ_CMP3  ||
         omni_reg_bytes_eq(x->x86_64, y->x86_64, x->x86_64_len) &&                                                   // | || [B.2] SEQ_CMP4  ||
         omni_reg_bytes_eq(x->arm64, y->arm64, x->arm64_len) &&                                                      // | || [B.2] SEQ_CMP5  ||
         omni_reg_bytes_eq(x->riscv64, y->riscv64, x->riscv64_len);                                                  // | || [B.2] SEQ_CMP6  ||
}                                                                                                                    // | || [B.2] END_SEQ   ||
/** @brief Compares two full 27-slot RegisterTables byte-for-byte with OMNI_NULL protection. */                      // | || [B.2] DOC_TEQ   ||
OMNI_NODISCARD static inline bool omni_reg_tables_equal(                                                             // | || [B.2] FN_TEQ    ||
    const omnicode_reg_table_t *a,                                                                                   // | || [B.2] TEQ_P1    ||
    const omnicode_reg_table_t *b) OMNI_NOEXCEPT {                                                                   // | || [B.2] TEQ_P2    ||
  size_t i = 0U;                                                                                                     // | || [B.2] TEQ_I     ||
  if (a == OMNI_NULL || b == OMNI_NULL) { return false; }                                                            // | || [B.2] TEQ_NULL  ||
  if (a->address_min != b->address_min || a->address_max != b->address_max ||                                        // | || [B.2] TEQ_HDR1  ||
      a->slots_total != b->slots_total || a->stored_slots != b->stored_slots ||                                      // | || [B.2] TEQ_HDR2  ||
      a->word_bytes != b->word_bytes || a->regbank_size_bytes != b->regbank_size_bytes) {                            // | || [B.2] TEQ_HDR3  ||
    return false;                                                                                                    // | || [B.2] TEQ_RETH  ||
  }                                                                                                                  // | || [B.2] TEQ_ENDH  ||
  for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {                                                                      // | || [B.2] TEQ_PLP   ||
    if (a->planes[i].plane != b->planes[i].plane ||                                                                  // | || [B.2] TEQ_P1    ||
        a->planes[i].polarity != b->planes[i].polarity ||                                                            // | || [B.2] TEQ_P2    ||
        a->planes[i].index_min != b->planes[i].index_min ||                                                          // | || [B.2] TEQ_P3    ||
        a->planes[i].index_max != b->planes[i].index_max) {                                                          // | || [B.2] TEQ_P4    ||
      return false;                                                                                                  // | || [B.2] TEQ_RETP  ||
    }                                                                                                                // | || [B.2] TEQ_ENDP  ||
  }                                                                                                                  // | || [B.2] TEQ_EPLP  ||
  for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {                                                                      // | || [B.2] TEQ_RLP   ||
    if (!omni_reg_spec_equal(&a->entries[i], &b->entries[i])) { return false; }                                      // | || [B.2] TEQ_RCMP  ||
  }                                                                                                                  // | || [B.2] TEQ_ERLP  ||
  return true;                                                                                                       // | || [B.2] TEQ_OK    ||
}                                                                                                                    // | || [B.2] END_TEQ   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_BODY    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ WHY: Dual-Audience Body WHY & @body_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Generates the 27-row register table and proves disk copies match compiled specs 1:1.   : || [Z:-1] HUMAN    ||
// ||   : For Systems Programmers & Architects: Zero-heap ROM seed builders + moved table comparators without scan/.    : || [Z:-1] ENGINE   ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [Z:-1] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [A.0..A.4] Table Capacity Pins, Self-Audit & Triad              | OUTER HULL      || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Gate | [A.4] Contract            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & AUDIT HANDSHAKE (AUDIT --> CLOSING) | Z=0 BENCH ]-------------------------------------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY] Static Capacity Pins   : Locks 4 plane count, 27 slots & 4/8/16B fixed capacities.             | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Leaf 2 Self-Audit    : Proves canonical() validity, table equality & zeroed inequality.      | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire : OMNI_TRIPWIRE + omni_reg_table_triad_gate (NULL/invalid fail-closed). | || [A.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Compile-Time RegisterTable Capacities & Slot Pins | Z=0 PINS ]--------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_PL_A  ||
    OMNI_REG_PLANE_COUNT == OMNI_U_CONST(4) && OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27),                             // | || [A.1] PIN_PL_B  ||
    reg_table_planes_and_slots,                                                                                      // | || [A.1] PIN_PL_U  ||
    "RegisterTable must model 4 planes and 27 slots cleanly");                                                       // | || [A.1] PIN_PL_C  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CP_A  ||
    (OMNI_REG_TRIBBLE_CAP == OMNI_U_CONST(4)) && (OMNI_REG_CODE_CAP == OMNI_U_CONST(8)) &&                           // | || [A.1] PIN_CP_B  ||
        (OMNI_REG_LABEL_CAP == OMNI_U_CONST(16)),                                                                    // | || [A.1] PIN_CP_C  ||
    reg_table_fixed_caps,                                                                                            // | || [A.1] PIN_CP_U  ||
    "RegSpec string buffers must lock at 4B, 8B, and 16B");                                                          // | || [A.1] PIN_CP_D  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Leaf 2 Zero-Heap RegisterTable Self-Audit | Z=0 AUDIT ]-------------------------------------+ || [A.2] AUDIT     ||
/** @brief Audits canonical RegisterTable generation, 13/13 validity, equality & inequality. */                      // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool omni_reg_table_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2] FN_SA     ||
  omnicode_reg_table_t a;                                                                                            // | || [A.2] SA_A      ||
  omnicode_reg_table_t b;                                                                                            // | || [A.2] SA_B      ||
  omnicode_reg_table_t z;                                                                                            // | || [A.2] SA_Z      ||
  omni_reg_table_canonical(&a);                                                                                      // | || [A.2] SA_CA     ||
  omni_reg_table_canonical(&b);                                                                                      // | || [A.2] SA_CB     ||
  omni_reg_table_zero(&z);                                                                                           // | || [A.2] SA_CZ     ||
  if (!omni_reg_table_is_valid(&a) || omni_reg_table_is_valid(OMNI_NULL) ||                                          // | || [A.2] SA_VALA   ||
      omni_reg_table_is_valid(&z)) {                                                                                 // | || [A.2] SA_VAL    ||
    return false;                                                                                                    // | || [A.2] SA_RF1    ||
  }                                                                                                                  // | || [A.2] SA_EF1    ||
  if (!omni_reg_tables_equal(&a, &b) || omni_reg_tables_equal(&a, &z) ||                                             // | || [A.2] SA_EQ1    ||
      omni_reg_tables_equal(&a, OMNI_NULL)) {                                                                        // | || [A.2] SA_EQ2    ||
    return false;                                                                                                    // | || [A.2] SA_RF2    ||
  }                                                                                                                  // | || [A.2] SA_EF2    ||
  b.entries[14].tribble[0] = '+';                                                                                    // | || [A.2] SA_BRK1   ||
  b.entries[14].tribble[1] = '+';                                                                                    // | || [A.2] SA_BRK2   ||
  b.entries[14].tribble[2] = '+';                                                                                    // | || [A.2] SA_BRK3   ||
  if (omni_reg_table_is_valid(&b) || omni_reg_tables_equal(&a, &b)) { return false; }                                // | || [A.2] SA_RF3    ||
  return true;                                                                                                       // | || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Leaf 2 RegisterTable Catch / Throw / Tripwire Gate | AUDIT --> CLOSING ]-----------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - --+ || [Z:-1] TRIAD    ||
// ||   : Catch: valid table (+1) | Await: zeroed struct (0) | Throw: NULL/corrupt (-1) | Tripwire: 27-slot audit (-2)  : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_REG_PLANE_COUNT == OMNI_U_CONST(4)) &&                                                                     // | || [A.3] WIRE_2    ||
        (OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27)),                                                                  // | || [A.3] WIRE_3    ||
    reg_table_contract_wire,                                                                                         // | || [A.3] WIRE_4    ||
    "Tripwire: Floor 3 registers/table.h must preserve 4 planes and 27 slots"                                        // | || [A.3] WIRE_5    ||
);                                                                                                                   // | || [A.3] WIRE_E    ||
/** @brief Inspects RegisterTable: +1 valid, 0 zeroed, -1 corrupt/NULL, -2 halt. */                                  // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int omni_reg_table_triad_gate(                                                          // | || [A.3] FN_TG     ||
    const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                                   // | || [A.3] TG_P1     ||
  OMNI_TRIPWIRE_GATE(omni_reg_table_self_audit(), -2);                                                               // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(t == OMNI_NULL, -1);                                                                                 // | || [A.3] TG_NULL   ||
  if (t->slots_total == 0U) { return 0; }                                                                            // | || [A.3] TG_AWAIT  ||
  return OMNI_CATCH_OR(omni_reg_table_is_valid(t), 1, -1);                                                           // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms all 27 register descriptors pass 13/13 mirror checks before readers load.     : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 3 compile pins (2 asserts + 1 wire) & Leaf 2 equality audit.      : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=3             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT2 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Register Table Close | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] [OMIT] | [C.2] Seal & T4 | [C.3] Polyglot | [C.4] WHY | [C.5] 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] [OMITTED] Pure Atomic Leaf  : Exports RegisterTable PODs, canonical() & comparators (no main()). | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_REG_TABLE_HEADER_ID & +1/0/-1/NULL switch states.             | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" ahead of registers.h/readers| || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key & EOF Guard Close  : Closes OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H cleanly.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] [OMITTED] Pure Atomic Floor 3 Leaf 2 | Z=0 EXEC ]-----------------------------------------------+ || [C.1] OMITTED   ||
// || | NOTE (Drivers & Pure Headers): Pure Floor 3 Leaf 2 omits runtime entrypoints & passes cleanly to registers.h.   | || [C.1] FORM_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
// /** @brief Canonical Track 0 Floor 3 Leaf 2 identity seal matching Block 1 @id. */                                // | || [C.2] DOC_ID    ||
#define OMNI_REG_TABLE_HEADER_ID "omnicode.track0.bedrock.registers.table.h"                                         // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 27-slot canonical table, 13/13 symmetry & byte-exact equality cleanly )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Zeroed placeholder table awaiting dual .toml/.tablet reader hydration cleanly )     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Skewed plane/offset, duplicate code/name, or OMNI_NULL table rejected cleanly )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static capacity pin or table self-audit failure locks reader comparison )           | || [C.2] POS_4     ||
// || | - batons   : registers/registers.h | readers/registers.h | registers/table.rs | c_dual_reader_parity.c          | || [C.2] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms 27 named register rules & multi-CPU labels verify cleanly before parsing disk.: || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ & exports moved equality comparators.   : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: OUTWARD 3RD KEY WITNESS (FROM M.7 KJV+WEB) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - -+ || [C.5] THIRD_KEY ||
// ||   : @scripture_third_key Acts 20:18 (open:WEB) [C113.193[+0-00]]                                                  : || [C.5] THIRD_REF ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - --+ ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H */
