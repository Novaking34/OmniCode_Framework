/* +===================================================================================================================+===================+ */
/* || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING      | [Z:+1] CLOSE   || [Z:+1] CLOSING  || */
/* || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT+W^X | [C.5] WITNESS+KEY    || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ C.0: CLOSING INDEX (class=asm_closing.gas | Flight Card, Baton Commit & W^X Stack) | Z=0 OUTPUT PORT ]---+ || [C.0] INDEX     || */
/* || | - [class]  asm_closing.gas : Freestanding GAS Block 5 port + mandatory `.section .note.GNU-stack` W^X seal.  | || [C.0] CLASS     || */
/* || | - [C.1]    [PLAY]   [STD]     : `omni_gas_template_flight_card` synthesizing 20B C-ABI Flight Card via A.5.  | || [C.0] ITEM_1    || */
/* || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits & `omni_gas_template_project_tryte5` trunk projector.   | || [C.0] ITEM_2    || */
/* || | - [C.3]    [RECORD] [MIN/REQ] : `.rodata` module seal (`omni_gas_template_sealed = 1`) & ASCII module ID.    | || [C.0] ITEM_3    || */
/* || | - [C.4]    [COMMIT] [MIN/REQ] : `omni_gas_template_commit_baton` + `.section .note.GNU-stack,"",@progbits`.  | || [C.0] ITEM_4    || */
/* || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices, `@scripture_third_key` & contract. | || [C.0] ITEM_5    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.0] END       || */
/* || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect 20-Byte Flight Card Synthesizer | Z=0 PLAY ]--------------------------+ || [C.1] PLAY      || */
/* || | DOC: WHAT - Synthesizes the 20B Flight Card (`rev`, `cap`, `baton`, `err`, `t4`, `tryte5`) via Block 4 A.5.  | || [C.1] DOC_WHAT  || */
/* || | DOC: WHY  - Sandwich Effect ensures no GAS output port runs without a verified 16B Proof Sheet first.        | || [C.1] DOC_WHY   || */
/* || | DOC: HOW  - Uses 24B aligned stack scratch for 16B Proof Sheet (`0` heap) and populates caller `%rdi`.       | || [C.1] DOC_HOW   || */
/* || | ---[ C.1.1: Executable 20-Byte Flight Card Synthesizer ([STD]) ]-------------------------------------------  | || [C.1.1] EXEC    || */
/* || | - - [ Group C.1.1.a: `omni_gas_template_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   || */
.section .text,"ax",@progbits                                                                                     /* | || [C.1] SEC_TEXT  || */
/**
 * @brief Synthesize 20-byte C-ABI Flight Card at `%rdi` via Block 4 A.5 `proof_sheet`.
 * @param[in] %rdi Non-null 20B Flight Card sink; `%esi` caller rev; `%edx` requested cap.
 * @return `%eax` = `+1` Proceed | `0` Await | `-1` Rollback | `-2` Halt (`[E-LANG-1304]`).
 */                                                                                                               /* | || [C.1] DOC_FC    || */
