/* +===================================================================================================================+===================+ */
/* || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | GAS Equates, DAR Pins & POD ABI | [Z:+1] OPEN   || [Z:+1] OPENING  || */
/* || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 ABI Pins | O.3 Corridor/DAR | O.4 POD Layout | O.5 Model | O.6     || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ O.0: Opening Index & GNU GAS Assembly Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [MIN/REQ] O.0   || */
/* || | - [class]  asm_opening.gas : Portable GNU Assembler `.equ` pins, DAR error band & 16B/20B C-ABI offsets.     | || [O.0] HOST_CLS  || */
/* || | - [O.1]    [MIN/REQ] File Doc & Guard      : Multi-line hover docblock + portable `.text` intake contract.   | || [O.0] ITEM_1    || */
/* || | - [O.2]    [MIN/REQ] Immutable ABI Pins    : Rev 5, width ladder (16..64 bit <=> 8..32 trit) & baton bit.    | || [O.0] ITEM_2    || */
/* || | - [O.3]    [MIN/REQ] Corridor & DAR Codes  : MIN/IDEAL/MAX walls, T4 verdicts (+1/0/-1/-2) & Rank-0 codes.   | || [O.0] ITEM_3    || */
/* || | - [O.4]    [STD]     POD Byte Offsets      : Exact 16B Proof Sheet & 20B Flight Card C-ABI offsets (`.equ`). | || [O.0] ITEM_4    || */
/* || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Tri-audience mental model + verified `@intake_posture` gate.    | || [O.0] ITEM_5    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.0] END       || */
/* || +---[ O.1: Portable GAS File Docstring & Preprocessor/Raw-AS Intake | Z=0 THRESHOLD ]--------------------------+ || [MIN/REQ] O.1   || */
/* || | DOC: WHAT - Opens a multi-line hover docblock documenting ABI, register contract, and `E-LANG-1301..1304`.   | || [O.1] DOC_WHAT  || */
/* || | DOC: WHY  - Pure C-block comments work uniformly in raw `as`, `gcc -c`, and `clang -c` across all targets.   | || [O.1] DOC_WHY   || */
/* || | DOC: HOW  - Emits hoverable doc window followed by portable `.equ` ABI pin declarations in O.2..O.4.         | || [O.1] DOC_HOW   || */
/* || | ---[ O.1.1: Hoverable GAS Module Brief & Dual-Frontend Safety ([MIN/REQ]) ]--------------------------------  | || [O.1.1] DOC     || */
/* || | - - [ Group O.1.1.a: Multi-Line GAS Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   || */
/**
 * @file
 * @brief Track N freestanding GNU Assembler (`.S`/`.s`) Option A 143+1 template module.
 * @note ABI: System V AMD64 (`%edi`, `%esi`, `%edx`, `%rcx` args; `%eax` return; callee-saved
 *   `%rbx`, `%rbp`, `%r12..%r15`; zero dynamic heap allocation; non-exec `.note.GNU-stack`).
 * @note DAR: `[E-LANG-1301]` missing directives, `[E-LANG-1302]` W^X/heap fault,
 *   `[W-LANG-1303]` missing docblock, `[E-LANG-1304]` self-audit halt.
 */                                                                                                               /* | || [O.1] FILE_DOC  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.1] END       || */
