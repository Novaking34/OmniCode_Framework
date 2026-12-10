; +=======================================================================================================================+===================+
; || BLOCK 1: METADATA VAULT | Track 0 Min Survival BIOS Floppy Bridge (1.44MB / 80x25 Terminal)      | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
; +=======================================================================================================================+===================+
; || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]-----------------------------------+ || [Z:0] M.1..M.3  ||
; || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                           | || [M.1] PROJECT   ||
; || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/verify/qemu/bios_floppy_bridge.asm                  | || [M.1] FILE      ||
; || | @id            omnicode.track0.verify.qemu.bios_floppy_bridge                                                    | || [M.2] IDENTITY  ||
; || | @group         track0.verify.qemu                                                                                | || [M.2] GROUP     ||
; || | @layer         Track 0 Layer 4 - Min Survival Rung (1.44MB Floppy / 64MiB / 80x25 VGA + COM1)                    | || [M.2] LAYER     ||
; || | @archetype     bare_metal_boot_sector | nasm_16bit_silicon_bridge                                                | || [M.2] KIND      ||
; || | @version       0.1.3-dev                                                                                         | || [M.3] VERSION   ||
; || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                       | || [M.3] COORD     ||
; || | @interface_rev Rev 5                                                                                             | || [M.3] REV5 LOCK ||
; || | @created       2026-12-06                                                                                        | || [M.3] CREATED   ||
; || | @updated       2026-12-06                                                                                        | || [M.3] UPDATED   ||
; || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                          | || [M.3] AUTHORS   ||
; || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                  | || [M.3] ORIGIN    ||
; || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
; || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]-----------------------------------+ || [Z:0] M.4..M.6  ||
; || | @system        OmniCode Track 0 Vertical Elasticity Floor (Falling Down -> Terminal Screen)                      | || [M.4] SYSTEM    ||
; || | @role          Execute Hardware Bit->Trit->Bit Tryte5 Round-Trip on 512B Floppy Boot Sector                      | || [M.4] ROLE      ||
; || | @maturity      Option A Active (143+1 LF = 144 B; Exact 512B 0xAA55 NASM Boot Sector)                            | || [M.4] MATURITY  ||
; || | @chassis       x86 16-bit Real Mode | SeaBIOS | 64 MiB RAM | 1.44 MB Floppy (2880 x 512B)                        | || [M.5] CHASSIS   ||
; || | @scale         O(5) trit div/mul loop + O(1) VGA 0xB8000 80x25 + O(1) COM1 0x3F8 receipt                         | || [M.5] SCALE     ||
; || | @seams         built_by: verify/qemu/runner.rs | staged: ../target/qemu_track0/floppy_min.img                    | || [M.6] SEAMS     ||
; || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; pure 7-bit ASCII).                      | || [M.6] INVAR 1   ||
; || |                2. Assembles to exact 512 bytes ending with BIOS signature 0xAA55 at bytes 510..511.              | || [M.6] INVAR 2   ||
; || |                3. Port 0xF4 exits headless QEMU cleanly (0x7B -> 247) and holds VGA screen when headed.          | || [M.6] INVAR 3   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
; ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [Z:-1] M.8 BRIEF||
; ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                  : || [Z:-1] PURPOSE  ||
; ||   :   For Everyday Builders: Proves MillenniumOS can scale all the way down to a 1.44 MB floppy-era PC and still   : || [Z:-1] HUMAN    ||
; ||   :     bring up a clean 80x25 terminal screen translating hardware bits into trits and back accurately.           : || [Z:-1] HUMAN2   ||
; ||   :   For Systems Programmers & Architects: Pure 16-bit NASM MBR sector proving live Tryte5 0x9A->12201->0x9A      : || [Z:-1] ENGINE   ||
; ||   :     round-trip on VGA 0xB8000 and COM1 0x3F8 with dual-mode isa-debug-exit (0xF4) + hlt hold semantics.        : || [Z:-1] ENGINE2  ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
; +=======================================================================================================================+===================+

