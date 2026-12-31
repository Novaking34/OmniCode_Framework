/* +===================================================================================================================+===================+ */
/* || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Page-Aligned W^X SECTIONS & /DISCARD/  | [Z:+1] BODY    || [Z:+1] BODY     || */
/* || Level 2 Cogs: [B.0] Org Map | [B.1] .text (RX) | [B.2] .rodata (R) | [B.3] .data/.bss (RW)+Discard | [B.4] WHY   || [Z:0] BLUEPRINT || */
/* +===================================================================================================================+===================+ */
/* || +---[ B.0: Internal Order & Cognitive Cog Map (class=ld_body.linker | B.0 -> B.1..B.3 -> B.4) | Z=0 NAV ]------+ || [B.0] ORG CHART || */
/* || | - [class]  ld_body.linker : Page-aligned ELF `SECTIONS` topology mapped strictly onto Block 2 W^X `PHDRS`.   | || [B.0] HOST_CLS  || */
/* || | - [B.1] [Square]   [MIN/REQ] Executable Text   : `.text` aligned to 4 KiB on `:text` (`FLAGS(5)` RX).        | || [B.0] ITEM_1    || */
/* || | - [B.2] <Triangle> [MIN/REQ] Read-Only Data    : `.rodata` aligned to 4 KiB on `:rodata` (`FLAGS(4)` R).     | || [B.0] ITEM_2    || */
/* || | - [B.3] {Circle}   [MIN/REQ] Writable & Discard: `.data`/`.bss` (`:data` RW) + `/DISCARD/` section hygiene.  | || [B.0] ITEM_3    || */
/* || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Boundary symbols exported cleanly ahead of Block 4 ASSERTs. | || [B.0] ITEM_4    || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.0] END       || */
/**
 * @brief Canonical W^X page-aligned ELF section layout rooted at `OMNI_LD_IMAGE_BASE` (1 MiB).
 * @note Invariant: Every section starts on a 4 KiB page boundary and binds to its matching W^X
 *   `PHDRS` segment (`:text`, `:rodata`, `:data`); unwind/comment clutter drops in `/DISCARD/`.
 * @note DAR: Missing `SECTIONS` -> `[E-LANG-1401]`; mixed RWX segment -> `[E-LANG-1402]`.
 */                                                                                                               /* | || [B.0] DOC_SECS  || */
