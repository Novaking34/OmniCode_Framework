/*
================================================================================
BLOCK 1: METADATA BLOCK
( Re-Entrant Split-Guard Orchestrator & Modular Demand Test Suite )
================================================================================
@project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
@file          tests/unit/bedrock/c_bedrock_orchestrator_test.c
@id            omnicode.track0.tests.unit.bedrock.c_orchestrator
@layer         Track 0 Layer 5 - C/C++ Modular Orchestrator Verification
@archetype     verification | polyglot_split_guard_orchestrator_test
@version       0.1.3-dev
@coordinate    13% of Cycle 0 toward 1.0.0
@interface_rev Rev 5
@created       2026-11-21
@updated       2026-11-21
@author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
@repository    https://github.com/Novaking34/OmniCode_Framework
@system        OmniCode Track 0 Modular Orchestrator (`bedrock.h`)
@role          Prove Demand-Driven Re-Entrant Imports & Zero Monolithic Bloat
@maturity      Leg 0 Pass 1 Polyglot C/C++ Orchestrator Gate (Zero malloc)
@chassis       zero-deps | C99/C11/C17/C23 + C++20/C++23 Stack-Only
@invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
               2. Proves bare bedrock.h yields active_mask == 0x00.
               3. Proves stepwise NEED_SENTINELS -> NEED_SCAN -> NEED_REG_READER.
================================================================================
*/

/*
================================================================================
BLOCK 2: OPENING BLOCK
( Staged Re-Entrant #include Transitions Across Orchestrator Dispatch )
================================================================================
*/

/* Stage 0: Pure orchestrator alone must not pull any leaf headers. */
#include "bedrock/bedrock.h"
enum { OMNI_MASK_STAGE0 = OMNI_BEDROCK_ACTIVE_MASK };

/* Stage 1: Request ONLY sentinels primitive layer. */
#define OMNI_BEDROCK_NEED_SENTINELS 1
#include "bedrock/bedrock.h"
enum { OMNI_MASK_STAGE1 = OMNI_BEDROCK_ACTIVE_MASK };

/* Stage 2: Request scan primitive layer (retains sentinels + adds scan). */
#define OMNI_BEDROCK_NEED_SCAN 1
#include "bedrock/bedrock.h"
enum { OMNI_MASK_STAGE2 = OMNI_BEDROCK_ACTIVE_MASK };

/* Stage 3: Add registers reader (transitively pulls registers.h cleanly). */
#define OMNI_BEDROCK_NEED_REG_READER 1
#include "bedrock/bedrock.h"
enum { OMNI_MASK_STAGE3 = OMNI_BEDROCK_ACTIVE_MASK };

#include <stdio.h>

/*
================================================================================
BLOCK 3: BODY BLOCK
( Four-Section Runtime Orchestrator & Profile Decoder Verification )
================================================================================
*/

static int check_profile_decoders_and_macros(void) {
    static const char s_u64[] = "17179869184";
    static const char s_hx64[] = "0x0000800000001000";
    omni_slice_t sl_u64;
    omni_slice_t sl_hx64;
    uint64_t val64 = 0ULL;
    omnicode_regbank_t bank;
    uint64_t reg_out = 0ULL;
    omnicode_chassis_probe_t chassis = omni_chassis_probe_compile_time();

    if (chassis.ptr_bits != 64U && chassis.ptr_bits != 32U) {
        fprintf(stderr, "[ERR ] Invalid chassis ptr_bits=%u\n", (unsigned)chassis.ptr_bits);
        return 1;
    }
    if (chassis.view_cols_min != 80U || chassis.view_cols_max != 140U ||
        chassis.default_tier != OMNI_TIER_MIN) {
        fprintf(stderr, "[ERR ] Invalid chassis view bounds or default tier\n");
        return 1;
    }
    if (omni_chassis_select_view_cols(79U) != 80U ||
        omni_chassis_select_view_cols(100U) != 100U ||
        omni_chassis_select_view_cols(140U) != 140U) {
        fprintf(stderr, "[ERR ] Chassis view width selector mismatch\n");
        return 1;
    }

    sl_u64.ptr = s_u64;
    sl_u64.len = sizeof(s_u64) - 1U;
    sl_hx64.ptr = s_hx64;
    sl_hx64.len = sizeof(s_hx64) - 1U;

    if (OMNI_UNLIKELY(!OMNI_BEDROCK_PREFLIGHT_OK())) {
        fprintf(stderr, "[ERR ] OMNI_BEDROCK_PREFLIGHT_OK() returned false\n");
        return 1;
    }
    if (OMNI_UNLIKELY(!omni_parse_u64_slice(sl_u64, &val64) ||
                      val64 != 17179869184ULL)) {
        fprintf(stderr, "[ERR ] 64-bit decimal profile parse failed\n");
        return 1;
    }
    if (OMNI_UNLIKELY(!omni_parse_hex_u64_slice(sl_hx64, &val64) ||
                      val64 != 0x0000800000001000ULL)) {
        fprintf(stderr, "[ERR ] 64-bit hex profile parse failed\n");
        return 1;
    }

    omni_regbank_init(&bank);
    if (!omni_regbank_write(&bank, OMNI_REG_SELF, 42ULL) ||
        !omni_regbank_read(&bank, OMNI_REG_SELF, &reg_out) ||
        reg_out != 42ULL) {
        fprintf(stderr, "[ERR ] Transitive RegBank smoke test failed\n");
        return 1;
    }
    return 0;
}

