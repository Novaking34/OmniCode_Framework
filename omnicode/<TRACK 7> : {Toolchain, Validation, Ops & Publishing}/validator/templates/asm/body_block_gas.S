/* +===================================================================================================================+===================+ */
/* || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Zero-Heap GAS Register Routines   | [Z:+1] BODY    || [Z:+1] BODY     || */
/* || Level 2 Cogs: [B.0] Org Map | [B.1] Bounds Clamp | [B.2] T4 Eval | [B.3] Tryte5 Map | [B.4] Tri-Aud WHY/Gate     || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ B.0: Internal Order & Cognitive Cog Map (class=asm_body.gas | B.0 -> B.1..B.3 -> B.4) | Z=0 NAV ]--------+ || [B.0] ORG CHART || */
/* || | - [class]  asm_body.gas : Pure freestanding ELF `.text` routines over Block 2 `.equ` pins (zero heap).       | || [B.0] HOST_CLS  || */
/* || | - [B.1] [Square]   [MIN/REQ] Bounds Clamp      : `omni_gas_template_clamp` clamping input to [MIN..MAX].     | || [B.0] ITEM_1    || */
/* || | - [B.2] <Triangle> [MIN/REQ] Quad-State Eval   : `omni_gas_template_eval` pure T4 selector (+1/0/-1/-2).     | || [B.0] ITEM_2    || */
/* || | - [B.3] {Circle}   [STD]     Tryte5 Projector  : `omni_gas_template_tryte5` mapping T4 onto Tryte5 243..246. | || [B.0] ITEM_3    || */
/* || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Strict zero-test Body boundary + `@body_contract` handoff.  | || [B.0] ITEM_4    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.0] END       || */
.section .text,"ax",@progbits                                                                                   /* ==| || [B.0] SEC_TEXT  || */
/* || +---[ B.1: [Square] Deterministic Capacity Corridor Clamp Subroutine | Z=0 CLAMP ]-----------------------------+ || [B.1] CLAMP     || */
/* || | DOC: WHAT - Clamps caller capacity scalar in `%edi` into `[OMNI_GAS_MIN_CAP..OMNI_GAS_MAX_CAP]` in `%eax`.   | || [B.1] DOC_WHAT  || */
/* || | DOC: WHY  - Bounded register clamp prevents out-of-corridor stack footprints in bare-metal freestanding code | || [B.1] DOC_WHY   || */
/* || | DOC: HOW  - Pure ELF `@function` leaf preserving all callee-saved registers with `.size` symbol metadata.    | || [B.1] DOC_HOW   || */
/* || | ---[ B.1.1: Register-Only Capacity Clamp Routine ([MIN/REQ]) ]---------------------------------------------  | || [B.1.1] CLAMPFN || */
/* || | - - [ Group B.1.1.a: `omni_gas_template_clamp` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   || */
/**
 * @brief Clamp requested capacity `%edi` into `[OMNI_GAS_MIN_CAP..OMNI_GAS_MAX_CAP]`.
 * @param[in] %edi Requested capacity scalar (`0` selects `OMNI_GAS_IDEAL_CAP` fallback).
 * @return `%eax` bounded inside `[16..1024]`; callee-saved registers untouched; zero heap traffic.
 * @note DAR: `[E-LANG-1302]` zero heap; `[E-LANG-1301]` ELF `.globl`/`.type`/`.size` symmetry.
 */                                                                                                               /* | || [B.1] DOC_CLM   || */
.balign 16                                                                                                        /* | || [B.1] ALN_CLM   || */
.globl omni_gas_template_clamp                                                                                    /* | || [B.1] GLB_CLM   || */
.type omni_gas_template_clamp, @function                                                                          /* | || [B.1] TYP_CLM   || */
omni_gas_template_clamp:                                                                                          /* | || [B.1] LBL_CLM   || */
    movl    %edi, %eax                                                                                            /* | || [B.1] LD_ARG    || */
    testl   %eax, %eax                                                                                            /* | || [B.1] TST_Z     || */
    jnz     .Lgas_clamp_min                                                                                       /* | || [B.1] JNZ_MIN   || */
    movl    $OMNI_GAS_IDEAL_CAP, %eax                                                                             /* | || [B.1] LD_IDEAL  || */
    ret                                                                                                         /* ==| || [B.1] RET_IDL   || */
.Lgas_clamp_min:                                                                                                  /* | || [B.1] LBL_MIN   || */
    movl    $OMNI_GAS_MIN_CAP, %ecx                                                                               /* | || [B.1] LD_MIN    || */
    cmpl    %ecx, %eax                                                                                            /* | || [B.1] CMP_MIN   || */
    cmovbl  %ecx, %eax                                                                                            /* | || [B.1] CMOV_MN   || */
    movl    $OMNI_GAS_MAX_CAP, %edx                                                                               /* | || [B.1] LD_MAX    || */
    cmpl    %edx, %eax                                                                                            /* | || [B.1] CMP_MAX   || */
    cmoval  %edx, %eax                                                                                            /* | || [B.1] CMOV_MX   || */
    ret                                                                                                         /* ==| || [B.1] RET_CLM   || */