.balign 16                                                                                                        /* | || [C.1] ALN_FC    || */
.globl omni_gas_template_flight_card                                                                              /* | || [C.1] GLB_FC    || */
.type omni_gas_template_flight_card, @function                                                                    /* | || [C.1] TYP_FC    || */
omni_gas_template_flight_card:                                                                                    /* | || [C.1] LBL_FC    || */
    testq   %rdi, %rdi                                                                                            /* | || [C.1] CHK_NUL   || */
    jz      .Lgas_fc_null                                                                                         /* | || [C.1] JZ_NUL    || */
    pushq   %rbx                                                                                                  /* | || [C.1] SAV_RBX   || */
    pushq   %r12                                                                                                  /* | || [C.1] SAV_R12   || */
    pushq   %r13                                                                                                  /* | || [C.1] SAV_R13   || */
    subq    $24, %rsp                                                                                             /* | || [C.1] MK_PS16   || */
    movq    %rdi, %rbx                                                                                            /* | || [C.1] KEP_FC    || */
    movl    %esi, %r12d                                                                                           /* | || [C.1] KEP_REV   || */
    movl    %edx, %r13d                                                                                           /* | || [C.1] KEP_CAP   || */
    movq    %rsp, %rdi                                                                                            /* | || [C.1] ARG_PS    || */
    call    omni_gas_template_proof_sheet                                                                         /* | || [C.1] CALL_PS   || */
    movl    %r12d, OMNI_GAS_FC_OFF_REV(%rbx)                                                                      /* | || [C.1] WRT_REV   || */
    movl    %r13d, OMNI_GAS_FC_OFF_CAP(%rbx)                                                                      /* | || [C.1] WRT_CAP   || */
    movl    OMNI_GAS_PS_OFF_BATON(%rsp), %ecx                                                                     /* | || [C.1] LD_BTN    || */
    movl    %ecx, OMNI_GAS_FC_OFF_BATON(%rbx)                                                                     /* | || [C.1] WRT_BTN   || */
    movzwl  OMNI_GAS_PS_OFF_ESC(%rsp), %edx                                                                       /* | || [C.1] LD_ESC    || */
    movl    %edx, OMNI_GAS_FC_OFF_ERR(%rbx)                                                                       /* | || [C.1] WRT_ERR   || */
    movb    %al, OMNI_GAS_FC_OFF_T4(%rbx)                                                                         /* | || [C.1] WRT_T4    || */
    movl    %eax, %r12d                                                                                           /* | || [C.1] SAV_T4    || */
    movl    %eax, %edi                                                                                            /* | || [C.1] ARG_T5    || */
    call    omni_gas_template_tryte5                                                                              /* | || [C.1] CALL_T5   || */
    movb    %al, OMNI_GAS_FC_OFF_T5(%rbx)                                                                         /* | || [C.1] WRT_T5    || */
    movb    OMNI_GAS_PS_OFF_MASK(%rsp), %al                                                                       /* | || [C.1] LD_MSK    || */
    movb    %al, OMNI_GAS_FC_OFF_MASK(%rbx)                                                                       /* | || [C.1] WRT_MSK   || */
    movb    $0, OMNI_GAS_FC_OFF_PAD(%rbx)                                                                         /* | || [C.1] WRT_PAD   || */
    movl    %r12d, %eax                                                                                           /* | || [C.1] RET_T4    || */
    addq    $24, %rsp                                                                                             /* | || [C.1] FR_PS16   || */
    popq    %r13                                                                                                  /* | || [C.1] POP_R13   || */
    popq    %r12                                                                                                  /* | || [C.1] POP_R12   || */
    popq    %rbx                                                                                                  /* | || [C.1] POP_RBX   || */
    ret                                                                                                         /* ==| || [C.1] RET_FC    || */
.Lgas_fc_null:                                                                                                    /* | || [C.1] LBL_NUL   || */
    movl    $OMNI_GAS_T4_ROLLBACK, %eax                                                                           /* | || [C.1] LD_RBK    || */
    ret                                                                                                         /* ==| || [C.1] RET_NUL   || */
.size omni_gas_template_flight_card, .-omni_gas_template_flight_card                                              /* | || [C.1] SIZ_FC    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.1] END       || */
/* || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Flight Card Tryte5 Projector | Z=0 PROJECT ]-----------------------+ || [C.2] PROJECT   || */
/* || | DOC: WHAT - Projects a 20B Flight Card pointer (`%rdi`) onto its Track 0 Tryte5 sentinel (`243..=246`).      | || [C.2] DOC_WHAT  || */
/* || | DOC: WHY  - Safe-stop projection translates null or faulted cards fail-closed onto `243` (`NULL:HALT`).      | || [C.2] DOC_WHY   || */
/* || | DOC: HOW  - Reads `OMNI_GAS_FC_OFF_T4` and tail-jumps cleanly into `omni_gas_template_tryte5`.               | || [C.2] DOC_HOW   || */
/* || | ---[ C.2.1: Quad-State Safe-Stop Switch & Tryte5 Projection ([MIN/REQ]) ]----------------------------------  | || [C.2.1] PROJ    || */
/* || | - - [ Group C.2.1.a: `omni_gas_template_project_tryte5` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   || */
/* || | - proceed_pos1  : +1:PROCEED   -> 246 (0xF6) earned baton 0x0800 & verified 16B Proof Sheet.                 | || [C.2] POS_1     || */
/* || | - await_0       : 0:AWAIT      -> 245 (0xF5) calm zero-cap fallback equilibrium at rest.                     | || [C.2] POS_2     || */
/* || | - rollback_neg1 : -1:ROLLBACK  -> 244 (0xF4) null pointer or corridor range violation (`E-LANG-1301`).       | || [C.2] POS_3     || */
/* || | - halt_null     : NULL:HALT    -> 243 (0xF3) Rev skew or self-audit tripwire lockout (`E-LANG-1304`).        | || [C.2] POS_4     || */
/**
 * @brief Project 20B Flight Card `%rdi` onto Track 0 Tryte5 sentinel byte (`243..=246`).
 * @param[in] %rdi Borrowed 20B Flight Card pointer (null returns `243` fail-closed).
 * @return `%eax` = `246`, `245`, `244`, or `243` (`[E-LANG-1304 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                               /* | || [C.2] DOC_PT5   || */