/*
================================================================================
BLOCK 4: AUDIT PROCEDURES BLOCK
( Compile-Time Split-Guard Bitmask Proofs & Runtime Telemetry Probe )
================================================================================
*/

OMNI_STATIC_ASSERT(
    OMNI_MASK_STAGE0 == 0U,
    orch_stage0_zero_bloat,
    "Bare bedrock.h include must keep OMNI_BEDROCK_ACTIVE_MASK at zero"
);
OMNI_STATIC_ASSERT(
    OMNI_MASK_STAGE1 == OMNI_BEDROCK_BIT_SENTINELS,
    orch_stage1_sentinels_only,
    "NEED_SENTINELS must activate only SENTINELS bit"
);
OMNI_STATIC_ASSERT(
    OMNI_MASK_STAGE2 == (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN),
    orch_stage2_scan_pair,
    "NEED_SCAN must activate SENTINELS | SCAN bits cleanly"
);
OMNI_STATIC_ASSERT(
    (OMNI_MASK_STAGE3 &
     (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |
      OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_REG_READER)) ==
        (OMNI_BEDROCK_BIT_SENTINELS | OMNI_BEDROCK_BIT_SCAN |
         OMNI_BEDROCK_BIT_REGISTERS | OMNI_BEDROCK_BIT_REG_READER) &&
        (OMNI_MASK_STAGE3 & OMNI_BEDROCK_BIT_SENTINEL_READER) == 0U,
    orch_stage3_selective_reg_reader,
    "NEED_REG_READER must not force unrequested SENTINEL_READER"
);
OMNI_STATIC_ASSERT(
    sizeof(omnicode_regbank_t) == 208U,
    orch_regbank_abi_size,
    "Transitive RegBank layout must match 208 bytes"
);
OMNI_STATIC_ASSERT(
    sizeof(omnicode_chassis_probe_t) == 12U,
    orch_chassis_probe_abi_size,
    "omnicode_chassis_probe_t must stay exact 12 bytes with zero padding"
);
OMNI_STATIC_ASSERT(
    OMNI_VIEW_COLS_RESCUE == 80U && OMNI_VIEW_COLS_COMPACT == 100U &&
        OMNI_VIEW_COLS_SOVEREIGN == 140U,
    orch_view_cols_ladder,
    "Operator viewport ladder must pin 80 / 100 / 140 column floors"
);
OMNI_STATIC_ASSERT(
    (OMNI_C_STD_TIER >= 9) || (OMNI_CXX_STD_TIER >= 20),
    orch_polyglot_std_ladder,
    "Bedrock orchestrator must detect active ISO C99..C23 or C++20..23 tier"
);

/*
================================================================================
BLOCK 5: CLOSING BLOCK
( Hosted Test Entrypoint & Orchestrator Verdict Seal )
================================================================================
*/

int main(void) {
    if (check_profile_decoders_and_macros() != 0) {
        return 1;
    }
    printf(
        "TRACK0_C_ORCHESTRATOR_OK (+1:PROCEED | s0=0x%02X s1=0x%02X s2=0x%02X s3=0x%02X)\n",
        (unsigned)OMNI_MASK_STAGE0,
        (unsigned)OMNI_MASK_STAGE1,
        (unsigned)OMNI_MASK_STAGE2,
        (unsigned)OMNI_MASK_STAGE3
    );
    return 0;
}
