; +=======================================================================================================================+===================+
; || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | NASM Bits, ABI Pins & POD Offsets | [Z:+1] OPEN     || [Z:+1] OPENING  ||
; || Level 2 Chambers: [O.0] Index | O.1 Mode | O.2 ABI Pins | O.3 Corridor/DAR | O.4 POD Layout | O.5 Tri-Aud | O.6 Gate || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; || +---[ O.0: Opening Index & NASM Assembly Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [MIN/REQ] O.0   ||
; || | - [class]  asm_opening.nasm : Freestanding x86_64 NASM target mode, ABI equates, DAR codes & 16B/20B offsets.    | || [O.0] HOST_CLS  ||
; || | - [O.1]    [MIN/REQ] Target Mode & Reloc   : `[BITS 64]`, `default rel` & freestanding assembly file docblock.   | || [O.0] ITEM_1    ||
; || | - [O.2]    [MIN/REQ] Immutable ABI Pins    : Rev 5, width ladder (16..64 bit <=> 8..32 trit) & baton bit.        | || [O.0] ITEM_2    ||
; || | - [O.3]    [MIN/REQ] Corridor & DAR Codes  : MIN/IDEAL/MAX walls, T4 verdicts (+1/0/-1/-2) & Rank-0 ERR codes.   | || [O.0] ITEM_3    ||
; || | - [O.4]    [STD]     POD Byte Offsets      : Exact 16B Proof Sheet & 20B Flight Card struct offsets (`equ`).     | || [O.0] ITEM_4    ||
; || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Tri-audience mental model + verified `@intake_posture` handshake.   | || [O.0] ITEM_5    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
; || +---[ O.1: Target Architecture Mode, Relocation Default & File Docblock | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   ||
; || | DOC: WHAT - Locks x86_64 64-bit mode and RIP-relative default addressing before any code or data symbols emit.   | || [O.1] DOC_WHAT  ||
; || | DOC: WHY  - Explicit `[BITS 64]` and `default rel` prevent silent 16/32-bit encoding drift or PIE reloc faults.  | || [O.1] DOC_WHY   ||
; || | DOC: HOW  - Emits NASM mode directives cleanly at top of Block 2; audited by `E-LANG-1301` (`Rollback`).         | || [O.1] DOC_HOW   ||
; || | ---[ O.1.1: Target Mode & RIP-Relative Addressing Latch ([MIN/REQ]) ]------------------------------------------  | || [O.1.1] MODE    ||
; || | - - [ Group O.1.1.a: NASM Bits Mode & Default Relocation Directive ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
; DOC: FILE   - Track N freestanding x86_64 NASM Option A 143+1 template module.                                      ; | || [O.1] DOC_FILE  ||
; DOC: ABI    - System V AMD64 (args: rdi,rsi,rdx,rcx; ret: rax; save: rbx,rbp,r12..r15).                             ; | || [O.1] DOC_ABI   ||
; DOC: DAR    - [E-LANG-1301 | Rollback] missing [BITS]/section; [E-LANG-1302] W^X/heap violation.                    ; | || [O.1] DOC_DAR   ||
[BITS 64]                                                                                                           ; ==| || [O.1] BITS64    ||
default rel                                                                                                           ; | || [O.1] DEF_REL   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
; || +---[ O.2: Immutable Interface Revision, Width Ladder & Baton Equates | Z=0 AXIOMS ]-------------------------------+ || [MIN/REQ] O.2   ||
; || | DOC: WHAT - Locks Rev 5 ABI pin, 16..64 bit <=> 8..32 trit ladder constants, and earned baton mask.              | || [O.2] DOC_WHAT  ||
; || | DOC: WHY  - Zero magic literals in Block 3 subroutines; every bound is verified statically in Block 4 A.1.       | || [O.2] DOC_WHY   ||
; || | DOC: HOW  - Assembly-time `equ` constants with zero runtime storage footprint.                                   | || [O.2] DOC_HOW   ||
; || | ---[ O.2.1: Immutable ABI Revision & Width Ladder Equates ([MIN/REQ]) ]----------------------------------------  | || [O.2.1] AXIOMS  ||
; || | - - [ Group O.2.1.a: Rev 5, Bit/Trit Ladder & Baton Mask Pins ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
; DOC: SYMBOL - OMNI_ASM_INTERFACE_REV (equ 5): ABI pin checked in Block 4 A.1 [E-LANG-1304].                         ; | || [O.2] DOC_REV   ||
OMNI_ASM_INTERFACE_REV  equ 5                                                                                       ; ==| || [PIN] REV=5     ||
OMNI_ASM_WORD_MIN_BITS  equ 16                                                                                        ; | || [PIN] W_MIN=16  ||
OMNI_ASM_WORD_MAX_BITS  equ 64                                                                                        ; | || [PIN] W_MAX=64  ||
OMNI_ASM_TRIT_MIN_LANES equ 8                                                                                         ; | || [PIN] T_MIN=8   ||
OMNI_ASM_TRIT_MAX_LANES equ 32                                                                                        ; | || [PIN] T_MAX=32  ||
OMNI_ASM_BATON_BIT      equ 0x0800                                                                                  ; ==| || [PIN] BTN=0800  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
; || +---[ O.3: Envelope Corridor Walls, T4 Verdicts, Tryte5 Sentinels & DAR Subcodes | Z=0 CORRIDOR ]------------------+ || [MIN/REQ] O.3   ||
; || | DOC: WHAT - Locks MIN/IDEAL/MAX corridor walls, quad-state T4 verdicts, Tryte5 243..246 & Rank-0 error band.     | || [O.3] DOC_WHAT  ||
; || | DOC: WHY  - Gives Block 3 transducers and Block 4/5 gates identical numeric contracts with Track 0 C/Rust.       | || [O.3] DOC_WHY   ||
; || | DOC: HOW  - Signed/unsigned `equ` pins checked statically via `%if` assertions inside Block 4 A.1.               | || [O.3] DOC_HOW   ||
; || | ---[ O.3.1: Capacity Corridor, Quad-State T4 & Tryte5 Trunk Equates ([MIN/REQ]) ]------------------------------  | || [O.3.1] BOUNDS  ||
; || | - - [ Group O.3.1.a: MIN/IDEAL/MAX Walls, T4 Verdicts & Tryte5 Sentinels ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
OMNI_ASM_MIN_CAP        equ 16                                                                                        ; | || [O.3] MIN_CAP   ||
OMNI_ASM_IDEAL_CAP      equ 64                                                                                        ; | || [O.3] IDEAL_CAP ||
OMNI_ASM_MAX_CAP        equ 1024                                                                                      ; | || [O.3] MAX_CAP   ||
OMNI_ASM_T4_PROCEED     equ 1                                                                                       ; ==| || [O.3] T4_PRO    ||
OMNI_ASM_T4_AWAIT       equ 0                                                                                       ; ==| || [O.3] T4_AW     ||
OMNI_ASM_T4_ROLLBACK    equ -1                                                                                      ; ==| || [O.3] T4_RBK    ||
OMNI_ASM_T4_HALT        equ -2                                                                                      ; ==| || [O.3] T4_HLT    ||
OMNI_ASM_TRYTE5_HALT    equ 243                                                                                       ; | || [O.3] T5_HLT    ||
OMNI_ASM_TRYTE5_RBK     equ 244                                                                                       ; | || [O.3] T5_RBK    ||
OMNI_ASM_TRYTE5_AWAIT   equ 245                                                                                       ; | || [O.3] T5_AW     ||
OMNI_ASM_TRYTE5_PROCEED equ 246                                                                                       ; | || [O.3] T5_PRO    ||
; || | - - [ Group O.3.1.b: Rank-0 Module Error Codes (`E-LANG-1301..1304` Mapping) ] - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.b   ||
OMNI_ASM_ERR_OK         equ 0x0000                                                                                    ; | || [ERR] OK=0      ||
OMNI_ASM_ERR_DIRECTIVE  equ 1301                                                                                      ; | || [ERR] E_1301    ||
OMNI_ASM_ERR_WX_OR_HEAP equ 1302                                                                                      ; | || [ERR] E_1302    ||
OMNI_ASM_ERR_DOC_WARN   equ 1303                                                                                      ; | || [ERR] W_1303    ||
OMNI_ASM_ERR_SELF_AUDIT equ 1304                                                                                      ; | || [ERR] E_1304    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
; || +---[ O.4: Zero-Padding 16-Byte Proof Sheet & 20-Byte Flight Card Byte Offsets | Z=0 POD_ABI ]---------------------+ || [STD] O.4 PODS  ||
; || | DOC: WHAT - Pins exact C-ABI byte offsets for 16B Proof Sheet (`A.5`) and 20B Flight Card (`C.1`).               | || [O.4] DOC_WHAT  ||
; || | DOC: WHY  - Lets freestanding assembly fill caller stack buffers bit-identically with C/Rust `#[repr(C)]` PODs.  | || [O.4] DOC_WHY   ||
; || | DOC: HOW  - Explicit offset equates verified at assembly time in Block 4 A.1 (`PS_SIZE == 16`, `FC_SIZE == 20`). | || [O.4] DOC_HOW   ||
; || | ---[ O.4.1: 16B Proof Sheet & 20B Flight Card C-ABI Field Offsets ([STD]) ]------------------------------------  | || [O.4.1] POD_OFF ||
; || | - - [ Group O.4.1.a: Proof Sheet (16B) & Flight Card (20B) Offset Table ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
OMNI_ASM_PS_OFF_BATON   equ 0                                                                                         ; | || [POD] PS_BTN    ||
OMNI_ASM_PS_OFF_MASK    equ 4                                                                                         ; | || [POD] PS_MSK    ||
OMNI_ASM_PS_OFF_ESC     equ 6                                                                                         ; | || [POD] PS_ESC    ||
OMNI_ASM_PS_OFF_SECS    equ 8                                                                                         ; | || [POD] PS_SECS   ||
OMNI_ASM_PS_OFF_VAL     equ 12                                                                                        ; | || [POD] PS_VAL    ||
OMNI_ASM_PS_OFF_SND     equ 13                                                                                        ; | || [POD] PS_SND    ||
OMNI_ASM_PS_OFF_T4      equ 14                                                                                        ; | || [POD] PS_T4     ||
OMNI_ASM_PS_OFF_PAD     equ 15                                                                                        ; | || [POD] PS_PAD    ||
OMNI_ASM_PS_SIZE        equ 16                                                                                      ; ==| || [POD] PS_16B    ||
OMNI_ASM_FC_OFF_REV     equ 0                                                                                         ; | || [POD] FC_REV    ||
OMNI_ASM_FC_OFF_CAP     equ 4                                                                                         ; | || [POD] FC_CAP    ||
OMNI_ASM_FC_OFF_BATON   equ 8                                                                                         ; | || [POD] FC_BTN    ||
OMNI_ASM_FC_OFF_ERR     equ 12                                                                                        ; | || [POD] FC_ERR    ||
OMNI_ASM_FC_OFF_T4      equ 16                                                                                        ; | || [POD] FC_T4     ||
OMNI_ASM_FC_OFF_T5      equ 17                                                                                        ; | || [POD] FC_T5     ||
OMNI_ASM_FC_OFF_MASK    equ 18                                                                                        ; | || [POD] FC_MSK    ||
OMNI_ASM_FC_OFF_PAD     equ 19                                                                                        ; | || [POD] FC_PAD    ||
OMNI_ASM_FC_SIZE        equ 20                                                                                      ; ==| || [POD] FC_20B    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
; ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
; ||   : For Everyday Builders: Names every hardware size, safety limit, and status code up front before CPU code runs. : || [O.5] HUMAN     ||
; ||   : For Intermediate Developers: Locks `[BITS 64]`, `default rel`, T4/Tryte5 pins, and exact 16B/20B struct        : || [O.5] INTERMED  ||
; ||   :   offsets so NASM routines interoperate 1:1 with C headers and Rust `#[repr(C)]` FFI callers safely.           : || [O.5] INTERMED+ ||
; ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X with zero magic literals left for Block 3  : || [O.5] ENGINE    ||
; ||   :   and full `E-LANG-1301..1304` diagnostic lineage ahead of executable Block 3..5 verification.                 : || [O.5] ENGINE+   ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     ||
; ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.6] Z=-1 BOX  ||
; ||   : @intake_posture class=asm_opening.nasm | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true    : || [O.6] POSTURE   ||
; ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                            : || [O.6] POSTURE+  ||
; ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=5                                        : || [O.6] POSTURE++ ||
; ||   : Static Hemisphere X settled (class=asm_opening.nasm); yielding cleanly across OPENING --> BODY.                : || [O.6] READY     ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
; +=======================================================================================================================+===================+