.size omni_gas_template_clamp, .-omni_gas_template_clamp                                                          /* | || [B.1] SIZ_CLM   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.1] END       || */
/* || +---[ B.2: <Triangle> Pure Quad-State T4 Protocol Evaluator Subroutine | Z=0 EVAL ]----------------------------+ || [B.2] EVAL      || */
/* || | DOC: WHAT - Evaluates `(rev, cap)` in `(%edi, %esi)` into quad-state T4 verdict `%eax` (`+1/0/-1/-2`).       | || [B.2] DOC_WHAT  || */
/* || | DOC: WHY  - Separates Halt (bad rev), Await (zero fallback), Rollback (out-of-corridor) & Proceed cleanly.   | || [B.2] DOC_WHY   || */
/* || | DOC: HOW  - Leaf routine comparing `%edi` against `OMNI_GAS_INTERFACE_REV` and `%esi` against MIN/MAX.       | || [B.2] DOC_HOW   || */
/* || | ---[ B.2.1: Quad-State T4 Verdict Selector ([MIN/REQ]) ]---------------------------------------------------  | || [B.2.1] EVALFN  || */
/* || | - - [ Group B.2.1.a: `omni_gas_template_eval` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   || */
/**
 * @brief Evaluate `(rev, cap)` into quad-state T4 verdict (`+1/0/-1/-2`).
 * @param[in] %edi Caller ABI revision (`5` required).
 * @param[in] %esi Requested capacity (`0` selects `0:AWAIT` fallback).
 * @return `%eax` = `+1` Proceed, `0` Await, `-1` Rollback, or `-2` Halt (`[E-LANG-1304]`).
 */                                                                                                               /* | || [B.2] DOC_EV    || */
.balign 16                                                                                                        /* | || [B.2] ALN_EV    || */
.globl omni_gas_template_eval                                                                                     /* | || [B.2] GLB_EV    || */
.type omni_gas_template_eval, @function                                                                           /* | || [B.2] TYP_EV    || */
omni_gas_template_eval:                                                                                           /* | || [B.2] LBL_EV    || */
    cmpl    $OMNI_GAS_INTERFACE_REV, %edi                                                                         /* | || [B.2] CMP_REV   || */
    jne     .Lgas_ev_halt                                                                                         /* | || [B.2] JNE_HLT   || */
    testl   %esi, %esi                                                                                            /* | || [B.2] TST_CAP   || */
    jz      .Lgas_ev_await                                                                                        /* | || [B.2] JZ_AW     || */
    cmpl    $OMNI_GAS_MIN_CAP, %esi                                                                               /* | || [B.2] CMP_MIN   || */
    jb      .Lgas_ev_rollback                                                                                     /* | || [B.2] JB_RBK    || */
    cmpl    $OMNI_GAS_MAX_CAP, %esi                                                                               /* | || [B.2] CMP_MAX   || */
    ja      .Lgas_ev_rollback                                                                                     /* | || [B.2] JA_RBK    || */
    movl    $OMNI_GAS_T4_PROCEED, %eax                                                                            /* | || [B.2] LD_PRO    || */
    ret                                                                                                         /* ==| || [B.2] RET_PRO   || */
.Lgas_ev_await:                                                                                                   /* | || [B.2] LBL_AW    || */
    xorl    %eax, %eax                                                                                            /* | || [B.2] LD_AW     || */
    ret                                                                                                         /* ==| || [B.2] RET_AW    || */
.Lgas_ev_rollback:                                                                                                /* | || [B.2] LBL_RBK   || */
    movl    $OMNI_GAS_T4_ROLLBACK, %eax                                                                           /* | || [B.2] LD_RBK    || */
    ret                                                                                                         /* ==| || [B.2] RET_RBK   || */
.Lgas_ev_halt:                                                                                                    /* | || [B.2] LBL_HLT   || */
    movl    $OMNI_GAS_T4_HALT, %eax                                                                               /* | || [B.2] LD_HLT    || */
    ret                                                                                                         /* ==| || [B.2] RET_HLT   || */