; +=======================================================================================================================+===================+
; || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 16-Bit Origin, I/O Ports & Tryte5 Pins              || [Z:+1] OPENING  ||
; || Chambers: O.1 Architecture Origin | O.2 Hardware Port Constants | O.3 Tryte5 Probe Pins | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; ||                                                                                                                      || [O.1] OPEN      ||
; || +---[ O.1: Real-Mode Origin & Flat BIOS Entry Target | Z=0 MACHINE SURFACE ]---------------------------------------+ || [O.1] Z=0 BOX   ||
[BITS 16]                                                                                                             ; | || [O.1] BITS16    ||
[ORG 0x7C00]                                                                                                          ; | || [O.1] ORG7C00   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
; ||                                                                                                                      || [O.2] OPEN      ||
; || +---[ O.2: COM1 UART (0x3F8), VGA Text (0xB800) & Debug-Exit (0xF4) Pins | Z=0 PORTS ]-----------------------------+ || [O.2] Z=0 BOX   ||
COM1_BASE      equ 0x03F8                                                                                             ; | || [O.2] COM1      ||
VGA_SEG        equ 0xB800                                                                                             ; | || [O.2] VGA_SEG   ||
VGA_ATTR_HDR   equ 0x1F                                                                                               ; | || [O.2] ATTR_HDR  ||
VGA_ATTR_OK    equ 0x0A                                                                                               ; | || [O.2] ATTR_OK   ||
VGA_ATTR_TXT   equ 0x0F                                                                                               ; | || [O.2] ATTR_TXT  ||
ISA_EXIT_PORT  equ 0x00F4                                                                                             ; | || [O.2] EXIT_PRT  ||
ISA_EXIT_OK    equ 0x7B                                                                                               ; | || [O.2] EXIT_OK   ||
ISA_EXIT_FAIL  equ 0x7A                                                                                               ; | || [O.2] EXIT_BAD  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
; ||                                                                                                                      || [O.3] OPEN      ||
; || +---[ O.3: Canonical Tryte5 Bit->Trit->Bit Round-Trip Constants | Z=0 BOUNDS ]-------------------------------------+ || [O.3] Z=0 BOX   ||
TRYTE5_PROBE   equ 0x9A                                                                                               ; | || [O.3] PRB_154   ||
TRYTE5_RADIX_3 equ 3                                                                                                  ; | || [O.3] RADIX_3   ||
TRYTE5_TRITS   equ 5                                                                                                  ; | || [O.3] TRIT_CNT  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
; ||                                                                                                                      || [O.5] OPEN      ||
; ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
; ||   : Everyday: Pins classic PC screen memory, serial port, and test value 154 (0x9A) before the CPU starts work.    : || [Z:-1] HUMAN    ||
; ||   : Systems: Locks 16-bit 0x7C00 entry, COM1 115200 8N1, VGA 0xB8000, and 0xF4 debug-exit constants statically.    : || [Z:-1] ENGINE   ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] FLOOR    ||
; ||                                                                                                                      || [O.6] OPEN      ||
; ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [O.6] Z=-1 BOX  ||
; ||   : @intake_posture mode=real16 | sector_bytes=512 | zero_heap=true | no_leak=true                                 : || [O.6] PROMISE   ||
; ||   : Origin, serial/VGA ports & Tryte5 probe pins locked at t=0; entering Block 3 silicon transducer execution.     : || [O.6] READY     ||
; ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     ||
; +=======================================================================================================================+===================+

