/* +===================================================================================================================+===================+ */
/* || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Entry, Page Pins & W^X PHDRS    | [Z:+1] OPEN   || [Z:+1] OPENING  || */
/* || Level 2 Chambers: [O.0] Index | O.1 Entry | O.2 Origin Pins | O.3 W^X PHDRS | O.4 DAR/T4 | O.5 Model | O.6 Gate  || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ O.0: Opening Index & Linker Script Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [MIN/REQ] O.0   || */
/* || | - [class]  ld_opening.linker : GNU `ld` / LLVM `lld` entry symbol, landmark constants & W^X `PHDRS`.         | || [O.0] HOST_CLS  || */
/* || | - [O.1]    [MIN/REQ] File Doc & Entry      : Hoverable docblock + canonical `ENTRY(_omni_start)` latch.      | || [O.0] ITEM_1    || */
/* || | - [O.2]    [MIN/REQ] Landmark Constants    : Rev 5, 4 KiB page size, 1 MiB base origin & 16 MiB ceiling.     | || [O.0] ITEM_2    || */
/* || | - [O.3]    [MIN/REQ] Explicit W^X PHDRS    : Separate RX (`5`), R (`4`), and RW (`6`) segments (no `7` RWE). | || [O.0] ITEM_3    || */
/* || | - [O.4]    [STD]     DAR & Baton Pins      : `E-LANG-1401..1404` subcode symbols & Wing-7B baton `0x1000`.   | || [O.0] ITEM_4    || */
/* || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Tri-audience mental model + verified `@intake_posture` gate.    | || [O.0] ITEM_5    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.0] END       || */
/* || +---[ O.1: Hoverable Linker Docstring & Entry Symbol Declaration | Z=0 THRESHOLD ]-----------------------------+ || [MIN/REQ] O.1   || */
/* || | DOC: WHAT - Declares `ENTRY(_omni_start)` and binds DAR contract `[E-LANG-1401..1404]` at top of Block 2.    | || [O.1] DOC_WHAT  || */
/* || | DOC: WHY  - Explicit entry points eliminate ambiguous ELF start addresses across bare-metal bootloaders.     | || [O.1] DOC_WHY   || */
/* || | DOC: HOW  - Uses pure C-block comments (strictly zero `//` comments rejected by `ld.bfd`) + `ENTRY(...)`.    | || [O.1] DOC_HOW   || */
/* || | ---[ O.1.1: Hoverable Linker Brief & Entry Symbol Latch ([MIN/REQ]) ]--------------------------------------  | || [O.1.1] ENTRY   || */
/* || | - - [ Group O.1.1.a: File Docstring & `ENTRY(_omni_start)` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   || */
/**
 * @file
 * @brief Track N GNU `ld` / LLVM `lld` Option A 143+1 bare-metal W^X linker script template.
 * @note Invariant: Strict W^X segment separation (`FLAGS(5)` text, `FLAGS(4)` rodata,
 *   `FLAGS(6)` data/bss); `FLAGS(7)` (R+W+X) is unconditionally forbidden.
 * @note DAR: `[E-LANG-1401]` missing ENTRY/SECTIONS or `//` comment, `[E-LANG-1402]` RWE/overlap,
 *   `[W-LANG-1403]` missing ASSERT/docblock, `[E-LANG-1404]` linker self-audit halt.
 */                                                                                                               /* | || [O.1] FILE_DOC  || */
ENTRY(_omni_start)                                                                                              /* ==| || [O.1] ENTRY_SYM || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.1] END       || */
/* || +---[ O.2: Immutable ABI Revision, Page Size & Physical Origin Landmarks | Z=0 AXIOMS ]------------------------+ || [MIN/REQ] O.2   || */
/* || | DOC: WHAT - Locks Rev 5, 4 KiB page alignment, 1 MiB physical base landmark, and 16 MiB image ceiling.       | || [O.2] DOC_WHAT  || */
/* || | DOC: WHY  - Centralizes every address landmark in Block 2 so Block 3 SECTIONS & Block 4 ASSERT stay synced.  | || [O.2] DOC_WHY   || */
/* || | DOC: HOW  - Top-level linker symbol definitions exported cleanly into the ELF symbol table.                  | || [O.2] DOC_HOW   || */
/* || | ---[ O.2.1: Immutable Revision & Memory Landmark Symbols ([MIN/REQ]) ]-------------------------------------  | || [O.2.1] AXIOMS  || */
/* || | - - [ Group O.2.1.a: Rev 5, Page Alignment, Base Origin & Ceiling Bounds ] - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   || */
OMNI_LD_INTERFACE_REV  = 5;                                                                                     /* ==| || [PIN] REV=5     || */
OMNI_LD_PAGE_BYTES     = 0x00001000;                                                                            /* ==| || [PIN] PAGE=4K   || */
OMNI_LD_IMAGE_BASE     = 0x00100000;                                                                            /* ==| || [PIN] BASE=1M   || */
OMNI_LD_IMAGE_MAX_SPAN = 0x01000000;                                                                              /* | || [PIN] MAX=16M   || */
OMNI_LD_BATON_BIT      = 0x1000;                                                                                /* ==| || [PIN] BTN=1000  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.2] END       || */
/* || +---[ O.3: Explicit W^X Program Headers (`PHDRS`: RX=5, R=4, RW=6; Zero RWE=7) | Z=0 WX_PHDRS ]----------------+ || [MIN/REQ] O.3   || */
/* || | DOC: WHAT - Declares three mutually exclusive `PT_LOAD` program headers enforcing strict Write XOR Execute.  | || [O.3] DOC_WHAT  || */
/* || | DOC: WHY  - Prevents hardware page tables from ever mapping a writable page as executable (`FLAGS(7)`).      | || [O.3] DOC_WHY   || */
/* || | DOC: HOW  - Assigns `text`=`FLAGS(5)` (R+X), `rodata`=`FLAGS(4)` (R), and `data`=`FLAGS(6)` (R+W).           | || [O.3] DOC_HOW   || */
/* || | ---[ O.3.1: Strict Write-XOR-Execute ELF `PHDRS` Table ([MIN/REQ]) ]---------------------------------------  | || [O.3.1] PHDRS   || */
/* || | - - [ Group O.3.1.a: `text` (5), `rodata` (4), and `data` (6) `PT_LOAD` Segments ] - - - - - - - - - - - -   | || [GRP] O.3.1.a   || */
/**
 * @brief Explicit W^X ELF program header table (`PF_R=4`, `PF_W=2`, `PF_X=1`).
 * @note Invariant: Zero segment may carry `FLAGS(7)` (`PF_R | PF_W | PF_X`).
 * @note DAR: Any R+W+X segment trips `[E-LANG-1402 | Tryte5 247/0xF7 TrapPrivilege]`.
 */                                                                                                               /* | || [O.3] DOC_PHDR  || */
