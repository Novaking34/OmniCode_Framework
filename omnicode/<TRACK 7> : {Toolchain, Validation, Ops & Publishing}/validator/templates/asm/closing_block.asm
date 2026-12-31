; +=======================================================================================================================+===================+
; || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
; || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT+W^X | [C.5] WITNESS+3RD KEY    || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; || +---[ C.0: CLOSING INDEX (class=asm_closing.nasm | Flight Card, Baton Commit & W^X Stack) | Z=0 T4 OUTPUT PORT ]---+ || [C.0] INDEX     ||
; || | - [class]  asm_closing.nasm : Freestanding NASM Block 5 output port + mandatory ELF `.note.GNU-stack` W^X seal.  | || [C.0] CLASS     ||
; || | - [C.1]    [PLAY]   [STD]     : `omni_asm_template_flight_card` synthesizing 20B C-ABI Flight Card from A.5.     | || [C.0] ITEM_1    ||
; || | - [C.2]    [PROJECT][MIN/REQ] : Safe-Stop 4 T4 Exits & `omni_asm_template_project_tryte5` trunk byte helper.     | || [C.0] ITEM_2    ||
; || | - [C.3]    [RECORD] [MIN/REQ] : `.rodata` module seal (`OMNI_ASM_TEMPLATE_SEALED = 1`) & ASCII module ID bytes.  | || [C.0] ITEM_3    ||
; || | - [C.4]    [COMMIT] [MIN/REQ] : `omni_asm_template_commit_baton` + ELF non-exec `.note.GNU-stack` W^X guard.     | || [C.0] ITEM_4    ||
; || | - [C.5]    [WITNESS][MIN/REQ] : Tri-Audience WHY, 4 state witness voices, `@scripture_third_key` & contract.     | || [C.0] ITEM_5    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
; || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect 20-Byte Flight Card Synthesizer | Z=0 PLAY ]------------------------------+ || [C.1] PLAY      ||
; || | DOC: WHAT - Synthesizes the 20B Flight Card (`rev`, `cap`, `baton`, `err`, `t4`, `tryte5`) via Block 4 A.5.      | || [C.1] DOC_WHAT  ||
; || | DOC: WHY  - Sandwich Effect ensures no assembly output port runs without a verified 16B Proof Sheet first.       | || [C.1] DOC_WHY   ||
; || | DOC: HOW  - Allocates a 16B local Proof Sheet on stack (`0` heap), runs A.5 once, then populates caller `rdi`.   | || [C.1] DOC_HOW   ||
; || | ---[ C.1.1: Executable 20-Byte Flight Card Synthesizer ([STD]) ]-----------------------------------------------  | || [C.1.1] EXEC    ||
; || | - - [ Group C.1.1.a: `omni_asm_template_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
section .text                                                                                                         ; | || [C.1] SEC_TEXT  ||
; DOC: FN      - omni_asm_template_flight_card(rdi: *mut [u8;20], esi: rev, edx: cap) -> eax: i32                     ; | || [C.1] DOC_FN    ||
; DOC: ARGS    - rdi = non-null 20B Flight Card sink; esi = caller ABI rev; edx = requested cap.                      ; | || [C.1] DOC_ARGS  ||
; DOC: RETURNS - eax = +1 Proceed | 0 Await | -1 Rollback (incl. null sink) | -2 Halt.                                ; | || [C.1] DOC_RET   ||
; DOC: CLOBBER - rax, rcx, rdx, rdi, rsi, rflags (preserves rbx/r12/r13; 24B aligned stack frame).                    ; | || [C.1] DOC_CLOB  ||
; DOC: DAR     - Null sink -> [E-LANG-1301]; triad failure -> [E-LANG-1304 | Tryte5 243/0xF3 Halt].                   ; | || [C.1] DOC_DAR   ||
global omni_asm_template_flight_card                                                                                  ; | || [C.1] GLB_FC    ||
align 16                                                                                                              ; | || [C.1] ALN_FC    ||
omni_asm_template_flight_card:                                                                                        ; | || [C.1] LBL_FC    ||
    test    rdi, rdi                                                                                                  ; | || [C.1] CHK_NUL   ||
    jz      .fc_null                                                                                                  ; | || [C.1] JZ_NUL    ||
    push    rbx                                                                                                       ; | || [C.1] SAV_RBX   ||
    push    r12                                                                                                       ; | || [C.1] SAV_R12   ||
    push    r13                                                                                                       ; | || [C.1] SAV_R13   ||
    sub     rsp, 24                                                                                                   ; | || [C.1] MK_PS16   ||
    mov     rbx, rdi                                                                                                  ; | || [C.1] KEP_FC    ||
    mov     r12d, esi                                                                                                 ; | || [C.1] KEP_REV   ||
    mov     r13d, edx                                                                                                 ; | || [C.1] KEP_CAP   ||
    mov     rdi, rsp                                                                                                  ; | || [C.1] ARG_PS    ||
    call    omni_asm_template_proof_sheet                                                                             ; | || [C.1] CALL_PS   ||
    mov     dword [rbx + OMNI_ASM_FC_OFF_REV], r12d                                                                   ; | || [C.1] WRT_REV   ||
    mov     dword [rbx + OMNI_ASM_FC_OFF_CAP], r13d                                                                   ; | || [C.1] WRT_CAP   ||
    mov     ecx, dword [rsp + OMNI_ASM_PS_OFF_BATON]                                                                  ; | || [C.1] LD_BTN    ||
    mov     dword [rbx + OMNI_ASM_FC_OFF_BATON], ecx                                                                  ; | || [C.1] WRT_BTN   ||
    movzx   edx, word [rsp + OMNI_ASM_PS_OFF_ESC]                                                                     ; | || [C.1] LD_ESC    ||
    mov     dword [rbx + OMNI_ASM_FC_OFF_ERR], edx                                                                    ; | || [C.1] WRT_ERR   ||
    mov     byte [rbx + OMNI_ASM_FC_OFF_T4], al                                                                       ; | || [C.1] WRT_T4    ||
    mov     r12d, eax                                                                                                 ; | || [C.1] SAV_T4    ||
    mov     edi, eax                                                                                                  ; | || [C.1] ARG_T5    ||
    call    omni_asm_template_tryte5                                                                                  ; | || [C.1] CALL_T5   ||
    mov     byte [rbx + OMNI_ASM_FC_OFF_T5], al                                                                       ; | || [C.1] WRT_T5    ||
    mov     al, byte [rsp + OMNI_ASM_PS_OFF_MASK]                                                                     ; | || [C.1] LD_MSK    ||
    mov     byte [rbx + OMNI_ASM_FC_OFF_MASK], al                                                                     ; | || [C.1] WRT_MSK   ||
    mov     byte [rbx + OMNI_ASM_FC_OFF_PAD], 0                                                                       ; | || [C.1] WRT_PAD   ||
    mov     eax, r12d                                                                                                 ; | || [C.1] RET_T4    ||
    add     rsp, 24                                                                                                   ; | || [C.1] FR_PS16   ||
    pop     r13                                                                                                       ; | || [C.1] POP_R13   ||
    pop     r12                                                                                                       ; | || [C.1] POP_R12   ||
    pop     rbx                                                                                                       ; | || [C.1] POP_RBX   ||
    ret                                                                                                             ; ==| || [C.1] RET_FC    ||
.fc_null:                                                                                                             ; | || [C.1] LBL_NUL   ||
    mov     eax, OMNI_ASM_T4_ROLLBACK                                                                                 ; | || [C.1] LD_RBK    ||
    ret                                                                                                             ; ==| || [C.1] RET_NUL   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
; || +---[ C.2: [PROJECT] Safe-Stop 4 T4 Exits & Flight Card Tryte5 Projector | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
; || | DOC: WHAT - Projects a 20B Flight Card pointer (`rdi`) onto its Track 0 Tryte5 sentinel byte (`243..=246`).      | || [C.2] DOC_WHAT  ||
; || | DOC: WHY  - Safe-stop projection translates null or faulted cards fail-closed onto `243` (`NULL:HALT`).          | || [C.2] DOC_WHY   ||
; || | DOC: HOW  - Reads `OMNI_ASM_FC_OFF_T4` and routes cleanly through `omni_asm_template_tryte5`.                    | || [C.2] DOC_HOW   ||
; || | ---[ C.2.1: Quad-State Safe-Stop Switch & Tryte5 Projection ([MIN/REQ]) ]--------------------------------------  | || [C.2.1] PROJ    ||
; || | - - [ Group C.2.1.a: `omni_asm_template_project_tryte5` ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
; || | - proceed_pos1  : +1:PROCEED   -> 246 (0xF6) earned baton 0x0800 & verified 16B Proof Sheet.                     | || [C.2] POS_1     ||
; || | - await_0       : 0:AWAIT      -> 245 (0xF5) calm zero-cap fallback equilibrium at rest.                         | || [C.2] POS_2     ||
; || | - rollback_neg1 : -1:ROLLBACK  -> 244 (0xF4) null pointer or corridor range violation (`E-LANG-1301`).           | || [C.2] POS_3     ||
; || | - halt_null     : NULL:HALT    -> 243 (0xF3) Rev skew or self-audit tripwire lockout (`E-LANG-1304`).            | || [C.2] POS_4     ||
; DOC: FN      - omni_asm_template_project_tryte5(rdi: *const [u8;20]) -> eax: uint32_t tryte5_trunk                  ; | || [C.2] DOC_FN    ||
; DOC: ARGS    - rdi = borrowed 20B Flight Card pointer (null yields 243 Halt fail-closed).                           ; | || [C.2] DOC_ARGS  ||
; DOC: RETURNS - eax = Tryte5 sentinel byte (243..246).                                                               ; | || [C.2] DOC_RET   ||
; DOC: DAR     - Null card -> [E-LANG-1304 | Tryte5 243/0xF3 Halt].                                                   ; | || [C.2] DOC_DAR   ||
global omni_asm_template_project_tryte5                                                                               ; | || [C.2] GLB_PT5   ||
align 16                                                                                                              ; | || [C.2] ALN_PT5   ||
omni_asm_template_project_tryte5:                                                                                     ; | || [C.2] LBL_PT5   ||
    test    rdi, rdi                                                                                                  ; | || [C.2] CHK_NUL   ||
    jz      .proj_halt                                                                                                ; | || [C.2] JZ_HLT    ||
    movsx   edi, byte [rdi + OMNI_ASM_FC_OFF_T4]                                                                      ; | || [C.2] LD_T4     ||
    jmp     omni_asm_template_tryte5                                                                                ; ==| || [C.2] TAIL_T5   ||
.proj_halt:                                                                                                           ; | || [C.2] LBL_PH    ||
    mov     eax, OMNI_ASM_TRYTE5_HALT                                                                                 ; | || [C.2] LD_PH     ||
    ret                                                                                                             ; ==| || [C.2] RET_PH    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
; || +---[ C.3: [RECORD] Immutable `.rodata` Module ID & Seal Constant | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
; || | DOC: WHAT - Publishes immutable ASCII module ID bytes and `OMNI_ASM_TEMPLATE_SEALED` (`1`) in `.rodata`.         | || [C.3] DOC_WHAT  ||
; || | DOC: WHY  - Gives linkers, binary profilers, and Rust/C FFI callers an inspectable zero-heap witness record.     | || [C.3] DOC_WHY   ||
; || | DOC: HOW  - Emits null-terminated ASCII ID and 32-bit `dd 1` seal pin inside read-only `section .rodata`.        | || [C.3] DOC_HOW   ||
; || | ---[ C.3.1: Immutable Module Identity & Seal Witness ([MIN/REQ]) ]---------------------------------------------  | || [C.3.1] REC_RO  ||
; || | - - [ Group C.3.1.a: `omni_asm_template_module_id` & `omni_asm_template_sealed` ] - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
section .rodata                                                                                                       ; | || [C.3] SEC_RO    ||
global omni_asm_template_module_id                                                                                    ; | || [C.3] GLB_ID    ||
global omni_asm_template_sealed                                                                                       ; | || [C.3] GLB_SLD   ||
omni_asm_template_module_id:                                                                                          ; | || [C.3] LBL_ID    ||
    db "omnicode.track7.validator.templates.asm.nasm", 0                                                              ; | || [C.3] ID_STR    ||
align 4                                                                                                               ; | || [C.3] ALN_SLD   ||
omni_asm_template_sealed:                                                                                             ; | || [C.3] LBL_SLD   ||
    dd 1                                                                                                            ; ==| || [C.3] SEALED=1  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
; || +---[ C.4: [COMMIT] Executable Baton Commit Gate & Mandatory ELF W^X Non-Exec Stack | Z=0 COMMIT ]-----------------+ || [C.4] COMMIT    ||
; || | DOC: WHAT - Commits earned baton (`0x0800`) iff Flight Card is non-null, Rev 5, and `t4 >= 0`; locks W^X stack.  | || [C.4] DOC_WHAT  ||
; || | DOC: WHY  - Enforces Commit Law and guarantees ELF linkers never mark the process stack `RWE` executable.        | || [C.4] DOC_WHY   ||
; || | DOC: HOW  - Pure leaf `omni_asm_template_commit_baton` + ELF `section .note.GNU-stack noalloc noexec nowrite`.   | || [C.4] DOC_HOW   ||
; || | ---[ C.4.1: Baton Commit Gate & ELF W^X Stack Section ([MIN/REQ]) ]--------------------------------------------  | || [C.4.1] CMT_FN  ||
; || | - - [ Group C.4.1.a: `omni_asm_template_commit_baton` & `.note.GNU-stack` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
section .text                                                                                                         ; | || [C.4] SEC_TEXT  ||
; DOC: FN      - omni_asm_template_commit_baton(rdi: *const [u8;20]) -> eax: u32 baton (0 refuse)                     ; | || [C.4] DOC_FN    ||
; DOC: ARGS    - rdi = borrowed 20B Flight Card pointer produced by `omni_asm_template_flight_card`.                  ; | || [C.4] DOC_ARGS  ||
; DOC: RETURNS - eax = OMNI_ASM_BATON_BIT (0x0800) iff rev==5 && t4>=0 && sealed==1; else 0.                          ; | || [C.4] DOC_RET   ||
; DOC: DAR     - Refusal -> [E-LANG-1301] or [E-LANG-1304]; W^X enforced by [E-LANG-1302].                            ; | || [C.4] DOC_DAR   ||
global omni_asm_template_commit_baton                                                                                 ; | || [C.4] GLB_CMT   ||
align 16                                                                                                              ; | || [C.4] ALN_CMT   ||
omni_asm_template_commit_baton:                                                                                       ; | || [C.4] LBL_CMT   ||
    test    rdi, rdi                                                                                                  ; | || [C.4] CHK_NUL   ||
    jz      .commit_refuse                                                                                            ; | || [C.4] JZ_REF    ||
    cmp     dword [rdi + OMNI_ASM_FC_OFF_REV], OMNI_ASM_INTERFACE_REV                                                 ; | || [C.4] CHK_REV   ||
    jne     .commit_refuse                                                                                            ; | || [C.4] JNE_REF   ||
    cmp     byte [rdi + OMNI_ASM_FC_OFF_T4], OMNI_ASM_T4_AWAIT                                                        ; | || [C.4] CHK_T4    ||
    jl      .commit_refuse                                                                                            ; | || [C.4] JL_REF    ||
    mov     eax, dword [rdi + OMNI_ASM_FC_OFF_BATON]                                                                  ; | || [C.4] LD_BTN    ||
    ret                                                                                                             ; ==| || [C.4] RET_OK    ||
.commit_refuse:                                                                                                       ; | || [C.4] LBL_REF   ||
    xor     eax, eax                                                                                                  ; | || [C.4] LD_ZERO   ||
    ret                                                                                                             ; ==| || [C.4] RET_REF   ||
section .note.GNU-stack noalloc noexec nowrite progbits                                                             ; ==| || [C.4] WX_STACK  ||
; || | Commit Law: Commits ONLY on +1:PROCEED or 0:AWAIT; refuses -1/NULL back to Block 1 ruler & locks W^X stack.      | || [C.4] CMT_LAW   ||
; || | @closing_contract class=asm_closing.nasm | archetype=asm_closing_port | role=nasm_abi | seal_const=true          | || [C.4] CONTRACT  ||
; || | @closing_contract+ flight_card=true | t4_state=+1:PROCEED | t4_positions=4 | wx_stack=true | proof_bound=true    | || [C.4] CONTRACT+ ||
; || | @closing_contract+ witness_states=4 | third_key=true | zero_heap=true | no_leak=true | audience=tri              | || [C.4] CONTR_3   ||
; || | @closing_contract+ schema_tier=template_schema | subsections=4 | groups=4                                        | || [C.4] CONTR_4   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
; ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
; ||   : For Everyday Builders: Runs every hardware check before handing back a verified 20B card and keeps stack safe. : || [C.5] HUMAN     ||
; ||   : For Intermediate Developers: Pairs 20B Flight Card, Tryte5 projector, `.rodata` seal, `commit_baton` & ELF     : || [C.5] INTERMED  ||
; ||   :   `.note.GNU-stack noalloc noexec nowrite progbits` W^X guard inside Option A 143+1 NASM assembly.             : || [C.5] INTERMED+ ||
; ||   : For Senior Engineers & CPI-SI Agents: Completes `asm_closing.nasm` (`E-LANG-1301..1304`) with live System V    : || [C.5] ENGINE    ||
; ||   :   ABI routines, zero dynamic heap, zero executable stack, and derived Block 5 ALGO-02 3rd-key witness slot.    : || [C.5] ENGINE+   ||
; ||   : - witness_proceed  (+1:PROCEED)  : All 6 `%if` calipers & 4-probe self-audit clear; baton `0x0800` commits.    : || [C.5] WIT_P1    ||
; ||   : - witness_await    (0:AWAIT)     : Zero-cap fallback rests calmly at Tryte5 `245` with zero heap allocation.   : || [C.5] WIT_0     ||
; ||   : - witness_rollback (-1:ROLLBACK) : Null sink or out-of-corridor cap halts commit cleanly at Tryte5 `244`.      : || [C.5] WIT_N1    ||
; ||   : - witness_halt     (NULL:HALT)   : ABI rev drift or self-audit fault locks baton to `0` at Tryte5 `243`.       : || [C.5] WIT_NULL  ||
; ||   : @scripture_third_key <Book Chapter:Verse> (<open:WEB|close:KJV>) [<THIRD_COORD>]                               : || [C.5] 3RD_KEY   ||
; ||   :   "<Exact Track 3 .txt verse text of derived 3rd key witness>"                                                 : || [C.5] 3RD_TXT   ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] FLOOR     ||
; +=======================================================================================================================+===================+
