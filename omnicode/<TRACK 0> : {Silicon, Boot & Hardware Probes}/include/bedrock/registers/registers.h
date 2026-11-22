/*
================================================================================
BLOCK 1: METADATA BLOCK
( Track 0 Polyglot C/C++ 208-Byte Signed Tribble RegBank -13..0..+13 )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          include/bedrock/registers/registers.h
@id            omnicode.track0.bedrock.registers.h
@layer         Track 0 Layer 1 - Polyglot C/C++ Bedrock Header (Registers)
@archetype     bedrock_header | zero_heap_regbank_abi
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t`)
@role          Expose 208-Byte 27-Slot Register ABI Across C99..23 & C++20..23
@maturity      Leg 0 Pass 1 Polyglot C/C++ ABI Header (ALLOC_ZERO_HEAP)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Freestanding
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Zero <stdio.h>, <stdlib.h>, or <string.h>; ALLOC_ZERO_HEAP.
               3. Explicit non-anonymous tags + extern "C" linkage guards.
               4. Exact 208-byte layout matching Rust #[repr(C)] RegBank.
================================================================================
*/

#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_H
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_H

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Sentinel Dependency, ABI Layout Constants & Non-Anonymous C/C++ Structs )
================================================================================
*/

#include "bedrock/sentinels/sentinels.h"