SECTIONS                                                                                                        /* ==| || [B.0] SEC_OPEN  || */
{                                                                                                                 /* | || [B.0] BRC_OPEN  || */
    . = OMNI_LD_IMAGE_BASE;                                                                                     /* ==| || [B.0] DOT_BASE  || */
    _omni_image_start = .;                                                                                        /* | || [B.0] IMG_BEG   || */
/* || +---[ B.1: [Square] Read-Execute Instruction Section (`.text` -> `:text` FLAGS(5)) | Z=0 TEXT ]----------------+ || [B.1] TEXT      || */
/* || | DOC: WHAT - Places executable startup stubs and `.text*` instructions into read-only executable `:text`.     | || [B.1] DOC_WHAT  || */
/* || | DOC: WHY  - Isolates executable code on dedicated 4 KiB pages apart from writable `.data`/`.bss`.            | || [B.1] DOC_WHY   || */
/* || | DOC: HOW  - Exports `_omni_text_start` and `_omni_text_end` landmarks checked by Block 4 `ASSERT` gates.     | || [B.1] DOC_HOW   || */
/* || | ---[ B.1.1: Page-Aligned `.text` Section Mapping ([MIN/REQ]) ]---------------------------------------------  | || [B.1.1] TEXT_S  || */
/* || | - - [ Group B.1.1.a: `.text` Output Section (`:text` RX) ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   || */
    .text ALIGN(OMNI_LD_PAGE_BYTES) : ALIGN(OMNI_LD_PAGE_BYTES)                                                   /* | || [B.1] SEC_TEXT  || */
    {                                                                                                             /* | || [B.1] TXT_OPN   || */
        _omni_text_start = .;                                                                                     /* | || [B.1] TXT_BEG   || */
        KEEP(*(.text.boot))                                                                                       /* | || [B.1] TXT_BOOT  || */
        *(.text .text.*)                                                                                          /* | || [B.1] TXT_ALL   || */
        _omni_text_end = .;                                                                                       /* | || [B.1] TXT_END   || */
    } :text                                                                                                     /* ==| || [B.1] PHDR_TXT  || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.1] END       || */
/* || +---[ B.2: <Triangle> Read-Only Constant Section (`.rodata` -> `:rodata` FLAGS(4)) | Z=0 RODATA ]--------------+ || [B.2] RODATA    || */
/* || | DOC: WHAT - Places immutable lookup tables, strings, and seals into non-writable, non-executable `:rodata`.  | || [B.2] DOC_WHAT  || */
/* || | DOC: WHY  - Keeps constant vectors hardware-protected against both writes and instruction fetches.           | || [B.2] DOC_WHY   || */
/* || | DOC: HOW  - Starts on a fresh 4 KiB page boundary and exports `_omni_rodata_start`/`_omni_rodata_end`.       | || [B.2] DOC_HOW   || */
/* || | ---[ B.2.1: Page-Aligned `.rodata` Section Mapping ([MIN/REQ]) ]-------------------------------------------  | || [B.2.1] RO_S    || */
/* || | - - [ Group B.2.1.a: `.rodata` Output Section (`:rodata` R) ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   || */
    .rodata ALIGN(OMNI_LD_PAGE_BYTES) : ALIGN(OMNI_LD_PAGE_BYTES)                                                 /* | || [B.2] SEC_RO    || */
    {                                                                                                             /* | || [B.2] RO_OPN    || */
        _omni_rodata_start = .;                                                                                   /* | || [B.2] RO_BEG    || */
        *(.rodata .rodata.*)                                                                                      /* | || [B.2] RO_ALL    || */
        _omni_rodata_end = .;                                                                                     /* | || [B.2] RO_END    || */
    } :rodata                                                                                                   /* ==| || [B.2] PHDR_RO   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.2] END       || */
/* || +---[ B.3: {Circle} Writable `.data`/`.bss` (`:data` FLAGS(6)) & `/DISCARD/` Hygiene | Z=0 DATA_DISCARD ]------+ || [B.3] DATA      || */
/* || | DOC: WHAT - Places initialized `.data` & zero-init `.bss` on `:data` (RW) and strips non-essential clutter.  | || [B.3] DOC_WHAT  || */
/* || | DOC: WHY  - Separates mutable memory from executable pages and keeps bare-metal ELF outputs lean and clean.  | || [B.3] DOC_WHY   || */
/* || | DOC: HOW  - Exports `_omni_data_*`, `_omni_bss_*`, and `_omni_image_end` landmarks + `/DISCARD/` rule.       | || [B.3] DOC_HOW   || */
/* || | ---[ B.3.1: Page-Aligned `.data`, `.bss` (NOLOAD) & `/DISCARD/` ([MIN/REQ]) ]------------------------------  | || [B.3.1] DATA_S  || */
/* || | - - [ Group B.3.1.a: `.data`, `.bss` (`:data` RW) & `/DISCARD/` Hygiene ] - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   || */
    .data ALIGN(OMNI_LD_PAGE_BYTES) : ALIGN(OMNI_LD_PAGE_BYTES)                                                   /* | || [B.3] SEC_DAT   || */
    {                                                                                                             /* | || [B.3] DAT_OPN   || */
        _omni_data_start = .;                                                                                     /* | || [B.3] DAT_BEG   || */
        *(.data .data.*)                                                                                          /* | || [B.3] DAT_ALL   || */
        _omni_data_end = .;                                                                                       /* | || [B.3] DAT_END   || */
    } :data                                                                                                     /* ==| || [B.3] PHDR_DAT  || */
    .bss ALIGN(OMNI_LD_PAGE_BYTES) (NOLOAD) : ALIGN(OMNI_LD_PAGE_BYTES)                                           /* | || [B.3] SEC_BSS   || */
    {                                                                                                             /* | || [B.3] BSS_OPN   || */
        _omni_bss_start = .;                                                                                      /* | || [B.3] BSS_BEG   || */
        *(COMMON)                                                                                                 /* | || [B.3] BSS_CMN   || */
        *(.bss .bss.*)                                                                                            /* | || [B.3] BSS_ALL   || */
        _omni_bss_end = .;                                                                                        /* | || [B.3] BSS_END   || */
    } :data                                                                                                     /* ==| || [B.3] PHDR_BSS  || */
    _omni_image_end = ALIGN(OMNI_LD_PAGE_BYTES);                                                                /* ==| || [B.3] IMG_END   || */
    /DISCARD/ :                                                                                                   /* | || [B.3] DISC_OPN  || */
    {                                                                                                             /* | || [B.3] DSC_BRC   || */
        *(.comment)                                                                                               /* | || [B.3] DSC_CMT   || */
        *(.eh_frame*)                                                                                             /* | || [B.3] DSC_EHF   || */
        *(.note.gnu.build-id)                                                                                     /* | || [B.3] DSC_BID   || */
    }                                                                                                             /* | || [B.3] DSC_END   || */
}                                                                                                               /* ==| || [B.3] BRC_END   || */
/* || +--------------------------------------------------------------------------------------------------------------+ || [B.3] END       || */
/* ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - + || [Z:-1] B.4 WHY  || */
/* ||   : For Everyday Builders: Keeps instructions, constants, and variables in separate 4 KiB rooms with clean     : || [B.4] HUMAN     || */
/* ||   :   boundary markers so the linker can mathematically check that nothing collided.                           : || [B.4] HUMAN+    || */
/* ||   : For Intermediate Developers: Maps `.text` (`:text`), `.rodata` (`:rodata`), and `.data`/`.bss` (`:data`)   : || [B.4] INTERMED  || */
/* ||   :   onto mutually exclusive W^X program headers while stripping `.comment`/`.eh_frame*` via `/DISCARD/`.     : || [B.4] INTERMED+ || */
/* ||   : For Senior Engineers & CPI-SI Agents: Pure link-time topology over Block 2 landmarks exporting exact       : || [B.4] ENGINE    || */
/* ||   :   `_omni_*_start`/`_end` symbols directly into Block 4 `ASSERT(...)` non-overlap and ceiling tripwires.    : || [B.4] ENGINE+   || */
/* ||   : @body_contract class=ld_body.linker | archetype=operational | subsystems=3 | wx_safe=true | zero_heap=true : || [B.4] CONTRACT  || */
/* ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3       : || [B.4] CONTRACT+ || */
/* ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [B.4] FLOOR     || */
/* +===================================================================================================================+===================+ */