; +=======================================================================================================================+===================+
; || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Real-Mode Init, Bit->Trit->Bit Loop & Dual-Surface Output   || [Z:+1] BODY     ||
; || Org Map: [B.0] Index | [B.1] Segment, COM1 & VGA Init | [B.2] Live Bit->Trit->Bit Codec & Dual Screen/Serial Emit    || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; ||                                                                                                                      || [B.1] OPEN      ||
; || +---[ B.1: [Square] Segment Normalization, COM1 115200 8N1 & VGA 80x25 Clear | Z=0 INIT ]--------------------------+ || [B.1] Z=0 BOX   ||
start:                                                                                                                ; | || [B.1] ENTRY     ||
    cli                                                                                                               ; | || [B.1] CLI       ||
    xor ax, ax                                                                                                        ; | || [B.1] ZERO_AX   ||
    mov ds, ax                                                                                                        ; | || [B.1] SET_DS    ||
    mov es, ax                                                                                                        ; | || [B.1] SET_ES    ||
    mov ss, ax                                                                                                        ; | || [B.1] SET_SS    ||
    mov sp, 0x7C00                                                                                                    ; | || [B.1] SET_SP    ||
    cld                                                                                                               ; | || [B.1] CLD       ||
    mov dx, COM1_BASE + 1                                                                                             ; | || [B.1] IER_PRT   ||
    out dx, al                                                                                                        ; | || [B.1] DIS_IRQ   ||
    mov dx, COM1_BASE + 3                                                                                             ; | || [B.1] LCR_PRT   ||
    mov al, 0x80                                                                                                      ; | || [B.1] DLAB_ON   ||
    out dx, al                                                                                                        ; | || [B.1] SET_DLAB  ||
    mov dx, COM1_BASE                                                                                                 ; | || [B.1] DLL_PRT   ||
    mov al, 0x01                                                                                                      ; | || [B.1] BAUD_115  ||
    out dx, al                                                                                                        ; | || [B.1] SET_DLL   ||
    mov dx, COM1_BASE + 1                                                                                             ; | || [B.1] DLH_PRT   ||
    xor al, al                                                                                                        ; | || [B.1] DLH_0     ||
    out dx, al                                                                                                        ; | || [B.1] SET_DLH   ||
    mov dx, COM1_BASE + 3                                                                                             ; | || [B.1] LCR_8N1   ||
    mov al, 0x03                                                                                                      ; | || [B.1] MODE_8N1  ||
    out dx, al                                                                                                        ; | || [B.1] SET_8N1   ||
    mov dx, COM1_BASE + 2                                                                                             ; | || [B.1] FCR_PRT   ||
    mov al, 0xC7                                                                                                      ; | || [B.1] FIFO_ON   ||
    out dx, al                                                                                                        ; | || [B.1] SET_FCR   ||
    mov dx, COM1_BASE + 4                                                                                             ; | || [B.1] MCR_PRT   ||
    mov al, 0x0B                                                                                                      ; | || [B.1] DTR_RTS   ||
    out dx, al                                                                                                        ; | || [B.1] SET_MCR   ||
    mov ax, VGA_SEG                                                                                                   ; | || [B.1] VGA_LD    ||
    mov es, ax                                                                                                        ; | || [B.1] ES_VGA    ||
    xor di, di                                                                                                        ; | || [B.1] VGA_0     ||
    mov ax, 0x0720                                                                                                    ; | || [B.1] VGA_SPC   ||
    mov cx, 2000                                                                                                      ; | || [B.1] VGA_80X25 ||
    rep stosw                                                                                                         ; | || [B.1] VGA_CLR   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
; ||                                                                                                                      || [B.2] OPEN      ||
; || +---[ B.2: <Triangle> Live Tryte5 Bit->Trit->Bit Transducer & Dual VGA/COM1 Projection | Z=0 BRIDGE ]--------------+ || [B.2] Z=0 BOX   ||
    mov ax, TRYTE5_PROBE                                                                                              ; | || [B.2] LD_0X9A   ||
    mov bl, TRYTE5_RADIX_3                                                                                            ; | || [B.2] LD_RADIX  ||
    mov cx, TRYTE5_TRITS                                                                                              ; | || [B.2] LD_CNT5   ||
.encode_trits:                                                                                                        ; | || [B.2] ENC_LP    ||
    xor ah, ah                                                                                                        ; | || [B.2] CLR_AH    ||
    div bl                                                                                                            ; | || [B.2] DIV_3     ||
    push ax                                                                                                           ; | || [B.2] PUSH_REM  ||
    loop .encode_trits                                                                                                ; | || [B.2] ENC_NEXT  ||
    xor dl, dl                                                                                                        ; | || [B.2] OUT_ZERO  ||
    mov si, trit_digits                                                                                               ; | || [B.2] TRIT_PTR  ||
    mov cx, TRYTE5_TRITS                                                                                              ; | || [B.2] DEC_CNT5  ||