.balign 16                                                                                                        /* | || [C.2] ALN_PT5   || */
.globl omni_gas_template_project_tryte5                                                                           /* | || [C.2] GLB_PT5   || */
.type omni_gas_template_project_tryte5, @function                                                                 /* | || [C.2] TYP_PT5   || */
omni_gas_template_project_tryte5:                                                                                 /* | || [C.2] LBL_PT5   || */
    testq   %rdi, %rdi                                                                                            /* | || [C.2] CHK_NUL   || */
    jz      .Lgas_proj_halt                                                                                       /* | || [C.2] JZ_HLT    || */
    movsbl  OMNI_GAS_FC_OFF_T4(%rdi), %edi                                                                        /* | || [C.2] LD_T4     || */
    jmp     omni_gas_template_tryte5                                                                            /* ==| || [C.2] TAIL_T5   || */
.Lgas_proj_halt:                                                                                                  /* | || [C.2] LBL_PH    || */
    movl    $OMNI_GAS_TRYTE5_HALT, %eax                                                                           /* | || [C.2] LD_PH     || */
    ret                                                                                                         /* ==| || [C.2] RET_PH    || */
.size omni_gas_template_project_tryte5, .-omni_gas_template_project_tryte5                                        /* | || [C.2] SIZ_PT5   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.2] END       || */
/* || +---[ C.3: [RECORD] Immutable `.rodata` Module ID & Seal Constant | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    || */
/* || | DOC: WHAT - Publishes immutable ASCII module ID bytes and `omni_gas_template_sealed` (`1`) in `.rodata`.     | || [C.3] DOC_WHAT  || */
/* || | DOC: WHY  - Gives linkers, ELF profilers, and Rust/C FFI callers an inspectable zero-heap witness record.    | || [C.3] DOC_WHY   || */
/* || | DOC: HOW  - Emits `.asciz` module ID and `.long 1` seal pin with `.type @object` & `.size` inside `.rodata`. | || [C.3] DOC_HOW   || */
/* || | ---[ C.3.1: Immutable Module Identity & Seal Witness ([MIN/REQ]) ]-----------------------------------------  | || [C.3.1] REC_RO  || */
/* || | - - [ Group C.3.1.a: `omni_gas_template_module_id` & `omni_gas_template_sealed` ] - - - - - - - - - - - - -  | || [GRP] C.3.1.a   || */
.section .rodata,"a",@progbits                                                                                    /* | || [C.3] SEC_RO    || */
.globl omni_gas_template_module_id                                                                                /* | || [C.3] GLB_ID    || */
.type omni_gas_template_module_id, @object                                                                        /* | || [C.3] TYP_ID    || */
omni_gas_template_module_id:                                                                                      /* | || [C.3] LBL_ID    || */
    .asciz "omnicode.track7.validator.templates.asm.gas"                                                          /* | || [C.3] ID_STR    || */
.size omni_gas_template_module_id, .-omni_gas_template_module_id                                                  /* | || [C.3] SIZ_ID    || */
.balign 4                                                                                                         /* | || [C.3] ALN_SLD   || */
.globl omni_gas_template_sealed                                                                                   /* | || [C.3] GLB_SLD   || */
.type omni_gas_template_sealed, @object                                                                           /* | || [C.3] TYP_SLD   || */
omni_gas_template_sealed:                                                                                         /* | || [C.3] LBL_SLD   || */
    .long 1                                                                                                     /* ==| || [C.3] SEALED=1  || */
.size omni_gas_template_sealed, .-omni_gas_template_sealed                                                        /* | || [C.3] SIZ_SLD   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.3] END       || */
/* || +---[ C.4: [COMMIT] Executable Baton Commit Gate & Mandatory ELF W^X Non-Exec Stack | Z=0 COMMIT ]-------------+ || [C.4] COMMIT    || */
/* || | DOC: WHAT - Commits earned baton (`0x0800`) iff Flight Card is non-null, Rev 5, and `t4 >= 0`; locks W^X.    | || [C.4] DOC_WHAT  || */
/* || | DOC: WHY  - Enforces Commit Law and guarantees ELF linkers never mark the process stack `RWE` executable.    | || [C.4] DOC_WHY   || */
/* || | DOC: HOW  - Pure leaf `omni_gas_template_commit_baton` + `.section .note.GNU-stack,"",@progbits` W^X seal.   | || [C.4] DOC_HOW   || */
/* || | ---[ C.4.1: Baton Commit Gate & ELF W^X Stack Section ([MIN/REQ]) ]----------------------------------------  | || [C.4.1] CMT_FN  || */
/* || | - - [ Group C.4.1.a: `omni_gas_template_commit_baton` & `.note.GNU-stack` ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   || */
.section .text,"ax",@progbits                                                                                     /* | || [C.4] SEC_TEXT  || */
/**
 * @brief Commit earned baton (`0x0800`) iff Flight Card `%rdi` holds Rev 5 and `t4 >= 0`.
 * @param[in] %rdi Borrowed 20B Flight Card pointer (`NULL` refuses cleanly with `0`).
 * @return `%eax` = `0x0800` on commit, else `0` (`[E-LANG-1301]` / `[E-LANG-1304]`).
 */                                                                                                               /* | || [C.4] DOC_CMT   || */
