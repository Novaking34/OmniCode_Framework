; +=======================================================================================================================+===================+
; || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Zero-Heap NASM Register Subroutines  | [Z:+1] BODY     || [Z:+1] BODY     ||
; || Level 2 Cogs: [B.0] Org Map | [B.1] Bounds Clamp | [B.2] T4 Eval | [B.3] Tryte5 Map | [B.4] Tri-Aud WHY & Contract   || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; || +---[ B.0: Internal Order & Cognitive Cog Map (class=asm_body.nasm | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]----+ || [B.0] ORG CHART ||
; || | - [class]  asm_body.nasm : Pure freestanding x86_64 `.text` routines over Block 2 equates (zero heap/syscalls).  | || [B.0] HOST_CLS  ||
; || | - [B.1] [Square]   [MIN/REQ] Bounds Clamp      : `omni_asm_template_clamp` saturating input to [MIN..MAX].       | || [B.0] ITEM_1    ||
; || | - [B.2] <Triangle> [MIN/REQ] Quad-State Eval   : `omni_asm_template_eval` pure T4 selector (+1/0/-1/-2).         | || [B.0] ITEM_2    ||
; || | - [B.3] {Circle}   [STD]     Tryte5 Projector  : `omni_asm_template_tryte5` mapping T4 onto Tryte5 243..246.     | || [B.0] ITEM_3    ||
; || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Strict zero-test Body boundary + `@body_contract` handoff.      | || [B.0] ITEM_4    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
section .text                                                                                                       ; ==| || [B.0] SEC_TEXT  ||
; || +---[ B.1: [Square] Deterministic Capacity Corridor Clamp Subroutine | Z=0 CLAMP ]---------------------------------+ || [B.1] CLAMP     ||
; || | DOC: WHAT - Clamps caller capacity scalar in `edi` into `[OMNI_ASM_MIN_CAP..OMNI_ASM_MAX_CAP]` in `eax`.         | || [B.1] DOC_WHAT  ||
; || | DOC: WHY  - Zero-branching or bounded-branch register clamp prevents out-of-corridor stack sizes in bare metal.  | || [B.1] DOC_WHY   ||
; || | DOC: HOW  - Pure leaf subroutine: preserves all callee-saved registers, touches only `eax`, `ecx`, `edx`.        | || [B.1] DOC_HOW   ||
; || | ---[ B.1.1: Register-Only Capacity Clamp Routine ([MIN/REQ]) ]-------------------------------------------------  | || [B.1.1] CLAMPFN ||
; || | - - [ Group B.1.1.a: `omni_asm_template_clamp` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
; DOC: FN      - omni_asm_template_clamp(edi: uint32_t raw_cap) -> eax: uint32_t clamped_cap                          ; | || [B.1] DOC_FN    ||
; DOC: ARGS    - edi = requested capacity scalar (0 maps cleanly to OMNI_ASM_IDEAL_CAP fallback).                     ; | || [B.1] DOC_ARGS  ||
; DOC: RETURNS - eax = capacity bounded inside [OMNI_ASM_MIN_CAP..OMNI_ASM_MAX_CAP].                                  ; | || [B.1] DOC_RET   ||
; DOC: CLOBBER - eax, ecx, edx, rflags (callee-saved registers untouched; zero stack/heap traffic).                   ; | || [B.1] DOC_CLOB  ||
; DOC: DAR     - [E-LANG-1302] zero heap; [E-LANG-1301] valid global/section directives.                              ; | || [B.1] DOC_DAR   ||
global omni_asm_template_clamp                                                                                        ; | || [B.1] GLB_CLM   ||
align 16                                                                                                              ; | || [B.1] ALN_CLM   ||
omni_asm_template_clamp:                                                                                              ; | || [B.1] LBL_CLM   ||
    mov     eax, edi                                                                                                  ; | || [B.1] LD_ARG    ||
    test    eax, eax                                                                                                  ; | || [B.1] TST_Z     ||
    jnz     .check_min                                                                                                ; | || [B.1] JNZ_MIN   ||
    mov     eax, OMNI_ASM_IDEAL_CAP                                                                                   ; | || [B.1] LD_IDEAL  ||
    ret                                                                                                             ; ==| || [B.1] RET_IDL   ||
.check_min:                                                                                                           ; | || [B.1] LBL_MIN   ||
    mov     ecx, OMNI_ASM_MIN_CAP                                                                                     ; | || [B.1] LD_MIN    ||
    cmp     eax, ecx                                                                                                  ; | || [B.1] CMP_MIN   ||
    cmovb   eax, ecx                                                                                                  ; | || [B.1] CMOV_MN   ||
    mov     edx, OMNI_ASM_MAX_CAP                                                                                     ; | || [B.1] LD_MAX    ||
    cmp     eax, edx                                                                                                  ; | || [B.1] CMP_MAX   ||
    cmova   eax, edx                                                                                                  ; | || [B.1] CMOV_MX   ||
    ret                                                                                                             ; ==| || [B.1] RET_CLM   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
; || +---[ B.2: <Triangle> Pure Quad-State T4 Protocol Evaluator Subroutine | Z=0 EVAL ]--------------------------------+ || [B.2] EVAL      ||
; || | DOC: WHAT - Evaluates `(rev, cap)` in `(edi, esi)` into quad-state T4 verdict `eax` (`+1/0/-1/-2`).              | || [B.2] DOC_WHAT  ||
; || | DOC: WHY  - Separates Halt (bad rev), Await (zero fallback), Rollback (out-of-corridor) & Proceed cleanly.       | || [B.2] DOC_WHY   ||
; || | DOC: HOW  - Leaf subroutine comparing `edi` against `OMNI_ASM_INTERFACE_REV` and `esi` against MIN/MAX walls.    | || [B.2] DOC_HOW   ||
; || | ---[ B.2.1: Quad-State T4 Verdict Selector ([MIN/REQ]) ]-------------------------------------------------------  | || [B.2.1] EVALFN  ||
; || | - - [ Group B.2.1.a: `omni_asm_template_eval` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
; DOC: FN      - omni_asm_template_eval(edi: u32 rev, esi: u32 cap) -> eax: i32 t4_verdict                            ; | || [B.2] DOC_FN    ||
; DOC: ARGS    - edi = caller ABI rev (must equal 5); esi = requested cap (0 = calm await).                           ; | || [B.2] DOC_ARGS  ||
; DOC: RETURNS - eax = +1 Proceed | 0 Await | -1 Rollback | -2 Halt.                                                  ; | || [B.2] DOC_RET   ||
; DOC: CLOBBER - eax, rflags (leaf routine; zero stack frame; zero memory writes).                                    ; | || [B.2] DOC_CLOB  ||
; DOC: DAR     - rev!=5 -> [E-LANG-1304 | Halt]; cap out-of-range -> [E-LANG-1301 | Rollback].                        ; | || [B.2] DOC_DAR   ||
global omni_asm_template_eval                                                                                         ; | || [B.2] GLB_EV    ||
align 16                                                                                                              ; | || [B.2] ALN_EV    ||
omni_asm_template_eval:                                                                                               ; | || [B.2] LBL_EV    ||
    cmp     edi, OMNI_ASM_INTERFACE_REV                                                                               ; | || [B.2] CMP_REV   ||
    jne     .verdict_halt                                                                                             ; | || [B.2] JNE_HLT   ||
    test    esi, esi                                                                                                  ; | || [B.2] TST_CAP   ||
    jz      .verdict_await                                                                                            ; | || [B.2] JZ_AW     ||
    cmp     esi, OMNI_ASM_MIN_CAP                                                                                     ; | || [B.2] CMP_MIN   ||
    jb      .verdict_rollback                                                                                         ; | || [B.2] JB_RBK    ||
    cmp     esi, OMNI_ASM_MAX_CAP                                                                                     ; | || [B.2] CMP_MAX   ||
    ja      .verdict_rollback                                                                                         ; | || [B.2] JA_RBK    ||
    mov     eax, OMNI_ASM_T4_PROCEED                                                                                  ; | || [B.2] LD_PRO    ||
    ret                                                                                                             ; ==| || [B.2] RET_PRO   ||
.verdict_await:                                                                                                       ; | || [B.2] LBL_AW    ||
    xor     eax, eax                                                                                                  ; | || [B.2] LD_AW     ||
    ret                                                                                                             ; ==| || [B.2] RET_AW    ||
.verdict_rollback:                                                                                                    ; | || [B.2] LBL_RBK   ||
    mov     eax, OMNI_ASM_T4_ROLLBACK                                                                                 ; | || [B.2] LD_RBK    ||
    ret                                                                                                             ; ==| || [B.2] RET_RBK   ||
.verdict_halt:                                                                                                        ; | || [B.2] LBL_HLT   ||
    mov     eax, OMNI_ASM_T4_HALT                                                                                     ; | || [B.2] LD_HLT    ||
    ret                                                                                                             ; ==| || [B.2] RET_HLT   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
; || +---[ B.3: {Circle} Track 0 Tryte5 Sentinel Trunk Projector Subroutine | Z=0 TRYTE5 ]------------------------------+ || [B.3] TRYTE5    ||
; || | DOC: WHAT - Maps signed quad-state T4 verdict (`edi`) onto Track 0 Tryte5 sentinel octet (`243..=246`) in `eax`. | || [B.3] DOC_WHAT  ||
; || | DOC: WHY  - Keeps assembly diagnostic exit bytes 1:1 aligned with Track 0 `tryte5.h` and Track 7 `error/mod.rs`. | || [B.3] DOC_WHY   ||
; || | DOC: HOW  - Deterministic leaf branch mapping `+1 -> 246`, `0 -> 245`, `-1 -> 244`, anything else -> `243`.      | || [B.3] DOC_HOW   ||
; || | ---[ B.3.1: T4-to-Tryte5 Trunk Byte Projection ([STD]) ]-------------------------------------------------------  | || [B.3.1] T5_FN   ||
; || | - - [ Group B.3.1.a: `omni_asm_template_tryte5` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
; DOC: FN      - omni_asm_template_tryte5(edi: int32_t t4_verdict) -> eax: uint32_t tryte5_trunk                      ; | || [B.3] DOC_FN    ||
; DOC: ARGS    - edi = signed T4 verdict (+1 Proceed, 0 Await, -1 Rollback, -2 Halt).                                 ; | || [B.3] DOC_ARGS  ||
; DOC: RETURNS - eax = Tryte5 sentinel byte (246, 245, 244, or 243 fail-closed).                                      ; | || [B.3] DOC_RET   ||
; DOC: CLOBBER - eax, rflags (pure leaf routine; zero memory reads or writes).                                        ; | || [B.3] DOC_CLOB  ||
; DOC: DAR     - Fail-closed default emits 243 (`NULL:HALT`, `[E-LANG-1304]`).                                        ; | || [B.3] DOC_DAR   ||
global omni_asm_template_tryte5                                                                                       ; | || [B.3] GLB_T5    ||
align 16                                                                                                              ; | || [B.3] ALN_T5    ||
omni_asm_template_tryte5:                                                                                             ; | || [B.3] LBL_T5    ||
    cmp     edi, OMNI_ASM_T4_PROCEED                                                                                  ; | || [B.3] T5_C1     ||
    je      .t5_proceed                                                                                               ; | || [B.3] T5_J1     ||
    test    edi, edi                                                                                                  ; | || [B.3] T5_C0     ||
    jz      .t5_await                                                                                                 ; | || [B.3] T5_J0     ||
    cmp     edi, OMNI_ASM_T4_ROLLBACK                                                                                 ; | || [B.3] T5_CN1    ||
    je      .t5_rollback                                                                                              ; | || [B.3] T5_JN1    ||
    mov     eax, OMNI_ASM_TRYTE5_HALT                                                                                 ; | || [B.3] T5_HLT    ||
    ret                                                                                                             ; ==| || [B.3] T5_RH     ||
.t5_proceed:                                                                                                          ; | || [B.3] LBL_TP    ||
    mov     eax, OMNI_ASM_TRYTE5_PROCEED                                                                              ; | || [B.3] LD_TP     ||
    ret                                                                                                             ; ==| || [B.3] RET_TP    ||
.t5_await:                                                                                                            ; | || [B.3] LBL_TA    ||
    mov     eax, OMNI_ASM_TRYTE5_AWAIT                                                                                ; | || [B.3] LD_TA     ||
    ret                                                                                                             ; ==| || [B.3] RET_TA    ||
.t5_rollback:                                                                                                         ; | || [B.3] LBL_TR    ||
    mov     eax, OMNI_ASM_TRYTE5_RBK                                                                                  ; | || [B.3] LD_TR     ||
    ret                                                                                                             ; ==| || [B.3] RET_TR    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
; ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
; ||   : For Everyday Builders: Keeps each hardware calculation short, pure, and isolated so nothing touches memory     : || [B.4] HUMAN     ||
; ||   :   outside the registers it explicitly declares.                                                                : || [B.4] HUMAN+    ||
; ||   : For Intermediate Developers: Supplies `omni_asm_template_clamp`, `omni_asm_template_eval`, and                 : || [B.4] INTERMED  ||
; ||   :   `omni_asm_template_tryte5` under System V AMD64 leaf conventions with full `; DOC:` contracts.               : || [B.4] INTERMED+ ||
; ||   : For Senior Engineers & CPI-SI Agents: Zero-heap, zero-float Y-Space routines over Block 2 static equates,      : || [B.4] ENGINE    ||
; ||   :   cleanly separated from Block 4 self-audits and Block 5 Flight Card/commit ports (`no_leak=true`).            : || [B.4] ENGINE+   ||
; ||   : @body_contract class=asm_body.nasm | archetype=operational | subsystems=3 | zero_heap=true | wx_safe=true      : || [B.4] CONTRACT  ||
; ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3           : || [B.4] CONTRACT+ ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.4] FLOOR     ||
; +=======================================================================================================================+===================+