.size omni_gas_template_eval, .-omni_gas_template_eval                                                            /* | || [B.2] SIZ_EV    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.2] END       || */
/* || +---[ B.3: {Circle} Track 0 Tryte5 Sentinel Trunk Projector Subroutine | Z=0 TRYTE5 ]--------------------------+ || [B.3] TRYTE5    || */
/* || | DOC: WHAT - Maps signed quad-state T4 verdict (`%edi`) onto Track 0 Tryte5 sentinel (`243..=246`) in `%eax`. | || [B.3] DOC_WHAT  || */
/* || | DOC: WHY  - Keeps GAS diagnostic exit bytes 1:1 aligned with Track 0 `tryte5.h` and Track 7 `error/mod.rs`.  | || [B.3] DOC_WHY   || */
/* || | DOC: HOW  - Deterministic leaf branch mapping `+1 -> 246`, `0 -> 245`, `-1 -> 244`, anything else -> `243`.  | || [B.3] DOC_HOW   || */
/* || | ---[ B.3.1: T4-to-Tryte5 Trunk Byte Projection ([STD]) ]---------------------------------------------------  | || [B.3.1] T5_FN   || */
/* || | - - [ Group B.3.1.a: `omni_gas_template_tryte5` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   || */
/**
 * @brief Project signed T4 verdict `%edi` onto Track 0 Tryte5 sentinel octet (`243..=246`).
 * @param[in] %edi Signed T4 verdict (`+1`, `0`, `-1`, or `-2`).
 * @return `%eax` = `246` Proceed, `245` Await, `244` Rollback, or `243` Halt (`[E-LANG-1304]`).
 */                                                                                                               /* | || [B.3] DOC_T5    || */
.balign 16                                                                                                        /* | || [B.3] ALN_T5    || */
.globl omni_gas_template_tryte5                                                                                   /* | || [B.3] GLB_T5    || */
.type omni_gas_template_tryte5, @function                                                                         /* | || [B.3] TYP_T5    || */
omni_gas_template_tryte5:                                                                                         /* | || [B.3] LBL_T5    || */
    cmpl    $OMNI_GAS_T4_PROCEED, %edi                                                                            /* | || [B.3] T5_C1     || */
    je      .Lgas_t5_pro                                                                                          /* | || [B.3] T5_J1     || */
    testl   %edi, %edi                                                                                            /* | || [B.3] T5_C0     || */
    jz      .Lgas_t5_aw                                                                                           /* | || [B.3] T5_J0     || */
    cmpl    $OMNI_GAS_T4_ROLLBACK, %edi                                                                           /* | || [B.3] T5_CN1    || */
    je      .Lgas_t5_rbk                                                                                          /* | || [B.3] T5_JN1    || */
    movl    $OMNI_GAS_TRYTE5_HALT, %eax                                                                           /* | || [B.3] T5_HLT    || */
    ret                                                                                                         /* ==| || [B.3] T5_RH     || */
.Lgas_t5_pro:                                                                                                     /* | || [B.3] LBL_TP    || */
    movl    $OMNI_GAS_TRYTE5_PROCEED, %eax                                                                        /* | || [B.3] LD_TP     || */
    ret                                                                                                         /* ==| || [B.3] RET_TP    || */
.Lgas_t5_aw:                                                                                                      /* | || [B.3] LBL_TA    || */
    movl    $OMNI_GAS_TRYTE5_AWAIT, %eax                                                                          /* | || [B.3] LD_TA     || */
    ret                                                                                                         /* ==| || [B.3] RET_TA    || */
.Lgas_t5_rbk:                                                                                                     /* | || [B.3] LBL_TR    || */
    movl    $OMNI_GAS_TRYTE5_RBK, %eax                                                                            /* | || [B.3] LD_TR     || */
    ret                                                                                                         /* ==| || [B.3] RET_TR    || */
.size omni_gas_template_tryte5, .-omni_gas_template_tryte5                                                        /* | || [B.3] SIZ_T5    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.3] END       || */
/* ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - + || [Z:-1] B.4 WHY  || */
/* ||   : For Everyday Builders: Keeps each hardware helper pure, small, and self-contained inside read-only `.text` : || [B.4] HUMAN     || */
/* ||   : For Intermediate Developers: Supplies `.globl` / `.type @function` / `.size` leaf routines with full       : || [B.4] INTERMED  || */
/* ||   :   hoverable docblocks valid under both raw GNU `as` and preprocessed `gcc -c` / `clang -c`.                : || [B.4] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Zero-heap, zero-float Y-Space routines over Block 2 `.equ` pins,     : || [B.4] ENGINE    || */
/* ||   :   cleanly separated from Block 4 self-audits and Block 5 Flight Card/W^X closing ports (`no_leak=true`).   : || [B.4] ENGINE+   || */
/* ||   : @body_contract class=asm_body.gas | archetype=operational | subsystems=3 | zero_heap=true | wx_safe=true   : || [B.4] CONTRACT  || */
/* ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3       : || [B.4] CONTRACT+ || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.4] FLOOR     || */
/* +===================================================================================================================+===================+ */