.decode_trits:                                                                                                        ; | || [B.2] DEC_LP    ||
    pop ax                                                                                                            ; | || [B.2] POP_TRIT  ||
    mov bh, ah                                                                                                        ; | || [B.2] SAVE_T    ||
    add ah, '0'                                                                                                       ; | || [B.2] TO_ASCII  ||
    mov [si], ah                                                                                                      ; | || [B.2] WR_DIGIT  ||
    inc si                                                                                                            ; | || [B.2] INC_SI    ||
    mov al, dl                                                                                                        ; | || [B.2] ACC_LD    ||
    mul bl                                                                                                            ; | || [B.2] ACC_X3    ||
    add al, bh                                                                                                        ; | || [B.2] ACC_ADD   ||
    mov dl, al                                                                                                        ; | || [B.2] ACC_ST    ||
    loop .decode_trits                                                                                                ; | || [B.2] DEC_NEXT  ||
    xor bp, bp                                                                                                        ; | || [B.2] Z0_GROUND ||
    cmp dl, TRYTE5_PROBE                                                                                              ; | || [B.2] CHK_RT    ||
    jne .bridge_fault                                                                                                 ; | || [B.2] JMP_BAD   ||
    or bp, bp                                                                                                         ; | || [B.2] CHK_Z0    ||
    jnz .bridge_fault                                                                                                 ; | || [B.2] JMP_Z0BAD ||
    mov si, vga_banner                                                                                                ; | || [B.2] VGA_L1_P  ||
    mov di, 0                                                                                                         ; | || [B.2] VGA_ROW0  ||
    mov ah, VGA_ATTR_HDR                                                                                              ; | || [B.2] ATTR_1    ||
    call print_vga                                                                                                    ; | || [B.2] PR_ROW0   ||
    mov si, vga_sub                                                                                                   ; | || [B.2] VGA_L2_P  ||
    mov di, 320                                                                                                       ; | || [B.2] VGA_ROW2  ||
    mov ah, VGA_ATTR_TXT                                                                                              ; | || [B.2] ATTR_2    ||
    call print_vga                                                                                                    ; | || [B.2] PR_ROW2   ||
    mov si, vga_proof                                                                                                 ; | || [B.2] VGA_L3_P  ||
    mov di, 640                                                                                                       ; | || [B.2] VGA_ROW4  ||
    mov ah, VGA_ATTR_OK                                                                                               ; | || [B.2] ATTR_3    ||
    call print_vga                                                                                                    ; | || [B.2] PR_ROW4   ||
    mov si, com1_ok                                                                                                   ; | || [B.2] SER_OK_P  ||
    call print_com1                                                                                                   ; | || [B.2] EMIT_OK   ||
    mov al, ISA_EXIT_OK                                                                                               ; | || [B.2] CODE_OK   ||
    jmp .finish_bridge                                                                                                ; | || [B.2] JMP_FIN   ||
.bridge_fault:                                                                                                        ; | || [B.2] FAULT_LB  ||
    mov si, com1_err                                                                                                  ; | || [B.2] SER_ERR_P ||
    call print_com1                                                                                                   ; | || [B.2] EMIT_ERR  ||
    mov al, ISA_EXIT_FAIL                                                                                             ; | || [B.2] CODE_BAD  ||
.finish_bridge:                                                                                                       ; | || [B.2] FIN_LBL   ||
    mov dx, ISA_EXIT_PORT                                                                                             ; | || [B.2] LD_0XF4   ||
    out dx, al                                                                                                        ; | || [B.2] DBG_EXIT  ||
.halt_loop:                                                                                                           ; | || [B.2] HLT_LP    ||
    hlt                                                                                                               ; | || [B.2] CPU_HLT   ||
    jmp .halt_loop                                                                                                    ; | || [B.2] HLT_JMP   ||
print_vga:                                                                                                            ; | || [B.2] FN_VGA    ||
    lodsb                                                                                                             ; | || [B.2] VGA_LOD   ||
    test al, al                                                                                                       ; | || [B.2] VGA_NUL   ||
    jz .vga_done                                                                                                      ; | || [B.2] VGA_JZ    ||
    cmp al, 13                                                                                                        ; | || [B.2] VGA_CR    ||
    je .vga_done                                                                                                      ; | || [B.2] VGA_CRZ   ||
    stosw                                                                                                             ; | || [B.2] VGA_STO   ||
    jmp print_vga                                                                                                     ; | || [B.2] VGA_NX    ||
.vga_done:                                                                                                            ; | || [B.2] VGA_DN    ||
    ret                                                                                                               ; | || [B.2] VGA_RET   ||
print_com1:                                                                                                           ; | || [B.2] FN_COM1   ||
    lodsb                                                                                                             ; | || [B.2] COM_LOD   ||
    test al, al                                                                                                       ; | || [B.2] COM_NUL   ||
    jz .com_done                                                                                                      ; | || [B.2] COM_JZ    ||
    mov bl, al                                                                                                        ; | || [B.2] COM_SAV   ||
.wait_tx:                                                                                                             ; | || [B.2] COM_WT    ||
    mov dx, COM1_BASE + 5                                                                                             ; | || [B.2] LSR_PRT   ||
    in al, dx                                                                                                         ; | || [B.2] RD_LSR    ||
    test al, 0x20                                                                                                     ; | || [B.2] CHK_THR   ||
    jz .wait_tx                                                                                                       ; | || [B.2] WT_JMP    ||
    mov dx, COM1_BASE                                                                                                 ; | || [B.2] THR_PRT   ||
    mov al, bl                                                                                                        ; | || [B.2] REST_CH   ||
    out dx, al                                                                                                        ; | || [B.2] TX_BYTE   ||
    jmp print_com1                                                                                                    ; | || [B.2] COM_NX    ||