#ifdef __cplusplus
extern "C" {
#endif

/* -----------------------------------------------------------------------------
 * Sub-Assembly 2.1: Signed Tribble Bounds & 208-Byte Memory Geometry Constants
 * -------------------------------------------------------------------------- */

#define OMNI_REG_ADDR_MIN             (-13)
#define OMNI_REG_ADDR_MAX             13
#define OMNI_REG_SLOTS_TOTAL          27U
#define OMNI_REG_STORED_SLOTS         26U
#define OMNI_REG_ZERO_SINK_INDEX      0
#define OMNI_REG_WORD_BITS            64U
#define OMNI_REG_WORD_BYTES           8U
#define OMNI_REGBANK_SIZE_BYTES       208U
#define OMNI_REGBANK_EXEC_OFFSET      0U
#define OMNI_REGBANK_CSR_OFFSET       104U
#define OMNI_REGBANK_EXT_OFFSET       168U
#define OMNI_SECTOR_SIZE_BYTES        512U
#define OMNI_REG_PLANE_COUNT          4U

/* -----------------------------------------------------------------------------
 * Sub-Assembly 2.2: Named Polarity Enums, Slot Indices & POD ABI Structures
 * -------------------------------------------------------------------------- */

enum omnicode_reg_plane {
    OMNI_PLANE_CENTER_EQUILIBRIUM = 0,
    OMNI_PLANE_EXEC_POSITIVE = 1,
    OMNI_PLANE_CSR_NEGATIVE = 2,
    OMNI_PLANE_EXT_RESERVED = 3
};

enum omnicode_reg_index {
    OMNI_REG_DISCARD = 0,
    OMNI_REG_HEAD = 1,
    OMNI_REG_HOME = 2,
    OMNI_REG_SPOOL = 3,
    OMNI_REG_IT = 4,
    OMNI_REG_SELF = 5,
    OMNI_REG_CALLER = 6,
    OMNI_REG_OTHER = 7,
    OMNI_REG_STATE = 8,
    OMNI_REG_TURN = 9,
    OMNI_REG_BOUND = 10,
    OMNI_REG_FROM = 11,
    OMNI_REG_INTO = 12,
    OMNI_REG_LINK = 13,
    OMNI_REG_ROOT = -1,
    OMNI_REG_PART = -2,
    OMNI_REG_TRANS = -3,
    OMNI_REG_TRUTH = -4,
    OMNI_REG_GUARD = -5,
    OMNI_REG_CLOCK = -6,
    OMNI_REG_BUS = -7,
    OMNI_REG_CAP = -8,
    OMNI_REG_EXT1 = -9,
    OMNI_REG_EXT2 = -10,
    OMNI_REG_EXT3 = -11,
    OMNI_REG_EXT4 = -12,
    OMNI_REG_EXT5 = -13
};

struct omnicode_regbank {
    uint64_t exec[13];
    uint64_t csr[8];
    uint64_t ext[5];
};
typedef struct omnicode_regbank omnicode_regbank_t;

struct omnicode_plane_spec {
    uint8_t plane;
    int8_t polarity;
    int8_t index_min;
    int8_t index_max;
};
typedef struct omnicode_plane_spec omnicode_plane_spec_t;

struct omnicode_reg_spec {
    int8_t index;
    char tribble[4];
    uint8_t plane;
    int16_t storage_offset_bytes;
    uint8_t code_len;
    char code[8];
    uint8_t name_len;
    char name[16];
    uint8_t group_len;
    char group[16];
    uint8_t x86_64_len;
    char x86_64[16];
    uint8_t arm64_len;
    char arm64[16];
    uint8_t riscv64_len;
    char riscv64[16];
};
typedef struct omnicode_reg_spec omnicode_reg_spec_t;

struct omnicode_reg_table {
    int8_t address_min;
    int8_t address_max;
    uint8_t slots_total;
    uint8_t stored_slots;
    uint8_t word_bytes;
    uint16_t regbank_size_bytes;
    omnicode_plane_spec_t planes[OMNI_REG_PLANE_COUNT];
    omnicode_reg_spec_t entries[OMNI_REG_SLOTS_TOTAL];
};
typedef struct omnicode_reg_table omnicode_reg_table_t;

/*
================================================================================
BLOCK 3: BODY BLOCK
( Zero-Heap RegBank Read/Write, Tribble Symmetry & Canonical ABI Initializer )
================================================================================
*/

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.1: Static Inline RegBank Init, Indexing & Read/Write
 * -------------------------------------------------------------------------- */

static inline void omni_regbank_init(omnicode_regbank_t *bank) {
    size_t i = 0U;
    for (i = 0U; i < 13U; ++i) {
        bank->exec[i] = 0U;
    }
    for (i = 0U; i < 8U; ++i) {
        bank->csr[i] = 0U;
    }
    for (i = 0U; i < 5U; ++i) {
        bank->ext[i] = 0U;
    }
}

static inline int omni_reg_canonical_slot(int8_t index) {
    if (index == 0) {
        return 0;
    }
    if (index >= 1 && index <= 13) {
        return (int)index;
    }
    if (index <= -1 && index >= -13) {
        return 13 + (int)(-index);
    }
    return -1;
}

static inline int16_t omni_reg_storage_offset(int8_t index) {
    if (index == 0) {
        return -1;
    }
    if (index >= 1 && index <= 13) {
        return (int16_t)(((int)index - 1) * 8);
    }
    if (index <= -1 && index >= -13) {
        return (int16_t)(104 + (((int)(-index) - 1) * 8));
    }
    return -2;
}

static inline bool omni_regbank_read(
    const omnicode_regbank_t *bank,
    int8_t index,
    uint64_t *out_val
) {
    if (index == 0) {
        *out_val = 0U;
        return true;
    }
    if (index >= 1 && index <= 13) {
        *out_val = bank->exec[(size_t)(index - 1)];
        return true;
    }
    if (index <= -1 && index >= -8) {
        *out_val = bank->csr[(size_t)((-index) - 1)];
        return true;
    }
    if (index <= -9 && index >= -13) {
        *out_val = bank->ext[(size_t)((-index) - 9)];
        return true;
    }
    return false;
}

static inline bool omni_regbank_write(
    omnicode_regbank_t *bank,
    int8_t index,
    uint64_t value
) {
    if (index == 0) {
        return true;
    }
    if (index >= 1 && index <= 13) {
        bank->exec[(size_t)(index - 1)] = value;
        return true;
    }
    if (index <= -1 && index >= -8) {
        bank->csr[(size_t)((-index) - 1)] = value;
        return true;
    }
    if (index <= -9 && index >= -13) {
        bank->ext[(size_t)((-index) - 9)] = value;
        return true;
    }
    return false;
}

static inline void omni_tribble_negate(const char tri[3], char out[4]) {
    size_t i = 0U;
    for (i = 0U; i < 3U; ++i) {
        if (tri[i] == '+') {
            out[i] = '-';
        } else if (tri[i] == '-') {
            out[i] = '+';
        } else {
            out[i] = '0';
        }
    }
    out[3] = '\0';
}

/* -----------------------------------------------------------------------------
 * Sub-Assembly 3.2: Canonical Zero-Heap RegisterTable Initializer
 * -------------------------------------------------------------------------- */

static inline void omni_set_reg_entry(
    omnicode_reg_spec_t *dst,
    int8_t index,
    const char *tribble,
    const char *code,
    const char *name,
    uint8_t plane,
    const char *group,
    int16_t storage_offset_bytes,
    const char *x86_64,
    const char *arm64,
    const char *riscv64
) {
    dst->index = index;
    dst->tribble[0] = tribble[0];
    dst->tribble[1] = tribble[1];
    dst->tribble[2] = tribble[2];
    dst->tribble[3] = '\0';
    dst->plane = plane;
    dst->storage_offset_bytes = storage_offset_bytes;
    dst->code_len = omni_copy_cstr_fixed(dst->code, 8U, code);
    dst->name_len = omni_copy_cstr_fixed(dst->name, 16U, name);
    dst->group_len = omni_copy_cstr_fixed(dst->group, 16U, group);
    dst->x86_64_len = omni_copy_cstr_fixed(dst->x86_64, 16U, x86_64);
    dst->arm64_len = omni_copy_cstr_fixed(dst->arm64, 16U, arm64);
    dst->riscv64_len = omni_copy_cstr_fixed(dst->riscv64, 16U, riscv64);
}

static inline void omni_reg_table_zero(omnicode_reg_table_t *out) {
    size_t i = 0U;
    out->address_min = 0;
    out->address_max = 0;
    out->slots_total = 0U;
    out->stored_slots = 0U;
    out->word_bytes = 0U;
    out->regbank_size_bytes = 0U;
    for (i = 0U; i < OMNI_REG_PLANE_COUNT; ++i) {
        out->planes[i].plane = 0U;
        out->planes[i].polarity = 0;
        out->planes[i].index_min = 0;
        out->planes[i].index_max = 0;
    }
    for (i = 0U; i < OMNI_REG_SLOTS_TOTAL; ++i) {
        omni_set_reg_entry(&out->entries[i], 0, "000", "", "", 0U, "", -1, "", "", "");
    }
}

static inline void omni_reg_table_canonical(omnicode_reg_table_t *out) {
    omni_reg_table_zero(out);
    out->address_min = OMNI_REG_ADDR_MIN;
    out->address_max = OMNI_REG_ADDR_MAX;
    out->slots_total = (uint8_t)OMNI_REG_SLOTS_TOTAL;
    out->stored_slots = (uint8_t)OMNI_REG_STORED_SLOTS;
    out->word_bytes = (uint8_t)OMNI_REG_WORD_BYTES;
    out->regbank_size_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;

    out->planes[0].plane = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;
    out->planes[0].polarity = 0;
    out->planes[0].index_min = 0;
    out->planes[0].index_max = 0;

    out->planes[1].plane = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;
    out->planes[1].polarity = 1;
    out->planes[1].index_min = 1;
    out->planes[1].index_max = 13;

    out->planes[2].plane = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;
    out->planes[2].polarity = -1;
    out->planes[2].index_min = -8;
    out->planes[2].index_max = -1;

    out->planes[3].plane = (uint8_t)OMNI_PLANE_EXT_RESERVED;
    out->planes[3].polarity = -1;
    out->planes[3].index_min = -13;
    out->planes[3].index_max = -9;

    omni_set_reg_entry(&out->entries[0], 0, "000", "Z0", "discard",
        OMNI_PLANE_CENTER_EQUILIBRIUM, "zero_sink", -1, "xor/drop", "XZR", "x0");
    omni_set_reg_entry(&out->entries[1], 1, "00+", "X+1", "head",
        OMNI_PLANE_EXEC_POSITIVE, "nav", 0, "RBX/RIP", "X19", "s1");
    omni_set_reg_entry(&out->entries[2], 2, "0+-", "X+2", "home",
        OMNI_PLANE_EXEC_POSITIVE, "nav", 8, "RBP", "X29/FP", "s0/fp");
    omni_set_reg_entry(&out->entries[3], 3, "0+0", "X+3", "spool",
        OMNI_PLANE_EXEC_POSITIVE, "nav", 16, "R12", "X20", "s2");
    omni_set_reg_entry(&out->entries[4], 4, "0++", "X+4", "it",
        OMNI_PLANE_EXEC_POSITIVE, "value", 24, "RAX", "X0/X21", "a0/s3");
    omni_set_reg_entry(&out->entries[5], 5, "+--", "X+5", "self",
        OMNI_PLANE_EXEC_POSITIVE, "pronoun", 32, "RDI", "X22", "s4");
    omni_set_reg_entry(&out->entries[6], 6, "+-0", "X+6", "caller",
        OMNI_PLANE_EXEC_POSITIVE, "pronoun", 40, "RSI", "X23", "s5");
    omni_set_reg_entry(&out->entries[7], 7, "+-+", "X+7", "other",
        OMNI_PLANE_EXEC_POSITIVE, "pronoun", 48, "RDX", "X24", "s6");
    omni_set_reg_entry(&out->entries[8], 8, "+0-", "X+8", "state",
        OMNI_PLANE_EXEC_POSITIVE, "state", 56, "RCX", "X25", "s7");
    omni_set_reg_entry(&out->entries[9], 9, "+00", "X+9", "turn",
        OMNI_PLANE_EXEC_POSITIVE, "state", 64, "R8", "X26", "s8");
    omni_set_reg_entry(&out->entries[10], 10, "+0+", "X+10", "bound",
        OMNI_PLANE_EXEC_POSITIVE, "state", 72, "R9", "X27", "s9");
    omni_set_reg_entry(&out->entries[11], 11, "++-", "X+11", "from",
        OMNI_PLANE_EXEC_POSITIVE, "flow", 80, "R10", "X28", "s10");
    omni_set_reg_entry(&out->entries[12], 12, "++0", "X+12", "into",
        OMNI_PLANE_EXEC_POSITIVE, "flow", 88, "R11", "X9", "s11");
    omni_set_reg_entry(&out->entries[13], 13, "+++", "X+13", "link",
        OMNI_PLANE_EXEC_POSITIVE, "link", 96, "R13", "X30/LR", "ra/x1");
    omni_set_reg_entry(&out->entries[14], -1, "00-", "S-1", "root",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 104, "CR3/ptr", "TTBR0_EL1", "satp");
    omni_set_reg_entry(&out->entries[15], -2, "0-+", "S-2", "part",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 112, "GDT/ptr", "VBAR/ptr", "region_base");
    omni_set_reg_entry(&out->entries[16], -3, "0-0", "S-3", "trans",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 120, "csr_slot", "csr_slot", "csr_slot");
    omni_set_reg_entry(&out->entries[17], -4, "0--", "S-4", "truth",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 128, "RFLAGS/err", "NZCV/ESR", "scause");
    omni_set_reg_entry(&out->entries[18], -5, "-++", "S-5", "guard",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 136, "CR0/CR4", "SCTLR_EL1", "mstatus");
    omni_set_reg_entry(&out->entries[19], -6, "-+0", "S-6", "clock",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 144, "RDTSC", "CNTVCT_EL0", "rdcycle");
    omni_set_reg_entry(&out->entries[20], -7, "-+-", "S-7", "bus",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 152, "hal_ptr", "hal_ptr", "hal_ptr");
    omni_set_reg_entry(&out->entries[21], -8, "-0+", "S-8", "cap",
        OMNI_PLANE_CSR_NEGATIVE, "csr", 160, "u64_flags", "u64_flags", "u64_flags");
    omni_set_reg_entry(&out->entries[22], -9, "-00", "E-9", "ext1",
        OMNI_PLANE_EXT_RESERVED, "ext", 168, "XMM/IRQ", "NEON/IRQ", "RVV/IRQ");
    omni_set_reg_entry(&out->entries[23], -10, "-0-", "E-10", "ext2",
        OMNI_PLANE_EXT_RESERVED, "ext", 176, "XMM/DMA", "NEON/DMA", "RVV/DMA");
    omni_set_reg_entry(&out->entries[24], -11, "--+", "E-11", "ext3",
        OMNI_PLANE_EXT_RESERVED, "ext", 184, "XMM/AVX", "NEON/SVE", "RVV");
    omni_set_reg_entry(&out->entries[25], -12, "--0", "E-12", "ext4",
        OMNI_PLANE_EXT_RESERVED, "ext", 192, "gpu_cap", "gpu_cap", "gpu_cap");
    omni_set_reg_entry(&out->entries[26], -13, "---", "E-13", "ext5",
        OMNI_PLANE_EXT_RESERVED, "ext", 200, "pwr_csr", "pwr_csr", "pwr_csr");
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time 208-Byte Layout, Offset Contiguity & Half-Sector Proofs )
================================================================================
*/

OMNI_STATIC_ASSERT(
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES,
    regbank_exact_size_208,
    "omnicode_regbank_t must occupy exactly 208 bytes"
);
OMNI_STATIC_ASSERT(
    offsetof(omnicode_regbank_t, exec) == OMNI_REGBANK_EXEC_OFFSET,
    regbank_exec_offset_0,
    "omnicode_regbank_t.exec must reside at byte offset 0"
);
OMNI_STATIC_ASSERT(
    offsetof(omnicode_regbank_t, csr) == OMNI_REGBANK_CSR_OFFSET,
    regbank_csr_offset_104,
    "omnicode_regbank_t.csr must reside at byte offset 104"
);
OMNI_STATIC_ASSERT(
    offsetof(omnicode_regbank_t, ext) == OMNI_REGBANK_EXT_OFFSET,
    regbank_ext_offset_168,
    "omnicode_regbank_t.ext must reside at byte offset 168"
);
OMNI_STATIC_ASSERT(
    (sizeof(omnicode_regbank_t) * 2U) <= OMNI_SECTOR_SIZE_BYTES,
    regbank_fits_half_sector,
    "omnicode_regbank_t must fit inside half a 512-byte sector"
);

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Polyglot Guard Closure & Identity Macro )
================================================================================
*/

#define OMNI_REGISTERS_HEADER_ID "omnicode.track0.bedrock.registers.h"

#ifdef __cplusplus
}
#endif

#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_H */