.balign 16                                                                                                        /* | || [C.4] ALN_CMT   || */
.globl omni_gas_template_commit_baton                                                                             /* | || [C.4] GLB_CMT   || */
.type omni_gas_template_commit_baton, @function                                                                   /* | || [C.4] TYP_CMT   || */
omni_gas_template_commit_baton:                                                                                   /* | || [C.4] LBL_CMT   || */
    testq   %rdi, %rdi                                                                                            /* | || [C.4] CHK_NUL   || */
    jz      .Lgas_cmt_refuse                                                                                      /* | || [C.4] JZ_REF    || */
    cmpl    $OMNI_GAS_INTERFACE_REV, OMNI_GAS_FC_OFF_REV(%rdi)                                                    /* | || [C.4] CHK_REV   || */
    jne     .Lgas_cmt_refuse                                                                                      /* | || [C.4] JNE_REF   || */
    cmpb    $OMNI_GAS_T4_AWAIT, OMNI_GAS_FC_OFF_T4(%rdi)                                                          /* | || [C.4] CHK_T4    || */
    jl      .Lgas_cmt_refuse                                                                                      /* | || [C.4] JL_REF    || */
    movl    OMNI_GAS_FC_OFF_BATON(%rdi), %eax                                                                     /* | || [C.4] LD_BTN    || */
    ret                                                                                                         /* ==| || [C.4] RET_OK    || */
.Lgas_cmt_refuse:                                                                                                 /* | || [C.4] LBL_REF   || */
    xorl    %eax, %eax                                                                                            /* | || [C.4] LD_ZERO   || */
    ret                                                                                                         /* ==| || [C.4] RET_REF   || */
.size omni_gas_template_commit_baton, .-omni_gas_template_commit_baton                                            /* | || [C.4] SIZ_CMT   || */
.section .note.GNU-stack,"",@progbits                                                                           /* ==| || [C.4] WX_STACK  || */
/* || | Commit Law: Commits ONLY on +1:PROCEED or 0:AWAIT; refuses -1/NULL back to Block 1 ruler & locks W^X stack.  | || [C.4] CMT_LAW   || */
/* || | @closing_contract class=asm_closing.gas | archetype=asm_closing_port | role=gas_abi | seal_const=true        | || [C.4] CONTRACT  || */
/* || | @closing_contract+ flight_card=true | t4_state=+1:PROCEED | t4_positions=4 | wx_stack=true | proof_bound=1   | || [C.4] CONTRACT+ || */
/* || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri          | || [C.4] CONTR_3   || */
/* || | @closing_contract+ schema_tier=template_schema | subsections=4 | groups=4                                    | || [C.4] CONTR_4   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [C.4] END       || */
/* ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - + || [C.5] WITNESS   || */
/* ||   : For Everyday Builders: Runs hardware checks first, fills a 20B card, and guarantees non-exec stack safety. : || [C.5] HUMAN     || */
/* ||   : For Intermediate Developers: Pairs 20B Flight Card, Tryte5 projector, `.rodata` seal, `commit_baton`, and  : || [C.5] INTERMED  || */
/* ||   :   `.section .note.GNU-stack,"",@progbits` W^X seal valid under both raw `as` and `gcc -c` / `clang -c`.    : || [C.5] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Completes `asm_closing.gas` (`E-LANG-1301..1304`) with live System V : || [C.5] ENGINE    || */
/* ||   :   ABI routines, zero dynamic heap, zero executable stack, and derived Block 5 ALGO-02 3rd-key slot.        : || [C.5] ENGINE+   || */
/* ||   : - witness_proceed  (+1:PROCEED)  : All 6 `.if` calipers & 4-probe self-audit clear; baton `0x0800` commits : || [C.5] WIT_P1    || */
/* ||   : - witness_await    (0:AWAIT)     : Zero-cap fallback rests calmly at Tryte5 `245` with zero heap traffic.  : || [C.5] WIT_0     || */
/* ||   : - witness_rollback (-1:ROLLBACK) : Null sink or out-of-corridor cap halts commit cleanly at Tryte5 `244`.  : || [C.5] WIT_N1    || */
/* ||   : - witness_halt     (NULL:HALT)   : ABI rev drift or self-audit fault locks baton to `0` at Tryte5 `243`.   : || [C.5] WIT_NULL  || */
/* ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                           : || [C.5] 3RD_KEY   || */
/* ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                             : || [C.5] 3RD_TXT   || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     || */
/* +===================================================================================================================+===================+ */