PHDRS                                                                                                             /* | || [O.3] PHDR_OPN  || */
{                                                                                                                 /* | || [O.3] PHDR_BRC  || */
    text   PT_LOAD FLAGS(5);                                                                                    /* ==| || [O.3] SEG_RX    || */
    rodata PT_LOAD FLAGS(4);                                                                                    /* ==| || [O.3] SEG_R     || */
    data   PT_LOAD FLAGS(6);                                                                                    /* ==| || [O.3] SEG_RW    || */
}                                                                                                                 /* | || [O.3] PHDR_END  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.3] END       || */
/* || +---[ O.4: Link-Time T4 Verdict, Tryte5 Sentinel & DAR Subcode Symbols | Z=0 DAR_PINS ]------------------------+ || [STD] O.4 DAR   || */
/* || | DOC: WHAT - Locks quad-state T4 integers, Tryte5 sentinel constants (`243..246`) & `E-LANG-1401..1404` pins. | || [O.4] DOC_WHAT  || */
/* || | DOC: WHY  - Allows Block 4 `ASSERT`s and Block 5 closing witness symbols to stay 1:1 with Track 0/7 enums.   | || [O.4] DOC_WHY   || */
/* || | DOC: HOW  - Top-level `PROVIDE(...)` linker symbols carrying zero runtime section weight.                    | || [O.4] DOC_HOW   || */
/* || | ---[ O.4.1: T4 Verdict, Tryte5 Trunk & DAR Subcode Linker Symbols ([STD]) ]--------------------------------  | || [O.4.1] SYMS    || */
/* || | - - [ Group O.4.1.a: `OMNI_LD_T4_*`, `OMNI_LD_TRYTE5_*` & `OMNI_LD_ERR_*` ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   || */
PROVIDE(OMNI_LD_T4_PROCEED     = 1);                                                                              /* | || [O.4] T4_PRO    || */
PROVIDE(OMNI_LD_T4_AWAIT       = 0);                                                                              /* | || [O.4] T4_AW     || */
PROVIDE(OMNI_LD_TRYTE5_HALT    = 243);                                                                            /* | || [O.4] T5_HLT    || */
PROVIDE(OMNI_LD_TRYTE5_RBK     = 244);                                                                            /* | || [O.4] T5_RBK    || */
PROVIDE(OMNI_LD_TRYTE5_AWAIT   = 245);                                                                            /* | || [O.4] T5_AW     || */
PROVIDE(OMNI_LD_TRYTE5_PROCEED = 246);                                                                            /* | || [O.4] T5_PRO    || */
PROVIDE(OMNI_LD_ERR_OK         = 0);                                                                              /* | || [ERR] OK=0      || */
PROVIDE(OMNI_LD_ERR_SYNTAX     = 1401);                                                                           /* | || [ERR] E_1401    || */
PROVIDE(OMNI_LD_ERR_WX         = 1402);                                                                           /* | || [ERR] E_1402    || */
PROVIDE(OMNI_LD_ERR_ASSERT     = 1403);                                                                           /* | || [ERR] W_1403    || */
PROVIDE(OMNI_LD_ERR_SELF_AUDIT = 1404);                                                                           /* | || [ERR] E_1404    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [O.4] END       || */
/* ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  || */
/* ||   : For Everyday Builders: Sets the program's starting point and draws hard walls between code and data first. : || [O.5] HUMAN     || */
/* ||   : For Intermediate Developers: Locks `ENTRY(_omni_start)`, 4 KiB page alignment, 1 MiB origin, and strict    : || [O.5] INTERMED  || */
/* ||   :   W^X `PHDRS` (`5`/`4`/`6`) using pure C-block Option A `143+1` comments valid in `ld.bfd` and `ld.lld`.   : || [O.5] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X with zero magic numbers in Block 3     : || [O.5] ENGINE    || */
/* ||   :   `SECTIONS` and full `E-LANG-1401..1404` diagnostic pins ahead of Block 4 link-time `ASSERT` gates.       : || [O.5] ENGINE+   || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] FLOOR     || */
/* ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [O.6] Z=-1 BOX  || */
/* ||   : @intake_posture class=ld_opening.linker | wx_safe=true | zero_deps=true | zero_heap=true | wx_phdrs=true   : || [O.6] POSTURE   || */
/* ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri                        : || [O.6] POSTURE+  || */
/* ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=4                                    : || [O.6] POSTURE++ || */
/* ||   : Static Hemisphere X settled (class=ld_opening.linker); yielding cleanly across OPENING --> BODY.           : || [O.6] READY     || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [O.6] FLOOR     || */
/* +===================================================================================================================+===================+ */