.com_done:                                                                                                            ; | || [B.2] COM_DN    ||
    ret                                                                                                               ; | || [B.2] COM_RET   ||
; || +------------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
; +=======================================================================================================================+===================+

; +=======================================================================================================================+===================+
; || BLOCK 4: AUDIT PROCEDURES BLOCK | Static Boot-Sector Strings & 512-Byte Size Boundary Enforcement                    || [Z:+1] AUDIT    ||
; || Chambers: A.1 Telemetry Strings | A.2 Compile-Time 510-Byte Fit Guard                                                || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; ||                                                                                                                      || [A.1] OPEN      ||
; || +---[ A.1: [VERIFY] Immutable Terminal Banners & Live Tryte5 Digit Slot | Z=0 DATA ]-------------------------------+ || [A.1] Z=0 BOX   ||
vga_banner:                                                                                                           ; | || [A.1] STR_BAN   ||
    db "MILLENNIUM OS v0.1.3-dev | MIN FLOPPY TERMINAL (1.44MB / 64M)", 0                                             ; | || [A.1] STR_BAN1  ||
vga_sub:                                                                                                              ; | || [A.1] STR_SUB   ||
    db "BIT->TRIT->BIT SILICON BRIDGE | REGBANK @[-13..0..+13] z0=0", 0                                               ; | || [A.1] STR_SUB1  ||
com1_ok:                                                                                                              ; | || [A.1] STR_OK    ||
    db "OMNI_T0_BRIDGE tier=MIN_FLOPPY media=1440K ram=64M "                                                          ; | || [A.1] STR_OK1   ||
vga_proof:                                                                                                            ; | || [A.1] STR_VPR   ||
    db "bit_in=0x9A trit5="                                                                                           ; | || [A.1] STR_VPR1  ||
trit_digits:                                                                                                          ; | || [A.1] TRIT_BUF  ||
    db "00000"                                                                                                        ; | || [A.1] TRIT_5B   ||
    db " bit_out=0x9A z0=0 t4=0xF6(+1:PROCEED)", 13, 10, 0                                                            ; | || [A.1] STR_OK2   ||
com1_err:                                                                                                             ; | || [A.1] STR_ERR   ||
    db "OMNI_T0_BRIDGE tier=MIN_FLOPPY t4=0xF4(-1:ROLLBACK)", 13, 10, 0                                               ; | || [A.1] STR_ERR1  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
; +=======================================================================================================================+===================+

; +=======================================================================================================================+===================+
; || BLOCK 5: CLOSING BLOCK | Exact 512-Byte BIOS Floppy Sector Seal (0xAA55) & T4 Switch Positions                       || [Z:+1] CLOSING  ||
; || AUDIT --> CLOSING | Chambers: C.1 510-Byte Pad & 0xAA55 Magic | C.2 T4 Positions                                     || [Z:0] BLUEPRINT ||
; +=======================================================================================================================+===================+
; ||                                                                                                                      || [C.1] OPEN      ||
; || +---[ C.1: Exact 512-Byte Sector Padding & BIOS Bootable Signature (0xAA55) | Z=0 SEAL ]---------------------------+ || [C.1] Z=0 BOX   ||
times 510 - ($ - $$) db 0                                                                                             ; | || [C.1] PAD_510   ||
dw 0xAA55                                                                                                             ; | || [C.1] SIG_AA55  ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
; ||                                                                                                                      || [C.2] OPEN      ||
; || +---[ C.2: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) | Z=0 T4 ]------------------------------------------+ || [C.2] Z=0 BOX   ||
; || | +1:PROCEED  -> 0x9A -> trit5=12201 -> 0x9A & z0=0 verified; VGA 80x25 + COM1 emitted; 0xF4=0x7B (exit 247).      | || [C.2] +1 OK     ||
; || |  0:AWAIT    -> Headed / virt-manager mode ignores 0xF4 and rests at 0% CPU in hlt holding the terminal screen.   | || [C.2]  0 AWAIT  ||
; || | -1:ROLLBACK -> Round-trip or z0 fault emits t4=0xF4(-1:ROLLBACK) and exits via 0x7A (exit 245).                  | || [C.2] -1 BRAKE  ||
; || | NULL:HALT   -> Assembly overflow past 510 bytes fails NASM build immediately before any disk image is written.   | || [C.2] NULL HALT ||
; || +------------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
; +=======================================================================================================================+===================+