/* || +---[ O.2: Immutable Interface Revision, Width Ladder & Baton Equates | Z=0 AXIOMS ]---------------------------+ || [MIN/REQ] O.2   || */
/* || | DOC: WHAT - Locks Rev 5 ABI pin, 16..64 bit <=> 8..32 trit ladder constants, and earned baton mask.          | || [O.2] DOC_WHAT  || */
/* || | DOC: WHY  - Zero magic literals in Block 3 subroutines; every bound is verified statically in Block 4 A.1.   | || [O.2] DOC_WHY   || */
/* || | DOC: HOW  - Assembly-time `.equ` symbol constants with zero runtime storage overhead.                        | || [O.2] DOC_HOW   || */
/* || | ---[ O.2.1: Immutable ABI Revision & Width Ladder Equates ([MIN/REQ]) ]------------------------------------  | || [O.2.1] AXIOMS  || */
/* || | - - [ Group O.2.1.a: Rev 5, Bit/Trit Ladder & Baton Mask Pins ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   || */
.equ OMNI_GAS_INTERFACE_REV,  5                                                                                 /* ==| || [PIN] REV=5     || */
.equ OMNI_GAS_WORD_MIN_BITS,  16                                                                                  /* | || [PIN] W_MIN=16  || */
.equ OMNI_GAS_WORD_MAX_BITS,  64                                                                                  /* | || [PIN] W_MAX=64  || */
.equ OMNI_GAS_TRIT_MIN_LANES, 8                                                                                   /* | || [PIN] T_MIN=8   || */
.equ OMNI_GAS_TRIT_MAX_LANES, 32                                                                                  /* | || [PIN] T_MAX=32  || */
.equ OMNI_GAS_BATON_BIT,      0x0800                                                                            /* ==| || [PIN] BTN=0800  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.2] END       || */
/* || +---[ O.3: Envelope Corridor Walls, T4 Verdicts, Tryte5 Sentinels & DAR Subcodes | Z=0 CORRIDOR ]--------------+ || [MIN/REQ] O.3   || */
/* || | DOC: WHAT - Locks MIN/IDEAL/MAX corridor walls, quad-state T4 verdicts, Tryte5 243..246 & Rank-0 error band. | || [O.3] DOC_WHAT  || */
/* || | DOC: WHY  - Gives Block 3 routines and Block 4/5 gates identical numeric contracts with Track 0 C/Rust.      | || [O.3] DOC_WHY   || */
/* || | DOC: HOW  - Assembly-time `.equ` constants checked statically via `.if` / `.error` inside Block 4 A.1.       | || [O.3] DOC_HOW   || */
/* || | ---[ O.3.1: Capacity Corridor, Quad-State T4 & Tryte5 Trunk Equates ([MIN/REQ]) ]--------------------------  | || [O.3.1] BOUNDS  || */
/* || | - - [ Group O.3.1.a: MIN/IDEAL/MAX Walls, T4 Verdicts & Tryte5 Sentinels ] - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   || */
.equ OMNI_GAS_MIN_CAP,        16                                                                                  /* | || [O.3] MIN_CAP   || */
.equ OMNI_GAS_IDEAL_CAP,      64                                                                                  /* | || [O.3] IDEAL_CAP || */
.equ OMNI_GAS_MAX_CAP,        1024                                                                                /* | || [O.3] MAX_CAP   || */
.equ OMNI_GAS_T4_PROCEED,     1                                                                                 /* ==| || [O.3] T4_PRO    || */
.equ OMNI_GAS_T4_AWAIT,       0                                                                                 /* ==| || [O.3] T4_AW     || */
.equ OMNI_GAS_T4_ROLLBACK,    -1                                                                                /* ==| || [O.3] T4_RBK    || */
.equ OMNI_GAS_T4_HALT,        -2                                                                                /* ==| || [O.3] T4_HLT    || */
.equ OMNI_GAS_TRYTE5_HALT,    243                                                                                 /* | || [O.3] T5_HLT    || */
.equ OMNI_GAS_TRYTE5_RBK,     244                                                                                 /* | || [O.3] T5_RBK    || */
.equ OMNI_GAS_TRYTE5_AWAIT,   245                                                                                 /* | || [O.3] T5_AW     || */
.equ OMNI_GAS_TRYTE5_PROCEED, 246                                                                                 /* | || [O.3] T5_PRO    || */
/* || | - - [ Group O.3.1.b: Rank-0 Module Error Codes (`E-LANG-1301..1304` Mapping) ] - - - - - - - - - - - - - -   | || [GRP] O.3.1.b   || */
.equ OMNI_GAS_ERR_OK,         0x0000                                                                              /* | || [ERR] OK=0      || */
.equ OMNI_GAS_ERR_DIRECTIVE,  1301                                                                                /* | || [ERR] E_1301    || */
.equ OMNI_GAS_ERR_WX_OR_HEAP, 1302                                                                                /* | || [ERR] E_1302    || */
.equ OMNI_GAS_ERR_DOC_WARN,   1303                                                                                /* | || [ERR] W_1303    || */
.equ OMNI_GAS_ERR_SELF_AUDIT, 1304                                                                                /* | || [ERR] E_1304    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.3] END       || */
/* || +---[ O.4: Zero-Padding 16-Byte Proof Sheet & 20-Byte Flight Card Byte Offsets | Z=0 POD_ABI ]-----------------+ || [STD] O.4 PODS  || */
/* || | DOC: WHAT - Pins exact C-ABI byte offsets for 16B Proof Sheet (`A.5`) and 20B Flight Card (`C.1`).           | || [O.4] DOC_WHAT  || */
/* || | DOC: WHY  - Lets GAS routines populate caller stack PODs bit-identically with C/Rust `#[repr(C)]` structs.   | || [O.4] DOC_WHY   || */
/* || | DOC: HOW  - Explicit `.equ` offsets verified statically in Block 4 A.1 (`PS_SIZE == 16`, `FC_SIZE == 20`).   | || [O.4] DOC_HOW   || */
/* || | ---[ O.4.1: 16B Proof Sheet & 20B Flight Card C-ABI Field Offsets ([STD]) ]--------------------------------  | || [O.4.1] POD_OFF || */
/* || | - - [ Group O.4.1.a: Proof Sheet (16B) & Flight Card (20B) Offset Table ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   || */
.equ OMNI_GAS_PS_OFF_BATON,   0                                                                                   /* | || [POD] PS_BTN    || */
.equ OMNI_GAS_PS_OFF_MASK,    4                                                                                   /* | || [POD] PS_MSK    || */
.equ OMNI_GAS_PS_OFF_ESC,     6                                                                                   /* | || [POD] PS_ESC    || */
.equ OMNI_GAS_PS_OFF_SECS,    8                                                                                   /* | || [POD] PS_SECS   || */
.equ OMNI_GAS_PS_OFF_VAL,     12                                                                                  /* | || [POD] PS_VAL    || */
.equ OMNI_GAS_PS_OFF_SND,     13                                                                                  /* | || [POD] PS_SND    || */
.equ OMNI_GAS_PS_OFF_T4,      14                                                                                  /* | || [POD] PS_T4     || */
.equ OMNI_GAS_PS_OFF_PAD,     15                                                                                  /* | || [POD] PS_PAD    || */
.equ OMNI_GAS_PS_SIZE,        16                                                                                /* ==| || [POD] PS_16B    || */
.equ OMNI_GAS_FC_OFF_REV,     0                                                                                   /* | || [POD] FC_REV    || */
.equ OMNI_GAS_FC_OFF_CAP,     4                                                                                   /* | || [POD] FC_CAP    || */
.equ OMNI_GAS_FC_OFF_BATON,   8                                                                                   /* | || [POD] FC_BTN    || */
.equ OMNI_GAS_FC_OFF_ERR,     12                                                                                  /* | || [POD] FC_ERR    || */
.equ OMNI_GAS_FC_OFF_T4,      16                                                                                  /* | || [POD] FC_T4     || */
.equ OMNI_GAS_FC_OFF_T5,      17                                                                                  /* | || [POD] FC_T5     || */
.equ OMNI_GAS_FC_OFF_MASK,    18                                                                                  /* | || [POD] FC_MSK    || */
.equ OMNI_GAS_FC_OFF_PAD,     19                                                                                  /* | || [POD] FC_PAD    || */
.equ OMNI_GAS_FC_SIZE,        20                                                                                /* ==| || [POD] FC_20B    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.4] END       || */
/* ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  || */
/* ||   : For Everyday Builders: Defines every constant, status code, and size limit up front before assembly runs.  : || [O.5] HUMAN     || */
/* ||   : For Intermediate Developers: Uses portable GNU `.equ` pins and C-block framing so both raw `as` (`.s`)     : || [O.5] INTERMED  || */
/* ||   :   and preprocessed `gcc -c` / `clang -c` (`.S`) assemble cleanly with zero syntax conflicts.               : || [O.5] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X with zero magic literals in Block 3    : || [O.5] ENGINE    || */
/* ||   :   and exact 16B/20B C-ABI offsets audited under `E-LANG-1301..1304` ahead of Block 3..5 verification.      : || [O.5] ENGINE+   || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     || */
/* ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [O.6] Z=-1 BOX  || */
/* ||   : @intake_posture class=asm_opening.gas | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true : || [O.6] POSTURE   || */
/* ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                        : || [O.6] POSTURE+  || */
/* ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=5                                    : || [O.6] POSTURE++ || */
/* ||   : Static Hemisphere X settled (class=asm_opening.gas); yielding cleanly across OPENING --> BODY.             : || [O.6] READY     || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     || */
/* +===================================================================================================================+===================+ */
