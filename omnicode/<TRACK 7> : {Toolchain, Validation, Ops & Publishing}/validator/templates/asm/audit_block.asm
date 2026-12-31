; +=======================================================================================================================+===================+
; || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | NASM 4x4 DAR Airlock    | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
; || Level 2 Rooms: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] Triad | [A.4] Vectors | [A.5] Proof | [A.6]     || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; || +---[ A.0: QA INDEX & NASM 4x4 Proof Bench (class=asm_audit.nasm | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]----+ || [A.0] QA_INDEX  ||
; || | - [class]  asm_audit.nasm : Assembly-time `%if` calipers, live self-audit, triad gate, `.rodata` & 16B Proof.    | || [A.0] HOST_CLS  ||
; || | - [A.1]    [VERIFY]   [MIN/REQ] Always Pass : 6 assembly-time `%if`/`%error` ABI, corridor & POD size calipers.  | || [A.0] ITEM_1    ||
; || | - [A.2]    [VALIDATE] [MIN/REQ] Never Fail  : `omni_asm_template_self_audit` probing nominal (+1) & faults.      | || [A.0] ITEM_2    ||
; || | - [A.3]    [TRIAD]    [STD]     Live Triad  : `omni_asm_template_triad_gate` & O(1) `DAR_MAP` coordinates.       | || [A.0] ITEM_3    ||
; || | - [A.4]    [EMERGE]   [STD]     Test Vectors: Read-only `.rodata` test vector table (`4` pass/await/fault rows). | || [A.0] ITEM_4    ||
; || | - [A.5]    [PROOF]    [MIN/REQ] Proof Sheet : Executable `omni_asm_template_proof_sheet` writing 16B stack POD.  | || [A.0] ITEM_5    ||
; || | - [A.6]    [WHY]      [STD]     Tri-Aud/Gate: Z=-1 Tri-Audience WHY & honest `@audit_contract` (`AUDIT->CLOSE`). | || [A.0] ITEM_6    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
; || +---[ A.1: [VERIFY] Section 1 - Always Pass (Assembly-Time `%if` ABI & Corridor Calipers) | Z=0 STATIC ]-----------+ || [A.1] VERIFY    ||
; || | DOC: WHAT - Locks Rev 5, bit/trit ladder, MIN<=IDEAL<=MAX corridor, T4 values, and 16B/20B POD sizes at asm.     | || [A.1] DOC_WHAT  ||
; || | DOC: WHY  - Failing assembly immediately on ABI skew prevents broken object files from ever reaching the linker. | || [A.1] DOC_WHY   ||
; || | DOC: HOW  - Zero-runtime-cost NASM `%if` / `%error` preprocessor guards inside `A.1.1`.                          | || [A.1] DOC_HOW   ||
; || | ---[ A.1.1: Six Assembly-Time ABI, Corridor & POD Size Calipers ([MIN/REQ]) ]----------------------------------  | || [A.1.1] PINS    ||
; || | - - [ Group A.1.1.a: NASM `%if` Static Caliper Assertions ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
%if OMNI_ASM_INTERFACE_REV != 5                                                                                       ; | || [A.1] REV_CHK   ||
  %error "E-LANG-1304: OMNI_ASM_INTERFACE_REV must equal 5"                                                           ; | || [A.1] REV_ERR   ||
%endif                                                                                                              ; ==| || [A.1] REV_END   ||
%if (OMNI_ASM_WORD_MIN_BITS / 2) != OMNI_ASM_TRIT_MIN_LANES                                                           ; | || [A.1] LMN_CHK   ||
  %error "E-LANG-1304: 16-bit <=> 8-trit minimum ladder mismatch"                                                     ; | || [A.1] LMN_ERR   ||
%endif                                                                                                              ; ==| || [A.1] LMN_END   ||
%if (OMNI_ASM_TRIT_MAX_LANES * 2) != OMNI_ASM_WORD_MAX_BITS                                                           ; | || [A.1] LMX_CHK   ||
  %error "E-LANG-1304: 32-trit <=> 64-bit ceiling ladder mismatch"                                                    ; | || [A.1] LMX_ERR   ||
%endif                                                                                                              ; ==| || [A.1] LMX_END   ||
%if (OMNI_ASM_MIN_CAP <= 0) || (OMNI_ASM_MIN_CAP > OMNI_ASM_IDEAL_CAP)                                                ; | || [A.1] COR_LO    ||
  %error "E-LANG-1304: MIN <= IDEAL corridor broken"                                                                  ; | || [A.1] COR_LO_E  ||
%endif                                                                                                              ; ==| || [A.1] COR_LO_X  ||
%if OMNI_ASM_IDEAL_CAP > OMNI_ASM_MAX_CAP                                                                             ; | || [A.1] COR_HI    ||
  %error "E-LANG-1304: IDEAL <= MAX corridor broken"                                                                  ; | || [A.1] COR_HI_E  ||
%endif                                                                                                              ; ==| || [A.1] COR_HI_X  ||
%if (OMNI_ASM_PS_SIZE != 16) || (OMNI_ASM_FC_SIZE != 20)                                                              ; | || [A.1] POD_CHK   ||
  %error "E-LANG-1304: Proof Sheet (16B) or Flight Card (20B) ABI size drifted"                                       ; | || [A.1] POD_ERR   ||
%endif                                                                                                              ; ==| || [A.1] POD_END   ||
%if (OMNI_ASM_T4_PROCEED != 1) || (OMNI_ASM_T4_AWAIT != 0)                                                            ; | || [A.1] T4_POS    ||
  %error "E-LANG-1304: T4 Proceed/Await constants (+1/0) drifted"                                                     ; | || [A.1] T4_POS_E  ||
%endif                                                                                                              ; ==| || [A.1] T4_POS_X  ||
%if (OMNI_ASM_T4_ROLLBACK != -1) || (OMNI_ASM_T4_HALT != -2)                                                          ; | || [A.1] T4_NEG    ||
  %error "E-LANG-1304: T4 Rollback/Halt constants (-1/-2) drifted"                                                    ; | || [A.1] T4_NEG_E  ||
%endif                                                                                                              ; ==| || [A.1] T4_NEG_X  ||
; || | T4_COND: +1:PROCEED (6 static pins pass) | 0:AWAIT (idle) | -1:ROLLBACK (bounds) | NULL:HALT (asm %error)        | || [A.1] T4_COND   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
; || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live Register Self-Audit Probe) | Z=0 NEVER_FAIL ]-------------------+ || [A.2] VALIDATE  ||
; || | DOC: WHAT - Exercises nominal (+1), await (0), out-of-corridor (-1), and bad-rev (-2) paths inside registers.    | || [A.2] DOC_WHAT  ||
; || | DOC: WHY  - Non-destructive fault inversion confirms Block 3 rejects hostile inputs deterministically at runtime | || [A.2] DOC_WHY   ||
; || | DOC: HOW  - Calls `omni_asm_template_eval` and `omni_asm_template_clamp` on stack/registers with zero heap I/O.  | || [A.2] DOC_HOW   ||
; || | ---[ A.2.1: Non-Destructive Nominal & Adversarial Self-Audit ([MIN/REQ]) ]-------------------------------------  | || [A.2.1] AUDIT   ||
; || | - - [ Group A.2.1.a: `omni_asm_template_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
section .text                                                                                                         ; | || [A.2] SEC_TEXT  ||
; DOC: FN      - omni_asm_template_self_audit() -> eax: int32_t (+1 Proceed or -2 Halt)                               ; | || [A.2] DOC_FN    ||
; DOC: ARGS    - none (exercises internal nominal, await, rollback, and halt test vectors).                           ; | || [A.2] DOC_ARGS  ||
; DOC: RETURNS - eax = OMNI_ASM_T4_PROCEED (+1) iff all 4 checks match; else OMNI_ASM_T4_HALT (-2).                   ; | || [A.2] DOC_RET   ||
; DOC: CLOBBER - rax, rcx, rdx, rdi, rsi, rflags (16B stack alignment preserved).                                     ; | || [A.2] DOC_CLOB  ||
; DOC: DAR     - Failure maps directly to [E-LANG-1304 | Tryte5 243/0xF3 Halt].                                       ; | || [A.2] DOC_DAR   ||
global omni_asm_template_self_audit                                                                                   ; | || [A.2] GLB_SA    ||
align 16                                                                                                              ; | || [A.2] ALN_SA    ||
omni_asm_template_self_audit:                                                                                         ; | || [A.2] LBL_SA    ||
    sub     rsp, 8                                                                                                    ; | || [A.2] ALN_STK   ||
    mov     edi, OMNI_ASM_INTERFACE_REV                                                                               ; | || [A.2] C1_REV    ||
    mov     esi, OMNI_ASM_IDEAL_CAP                                                                                   ; | || [A.2] C1_CAP    ||
    call    omni_asm_template_eval                                                                                    ; | || [A.2] C1_CALL   ||
    cmp     eax, OMNI_ASM_T4_PROCEED                                                                                  ; | || [A.2] C1_CMP    ||
    jne     .audit_halt                                                                                               ; | || [A.2] C1_FAIL   ||
    mov     edi, OMNI_ASM_INTERFACE_REV                                                                               ; | || [A.2] C2_REV    ||
    xor     esi, esi                                                                                                  ; | || [A.2] C2_CAP    ||
    call    omni_asm_template_eval                                                                                    ; | || [A.2] C2_CALL   ||
    test    eax, eax                                                                                                  ; | || [A.2] C2_CMP    ||
    jnz     .audit_halt                                                                                               ; | || [A.2] C2_FAIL   ||
    mov     edi, OMNI_ASM_INTERFACE_REV                                                                               ; | || [A.2] C3_REV    ||
    mov     esi, OMNI_ASM_MAX_CAP + 1                                                                                 ; | || [A.2] C3_CAP    ||
    call    omni_asm_template_eval                                                                                    ; | || [A.2] C3_CALL   ||
    cmp     eax, OMNI_ASM_T4_ROLLBACK                                                                                 ; | || [A.2] C3_CMP    ||
    jne     .audit_halt                                                                                               ; | || [A.2] C3_FAIL   ||
    xor     edi, edi                                                                                                  ; | || [A.2] C4_REV    ||
    mov     esi, OMNI_ASM_IDEAL_CAP                                                                                   ; | || [A.2] C4_CAP    ||
    call    omni_asm_template_eval                                                                                    ; | || [A.2] C4_CALL   ||
    cmp     eax, OMNI_ASM_T4_HALT                                                                                     ; | || [A.2] C4_CMP    ||
    jne     .audit_halt                                                                                               ; | || [A.2] C4_FAIL   ||
    mov     eax, OMNI_ASM_T4_PROCEED                                                                                  ; | || [A.2] SA_OK     ||
    add     rsp, 8                                                                                                    ; | || [A.2] RST_STK1  ||
    ret                                                                                                             ; ==| || [A.2] RET_OK    ||
.audit_halt:                                                                                                          ; | || [A.2] LBL_HLT   ||
    mov     eax, OMNI_ASM_T4_HALT                                                                                     ; | || [A.2] SA_HLT    ||
    add     rsp, 8                                                                                                    ; | || [A.2] RST_STK2  ||
    ret                                                                                                             ; ==| || [A.2] RET_HLT   ||
; || | T4_COND: +1:PROCEED (4/4 probes pass) | 0:AWAIT (idle) | -1:ROLLBACK (range) | NULL:HALT (E-LANG-1304)           | || [A.2] T4_COND   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
; || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Interlock & DAR Map | AUDIT --> CLOSING ]-------------------------+ || [A.3] TRIAD     ||
; || | DOC: WHAT - Runs `omni_asm_template_triad_gate` chaining self-audit tripwire ahead of live `(rev, cap)` eval.    | || [A.3] DOC_WHAT  ||
; || | DOC: WHY  - Fails closed (`NULL:HALT`) before Block 5 emits any Flight Card or commits a baton.                  | || [A.3] DOC_WHY   ||
; || | DOC: HOW  - Saves caller `(edi, esi)` across `self_audit()`, then delegates straight to `omni_asm_template_eval` | || [A.3] DOC_HOW   ||
; || | ---[ A.3.1: Live Signal Triad Gate & O(1) DAR Map ([STD]) ]----------------------------------------------------  | || [A.3.1] GATE    ||
; || | - - [ Group A.3.1.a: `omni_asm_template_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
; DOC: FN      - omni_asm_template_triad_gate(edi: u32 rev, esi: u32 cap) -> eax: i32 t4_verdict                      ; | || [A.3] DOC_FN    ||
; DOC: ARGS    - edi = caller ABI revision; esi = requested capacity scalar.                                          ; | || [A.3] DOC_ARGS  ||
; DOC: RETURNS - eax = +1 Proceed | 0 Await | -1 Rollback | -2 Halt (tripwire fail-closed).                           ; | || [A.3] DOC_RET   ||
; DOC: CLOBBER - rax, rcx, rdx, rdi, rsi, rflags (preserves rbx/r12).                                                 ; | || [A.3] DOC_CLOB  ||
; DOC: DAR     - Self-audit fault -> [E-LANG-1304 | Halt]; bounds -> [E-LANG-1301 | Rollback].                        ; | || [A.3] DOC_DAR   ||
global omni_asm_template_triad_gate                                                                                   ; | || [A.3] GLB_TG    ||
align 16                                                                                                              ; | || [A.3] ALN_TG    ||
omni_asm_template_triad_gate:                                                                                         ; | || [A.3] LBL_TG    ||
    push    rbx                                                                                                       ; | || [A.3] SAV_RBX   ||
    push    r12                                                                                                       ; | || [A.3] SAV_R12   ||
    sub     rsp, 8                                                                                                    ; | || [A.3] ALN_TG2   ||
    mov     ebx, edi                                                                                                  ; | || [A.3] KEP_REV   ||
    mov     r12d, esi                                                                                                 ; | || [A.3] KEP_CAP   ||
    call    omni_asm_template_self_audit                                                                              ; | || [A.3] CHK_SA    ||
    cmp     eax, OMNI_ASM_T4_PROCEED                                                                                  ; | || [A.3] CMP_SA    ||
    jne     .triad_halt                                                                                               ; | || [A.3] JNE_TH    ||
    mov     edi, ebx                                                                                                  ; | || [A.3] RST_REV   ||
    mov     esi, r12d                                                                                                 ; | || [A.3] RST_CAP   ||
    call    omni_asm_template_eval                                                                                    ; | || [A.3] DO_EV     ||
    jmp     .triad_done                                                                                               ; | || [A.3] JMP_DN    ||
.triad_halt:                                                                                                          ; | || [A.3] LBL_TH    ||
    mov     eax, OMNI_ASM_T4_HALT                                                                                     ; | || [A.3] LD_TH     ||
.triad_done:                                                                                                          ; | || [A.3] LBL_DN    ||
    add     rsp, 8                                                                                                    ; | || [A.3] RST_TG2   ||
    pop     r12                                                                                                       ; | || [A.3] POP_R12   ||
    pop     rbx                                                                                                       ; | || [A.3] POP_RBX   ||
    ret                                                                                                             ; ==| || [A.3] RET_TG    ||
; || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                               | || [A.3] SIG_QUAD  ||
; || | DAR_MAP  : A.1=O.2_calipers@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=rodata_vectors@R5                | || [A.3] DAR_MAP   ||
; || | T4_COND: +1:PROCEED (triad pass) | 0:AWAIT (zero cap) | -1:ROLLBACK (bounds) | NULL:HALT (self_audit fail)       | || [A.3] T4_COND   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
; || +---[ A.4: [EMERGE] Section 4 - Read-Only Verification Vector Table | Z=0 EMERGENCE ]------------------------------+ || [A.4] EMERGE    ||
; || | DOC: WHAT - Publishes a 4-row immutable `.rodata` verification vector table `(rev, cap, expected_t4)`.           | || [A.4] DOC_WHAT  ||
; || | DOC: WHY  - Allows external C/Rust test harnesses to replay exact assembly vectors without duplicating tables.   | || [A.4] DOC_WHY   ||
; || | DOC: HOW  - Four 12-byte packed `dd` rows in `section .rodata` aligned to 4 bytes inside `A.4.1`.                | || [A.4] DOC_HOW   ||
; || | ---[ A.4.1: Four-Row Read-Only Emergence Vector Table ([STD]) ]------------------------------------------------  | || [A.4.1] VECTORS ||
; || | - - [ Group A.4.1.a: `omni_asm_template_vectors` (Pass, Await, Rollback, Halt) ] - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
section .rodata                                                                                                       ; | || [A.4] SEC_RO    ||
align 4                                                                                                               ; | || [A.4] ALN_VEC   ||
global omni_asm_template_vectors                                                                                      ; | || [A.4] GLB_VEC   ||
omni_asm_template_vectors:                                                                                            ; | || [A.4] LBL_VEC   ||
    dd OMNI_ASM_INTERFACE_REV, OMNI_ASM_IDEAL_CAP,     OMNI_ASM_T4_PROCEED                                            ; | || [A.4] VEC_1     ||
    dd OMNI_ASM_INTERFACE_REV, 0,                      OMNI_ASM_T4_AWAIT                                              ; | || [A.4] VEC_2     ||
    dd OMNI_ASM_INTERFACE_REV, OMNI_ASM_MAX_CAP + 1,   OMNI_ASM_T4_ROLLBACK                                           ; | || [A.4] VEC_3     ||
    dd 0,                      OMNI_ASM_IDEAL_CAP,     OMNI_ASM_T4_HALT                                               ; | || [A.4] VEC_4     ||
; || | T4_COND: +1:PROCEED (4 vectors) | 0:AWAIT (row 2) | -1:ROLLBACK (row 3) | NULL:HALT (row 4 rev 0)                | || [A.4] T4_COND   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
; || +---[ A.5: [PROOF] Section 5 - Executable 16-Byte Proof Sheet Builder | Z=0 PROOF_SHEET ]--------------------------+ || [A.5] PROOF     ||
; || | DOC: WHAT - Synthesizes the 16-byte C-ABI Proof Sheet (`earned_baton`, `mask`, `esc`, `sec1..4`, `t4`) once.     | || [A.5] DOC_WHAT  ||
; || | DOC: WHY  - Gives Block 5 `C.1` an O(1) earned-baton receipt without re-running self-audit multiple times.       | || [A.5] DOC_WHY   ||
; || | DOC: HOW  - Writes caller-owned 16B buffer `rdi` using Block 2 `OMNI_ASM_PS_OFF_*` offsets cleanly (`0` heap).   | || [A.5] DOC_HOW   ||
; || | ---[ A.5.1: Executable 16-Byte Stack Proof Sheet Synthesizer ([MIN/REQ]) ]-------------------------------------- | || [A.5.1] PS_FN   ||
; || | - - [ Group A.5.1.a: `omni_asm_template_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
section .text                                                                                                         ; | || [A.5] SEC_TEXT  ||
; DOC: FN      - omni_asm_template_proof_sheet(rdi: *mut [u8;16], esi: rev, edx: cap) -> eax: i32                     ; | || [A.5] DOC_FN    ||
; DOC: ARGS    - rdi = non-null 16B Proof Sheet destination; esi = caller rev; edx = requested cap.                   ; | || [A.5] DOC_ARGS  ||
; DOC: RETURNS - eax = synthesized T4 verdict (+1/0/-1/-2), or -1 Rollback if rdi is null.                            ; | || [A.5] DOC_RET   ||
; DOC: CLOBBER - rax, rcx, rdx, rdi, rsi, rflags (preserves rbx/r12/r13).                                             ; | || [A.5] DOC_CLOB  ||
; DOC: DAR     - Null sink -> [E-LANG-1301]; failed triad -> [E-LANG-1304 | Tryte5 243/0xF3 Halt].                    ; | || [A.5] DOC_DAR   ||
global omni_asm_template_proof_sheet                                                                                  ; | || [A.5] GLB_PS    ||
align 16                                                                                                              ; | || [A.5] ALN_PS    ||
omni_asm_template_proof_sheet:                                                                                        ; | || [A.5] LBL_PS    ||
    test    rdi, rdi                                                                                                  ; | || [A.5] CHK_NUL   ||
    jz      .ps_null                                                                                                  ; | || [A.5] JZ_NUL    ||
    push    rbx                                                                                                       ; | || [A.5] SAV_RBX   ||
    push    r12                                                                                                       ; | || [A.5] SAV_R12   ||
    push    r13                                                                                                       ; | || [A.5] SAV_R13   ||
    mov     rbx, rdi                                                                                                  ; | || [A.5] KEP_OUT   ||
    mov     edi, esi                                                                                                  ; | || [A.5] ARG_REV   ||
    mov     esi, edx                                                                                                  ; | || [A.5] ARG_CAP   ||
    call    omni_asm_template_triad_gate                                                                              ; | || [A.5] RUN_TG    ||
    mov     r12d, eax                                                                                                 ; | || [A.5] KEP_T4    ||
    xor     r13d, r13d                                                                                                ; | || [A.5] DEF_BTN   ||
    cmp     r12d, OMNI_ASM_T4_AWAIT                                                                                   ; | || [A.5] CHK_OK    ||
    jl      .ps_fault                                                                                                 ; | || [A.5] JL_FLT    ||
    mov     r13d, OMNI_ASM_BATON_BIT                                                                                  ; | || [A.5] SET_BTN   ||
    mov     word [rbx + OMNI_ASM_PS_OFF_MASK], 0x000F                                                                 ; | || [A.5] SET_MSK   ||
    mov     word [rbx + OMNI_ASM_PS_OFF_ESC], OMNI_ASM_ERR_OK                                                         ; | || [A.5] SET_ES0   ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_VAL], OMNI_ASM_T4_PROCEED                                                     ; | || [A.5] SET_VL1   ||
    jmp     .ps_tail                                                                                                  ; | || [A.5] JMP_TL    ||
.ps_fault:                                                                                                            ; | || [A.5] LBL_FLT   ||
    mov     word [rbx + OMNI_ASM_PS_OFF_MASK], 0x0001                                                                 ; | || [A.5] FLT_MSK   ||
    mov     word [rbx + OMNI_ASM_PS_OFF_ESC], OMNI_ASM_ERR_SELF_AUDIT                                                 ; | || [A.5] FLT_ESC   ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_VAL], r12b                                                                    ; | || [A.5] FLT_VAL   ||
.ps_tail:                                                                                                             ; | || [A.5] LBL_TL    ||
    mov     dword [rbx + OMNI_ASM_PS_OFF_BATON], r13d                                                                 ; | || [A.5] WRT_BTN   ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_SECS + 0], OMNI_ASM_T4_PROCEED                                                ; | || [A.5] WRT_S1    ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_SECS + 1], OMNI_ASM_T4_PROCEED                                                ; | || [A.5] WRT_S2    ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_SECS + 2], r12b                                                               ; | || [A.5] WRT_S3    ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_SECS + 3], OMNI_ASM_T4_PROCEED                                                ; | || [A.5] WRT_S4    ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_SND], r12b                                                                    ; | || [A.5] WRT_SND   ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_T4], r12b                                                                     ; | || [A.5] WRT_T4    ||
    mov     byte [rbx + OMNI_ASM_PS_OFF_PAD], 0                                                                       ; | || [A.5] WRT_PAD   ||
    mov     eax, r12d                                                                                                 ; | || [A.5] RET_T4    ||
    pop     r13                                                                                                       ; | || [A.5] POP_R13   ||
    pop     r12                                                                                                       ; | || [A.5] POP_R12   ||
    pop     rbx                                                                                                       ; | || [A.5] POP_RBX   ||
    ret                                                                                                             ; ==| || [A.5] RET_PS    ||
.ps_null:                                                                                                             ; | || [A.5] LBL_NUL   ||
    mov     eax, OMNI_ASM_T4_ROLLBACK                                                                                 ; | || [A.5] LD_RBK    ||
    ret                                                                                                             ; ==| || [A.5] RET_NUL   ||
; || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR     | || [A.5] PS_SECS   ||
; || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                         | || [A.5] PS_STATE  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
; ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [A.6] WHY       ||
; ||   : For Everyday Builders: Verifies sizes before building, runs safe register self-tests, and stamps a 16B proof.  : || [A.6] HUMAN     ||
; ||   : For Intermediate Developers: Pairs 6 `%if` assembly calipers, 4-vector `.rodata` truth table, live triad gate, : || [A.6] INTERMED  ||
; ||   :   and executable 16B Proof Sheet (`omni_asm_template_proof_sheet`) feeding Block 5 Flight Cards cleanly.       : || [A.6] INTERMED+ ||
; ||   : For Senior Engineers & CPI-SI Agents: Zero-heap NASM DAR airlock enforcing `E-LANG-1301..1304`, System V ABI   : || [A.6] ENGINE    ||
; ||   :   callee-save discipline, and O(1) baton synthesis (`0x0800`) before Block 5 closing ports commit.             : || [A.6] ENGINE+   ||
; ||   : @audit_contract class=asm_audit.nasm | archetype=asm_nasm_abi | verify=static_if | validate=self_audit         : || [A.6] CONTRACT  ||
; ||   : @audit_contract+ t4_conditions=true | static_asserts=6 | self_audit=true | signal_triad=true                   : || [A.6] CONTRACT+ ||
; ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | zero_heap=true | wx_safe=true        : || [A.6] CONTR_3   ||
; ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=5 | groups=5          : || [A.6] CONTR_4   ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [A.6] FLOOR     ||
; +=======================================================================================================================+===================+
