// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 1 Silicon Cells          | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, width ladder, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect silicon-cells brief.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/cells.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.chassis.cells.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 1 Chassis Leaf 2 (Cachelines, SIMD, 9-Line Slabs, Strides & 6T SRAM)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_2                                                           | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe Cacheline/SIMD/Page/Slab/Stride/6T Pins, OMNI_CACHELINE_ALIGNED & 8B/20B Cells PODs     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 1 Leaf 2 Silicon Cells & Alignment Manifold)            | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) cacheline/SIMD/slab/stride/6T classification & quad-state T4 silicon geometry gates         | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | asm_safe_pins | silicon_cells_corridor                                           | || [EXT] FORMAT    ||
// || | @width_ladder  8B..64B SIMD <=> 32B..128B cacheline <=> 288B..1152B 9-line Vault slab                           | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=32B/8B/288B | IDEAL=64B/32B/576B | MAX=128B/64B/1152B (6T=3072, baton 0x04)      | || [EXT] ENVELOPE  ||
// || | @tags          domain:chassis subsystem:cells subsystems:3 class:c_header floor:1 leaf:2                        | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h | out: bedrock/chassis/probe.h, chassis.h, registers/registers.h           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Depends strictly on Floor 0 prelude.h (0xFF); uses OMNI_ALIGNAS for OMNI_CACHELINE_ALIGNED.   | || [M.6] INVAR 2   ||
// || |                3. 9 * {32,64,128} B slabs = {288,576,1152} B = {2,4,8} * 144 B Vault; 6T SRAM = 3072 T/64B.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Colossians 2:19                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "And not holding the Head, from which all the body by joints and bands having nourishment ministered, and   : || [Z:-1] ANCHOR   ||
// ||   :    knit together, increaseth with the increase of God." [C121.110]                                            : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 1 Kings 6:6                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "The nethermost story was five cubits broad, and the middle was six cubits broad, and the third was seven   : || [Z:-1] LIGHT    ||
// ||   :    cubits broad; for on the outside he made offsets in the wall of the house round about," [C36.154]          : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C121.110[00--+]] (Colossians 2:19) | [C36.154[0++-0]] (1 Kings 6:6)                           : || [Z:-1] COORDS   ||
// ||   : @principle     Silicon cells, slabs, and register strides knit together along exact cacheline joints          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7b2a257a213176aaed0a9617:c463c19e443eda2bce840e098eac2ffdde7fd0285f24cde3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures CPU cache lines (32/64/128B), SIMD vectors (8..64B), memory pages, and      : || [M.8] HUMAN     ||
// ||   :     slab multiples so fast data cells never fight across cache boundaries or split vector lanes silently.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 1 Leaf 2 isolating elasticity tiers, cacheline/SIMD/page : || [M.8] ENGINE    ||
// ||   :     axioms, OMNI_CACHELINE_ALIGNED, 9-line Vault/RegBank/6T calculators & 8B/20B Twin-Rail Cells POD cards.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, silicon cell bounds, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Silicon Cells Axioms & PODs     | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 1 Leaf 2 Cells Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 1 Leaf 2 cells leaf. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0 Intake & Extern-C    : Includes bedrock/prelude.h (0xFF) & opens C++ extern "C" under !ASM.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, tiers, pages, cacheline/SIMD rungs, slabs, strides & 6T SRAM.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, discrete-rung clamps, ALIGNED(64) & 8B/20B Cells PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience cells model + verified class=c_header intake posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 1 Leaf 2 once-guard matched at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across staged chassis.h loads while giving clangd a clean document root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CHASSIS_CELLS_H cleanly outside !__ASSEMBLER__ for GAS .S parity.     | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 1 Leaf 2 cachelines, SIMD, 9-line slabs, strides & 8B/20B PODs. */                    // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_CELLS_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_CELLS_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude Intake & Polyglot Extern-C Baton | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 bedrock/prelude.h (0xFF baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 1 Leaf 2 -> Floor 0 prelude.h) while keeping GAS .S pure.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes prelude.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & 0xFF prelude seal.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Tier, Page, Cacheline, SIMD, Slab, Stride & 6T Axioms | Z=0 AXIOMS ]-------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, tiers 0..2/0xFF, 4K/2M pages, 32/64/128B lines, 8..64B SIMD, slabs, strides & 6T SRAM. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees hardware alignment & Vault resonance math with zero bare literals or ASM drift.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe scalar axioms & rung predicates; O.3.2 mirrors enums + fault-probe sentinels.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Tier, Page, Cacheline, SIMD, Slab, Stride & Baton Pins ]-------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 1 Leaf 2 Cells ABI interface revision pin (Rev 5). */                                     // | || [O.3.1] DOC_CRV ||
#define OMNI_CELLS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] C_REV=5   ||
#ifndef OMNI_CHASSIS_INTERFACE_REV                                                                                   // | || [O.3.1] IRV_IF  ||
/** @brief Track 0 Floor 1 silicon chassis interface revision clamped strictly to Rev 5. */                          // | || [O.3.1] DOC_IRV ||
#define OMNI_CHASSIS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] CHAS_REV5 ||
#endif /* OMNI_CHASSIS_INTERFACE_REV */                                                                              // | || [O.3.1] IRV_END ||
#if (OMNI_CHASSIS_INTERFACE_REV != OMNI_CELLS_INTERFACE_REV)                                                         // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_CHASSIS_INTERFACE_REV diverged from Rev 5 cells pin"                                                // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Elasticity floor tier (min: -1 lens / headless low-spec baseline, 0). */                                  // | || [O.3.1] DOC_T0  ||
#define OMNI_TIER_MIN OMNI_U_CONST(0)                                                                                // | || [PIN] TIER_MIN  ||
/** @brief Elasticity balanced workstation tier (ideal: 0 lens / standard flow, 1). */                               // | || [O.3.1] DOC_T1  ||
#define OMNI_TIER_IDEAL OMNI_U_CONST(1)                                                                              // | || [PIN] TIER_IDE  ||
/** @brief Elasticity full-chassis performance tier (max: +1 lens / ceiling, 2). */                                  // | || [O.3.1] DOC_T2  ||
#define OMNI_TIER_MAX OMNI_U_CONST(2)                                                                                // | || [PIN] TIER_MAX  ||
/** @brief Invalid silicon-cell trap sentinel (NULL lens matching FaithNet 0xFF). */                                 // | || [O.3.1] DOC_TNF ||
#define OMNI_TIER_NULL OMNI_U_CONST(0xFF)                                                                            // | || [PIN] TIER_NULL ||
/** @brief Universal 512-byte logical survival, floppy, MBR & block-device sector span. */                           // | || [O.3.1] DOC_SEC ||
#define OMNI_SECTOR_SIZE_BYTES OMNI_U_CONST(512)                                                                     // | || [PIN] SECT_512  ||
/** @brief Number of 512-byte survival sectors contained inside one 4 KiB page (8). */                               // | || [O.3.1] DOC_SP4 ||
#define OMNI_CELL_SECTORS_PER_4K OMNI_U_CONST(8)                                                                     // | || [PIN] SECT_8    ||
/** @brief Standard hardware MMU virtual memory 4 KiB page size (4096 B). */                                         // | || [O.3.1] DOC_P4K ||
#define OMNI_PAGE_SIZE_BYTES OMNI_U_CONST(4096)                                                                      // | || [PIN] PAGE_4K   ||
/** @brief Standard x86_64/ARM64 2 MiB huge-page physical span (2097152 B). */                                       // | || [O.3.1] DOC_P2M ||
#define OMNI_PAGE_HUGE_BYTES OMNI_U_CONST(2097152)                                                                   // | || [PIN] PAGE_2M   ||
/** @brief Number of 4 KiB pages contained inside one 2 MiB huge page (512). */                                      // | || [O.3.1] DOC_PMX ||
#define OMNI_PAGE_HUGE_MULTIPLIER OMNI_U_CONST(512)                                                                  // | || [PIN] PAGE_512  ||
/** @brief Canonical 4 KiB base page granule alias (4096 B). */                                                      // | || [O.3.1] DOC_G4K ||
#define OMNI_CELL_PAGE_4K OMNI_PAGE_SIZE_BYTES                                                                       // | || [PIN] GRAN_4K   ||
/** @brief ARM64 Apple Silicon 16 KiB base page granule (16384 B). */                                                // | || [O.3.1] DOC_G16 ||
#define OMNI_CELL_PAGE_16K OMNI_U_CONST(16384)                                                                       // | || [PIN] GRAN_16K  ||
/** @brief ARM64 server/HPC 64 KiB base page granule (65536 B). */                                                   // | || [O.3.1] DOC_G64 ||
#define OMNI_CELL_PAGE_64K OMNI_U_CONST(65536)                                                                       // | || [PIN] GRAN_64K  ||
/** @brief Canonical 2 MiB huge-page granule alias (2097152 B). */                                                   // | || [O.3.1] DOC_G2M ||
#define OMNI_CELL_HUGEPAGE_2M OMNI_PAGE_HUGE_BYTES                                                                   // | || [PIN] GRAN_2M   ||
/** @brief Canonical 1 GiB huge-page granule (1073741824 B). */                                                      // | || [O.3.1] DOC_G1G ||
#define OMNI_CELL_HUGEPAGE_1G OMNI_U_CONST(1073741824)                                                               // | || [PIN] GRAN_1G   ||
/** @brief Minimum supported silicon L1/L2 cache line width (-1 lens: 32 B). */                                      // | || [O.3.1] DOC_C32 ||
#define OMNI_CACHELINE_BYTES_MIN OMNI_U_CONST(32)                                                                    // | || [PIN] CL_32B    ||
/** @brief Ideal universal workstation/server L1/L2 cache line width (0 lens: 64 B). */                              // | || [O.3.1] DOC_C64 ||
#define OMNI_CACHELINE_BYTES OMNI_U_CONST(64)                                                                        // | || [PIN] CL_64B    ||
/** @brief Maximum wide spatial cache line width (+1 lens / Apple M-series: 128 B). */                               // | || [O.3.1] DOC_128 ||
#define OMNI_CACHELINE_BYTES_MAX OMNI_U_CONST(128)                                                                   // | || [PIN] CL_128B   ||
/** @brief Internal helper matching lower discrete cacheline rungs {32, 64}. */                                      // | || [O.3.1] DOC_CLL ||
#define OMNI_CL_LO(b) (((b) == OMNI_CACHELINE_BYTES_MIN) || ((b) == OMNI_CACHELINE_BYTES))                           // | || [PIN] CL_LO     ||
/** @brief Compile-time predicate matching canonical Floor 1 cacheline rungs {32, 64, 128}. */                       // | || [O.3.1] DOC_CLR ||
#define OMNI_CELLS_IS_CACHELINE_RUNG(b) (OMNI_CL_LO(b) || ((b) == OMNI_CACHELINE_BYTES_MAX))                         // | || [PIN] CL_RUNG   ||
/** @brief Minimum 64-bit scalar/MMX vector register width (8 B). */                                                 // | || [O.3.1] DOC_S8  ||
#define OMNI_SIMD_BYTES_MIN OMNI_U_CONST(8)                                                                          // | || [PIN] SIMD_8B   ||
/** @brief Baseline 128-bit SSE2/NEON/RVV-128 SIMD width (16 B). */                                                  // | || [O.3.1] DOC_S16 ||
#define OMNI_SIMD_BYTES_BASE OMNI_U_CONST(16)                                                                        // | || [PIN] SIMD_16B  ||
/** @brief Ideal 256-bit AVX2 workstation SIMD width matching i5-13420H (32 B). */                                   // | || [O.3.1] DOC_S32 ||
#define OMNI_SIMD_BYTES_IDEAL OMNI_U_CONST(32)                                                                       // | || [PIN] SIMD_32B  ||
/** @brief Maximum 512-bit AVX-512 cache-line-wide SIMD ceiling (64 B). */                                           // | || [O.3.1] DOC_S64 ||
#define OMNI_SIMD_BYTES_MAX OMNI_U_CONST(64)                                                                         // | || [PIN] SIMD_64B  ||
/** @brief Internal helper matching lower discrete SIMD rungs {8, 16}. */                                            // | || [O.3.1] DOC_SML ||
#define OMNI_CELLS_IS_SM_LO(b) (((b) == OMNI_SIMD_BYTES_MIN) || ((b) == OMNI_SIMD_BYTES_BASE))                       // | || [PIN] SM_LO     ||
/** @brief Internal helper matching upper discrete SIMD rungs {32, 64}. */                                           // | || [O.3.1] DOC_SMH ||
#define OMNI_CELLS_IS_SM_HI(b) (((b) == OMNI_SIMD_BYTES_IDEAL) || ((b) == OMNI_SIMD_BYTES_MAX))                      // | || [PIN] SM_HI     ||
/** @brief Compile-time predicate matching canonical Floor 1 SIMD rungs {8, 16, 32, 64}. */                          // | || [O.3.1] DOC_SMR ||
#define OMNI_CELLS_IS_SIMD_RUNG(b) (OMNI_CELLS_IS_SM_LO(b) || OMNI_CELLS_IS_SM_HI(b))                                // | || [PIN] SM_RUNG   ||
#if defined(__AVX512F__)                                                                                             // | || [O.3.1] IF_A512 ||
/** @brief Compile-time active compiler SIMD vector width (64 B AVX-512). */                                         // | || [O.3.1] DOC_A64 ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_MAX                                                                   // | || [PIN] SIMD_A64  ||
#elif defined(__AVX2__)                                                                                              // | || [O.3.1] IF_AVX2 ||
/** @brief Compile-time active compiler SIMD vector width (32 B AVX2). */                                            // | || [O.3.1] DOC_A32 ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_IDEAL                                                                 // | || [PIN] SIMD_A32  ||
#elif defined(__SSE2__) || defined(__ARM_NEON) || defined(__aarch64__)                                               // | || [O.3.1] IF_S16  ||
/** @brief Compile-time active compiler SIMD vector width (16 B SSE2/NEON). */                                       // | || [O.3.1] DOC_A16 ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_BASE                                                                  // | || [PIN] SIMD_A16  ||
#else                                                                                                                // | || [O.3.1] EL_SIMD ||
/** @brief Compile-time active compiler SIMD vector width (8 B scalar baseline). */                                  // | || [O.3.1] DOC_A8  ||
#define OMNI_SIMD_BYTES_ACTIVE OMNI_SIMD_BYTES_MIN                                                                   // | || [PIN] SIMD_A8   ||
#endif                                                                                                               // | || [O.3.1] END_SMD ||
/** @brief Standalone Leaf 2 Option A Vault record width pin (143 + 1 LF = 144 B). */                                // | || [O.3.1] DOC_VRB ||
#define OMNI_CELLS_VAULT_RECORD_BYTES OMNI_U_CONST(144)                                                              // | || [PIN] VREC_144  ||
/** @brief Universal 9-cache-line Vault resonance factor linking 32/64/128 B to 144 B. */                            // | || [O.3.1] DOC_CL9 ||
#define OMNI_VAULT_SLAB_CACHELINES OMNI_U_CONST(9)                                                                   // | || [PIN] SLAB_CL9  ||
/** @brief Minimum Vault slab record count at 32 B cache line (2 * 144 = 288 B). */                                  // | || [O.3.1] DOC_SR2 ||
#define OMNI_VAULT_SLAB_RECORDS_MIN OMNI_U_CONST(2)                                                                  // | || [PIN] SLAB_R2   ||
/** @brief Ideal Vault slab record count at 64 B cache line (4 * 144 = 576 B). */                                    // | || [O.3.1] DOC_SR4 ||
#define OMNI_VAULT_SLAB_RECORDS_IDEAL OMNI_U_CONST(4)                                                                // | || [PIN] SLAB_R4   ||
/** @brief Maximum Vault slab record count at 128 B cache line (8 * 144 = 1152 B). */                                // | || [O.3.1] DOC_SR8 ||
#define OMNI_VAULT_SLAB_RECORDS_MAX OMNI_U_CONST(8)                                                                  // | || [PIN] SLAB_R8   ||
/** @brief Minimum aligned Vault slab byte span (9 * 32 = 288 B = 2 * 144 B). */                                     // | || [O.3.1] DOC_SB2 ||
#define OMNI_VAULT_SLAB_BYTES_MIN OMNI_U_CONST(288)                                                                  // | || [PIN] SLAB_288  ||
/** @brief Ideal aligned Vault slab byte span (9 * 64 = 576 B = 4 * 144 B). */                                       // | || [O.3.1] DOC_SB4 ||
#define OMNI_VAULT_SLAB_BYTES_IDEAL OMNI_U_CONST(576)                                                                // | || [PIN] SLAB_576  ||
/** @brief Maximum aligned Vault slab byte span (9 * 128 = 1152 B = 8 * 144 B). */                                   // | || [O.3.1] DOC_SB8 ||
#define OMNI_VAULT_SLAB_BYTES_MAX OMNI_U_CONST(1152)                                                                 // | || [PIN] SLAB_1152 ||
/** @brief Raw physical byte span of one 27-slot RegBank (26 * 8 B = 208 B). */                                      // | || [O.3.1] DOC_RBR ||
#define OMNI_REGBANK_RAW_BYTES OMNI_U_CONST(208)                                                                     // | || [PIN] RB_RAW208 ||
/** @brief Minimum 32 B cache line count containing one 208 B RegBank (7 * 32 = 224 B). */                           // | || [O.3.1] DOC_RC7 ||
#define OMNI_REGBANK_CACHELINES_MIN OMNI_U_CONST(7)                                                                  // | || [PIN] RB_CL7    ||
/** @brief Cache-line-aligned RegBank stride in bytes at 32 B lines (7 * 32 = 224 B). */                             // | || [O.3.1] DOC_RS2 ||
#define OMNI_REGBANK_STRIDE_BYTES_MIN OMNI_U_CONST(224)                                                              // | || [PIN] RB_224    ||
/** @brief Ideal 64 B cache line count containing one 208 B RegBank (4 * 64 = 256 B). */                             // | || [O.3.1] DOC_RC4 ||
#define OMNI_REGBANK_CACHELINES_IDEAL OMNI_U_CONST(4)                                                                // | || [PIN] RB_CL4    ||
/** @brief Maximum 128 B cache line count containing one 208 B RegBank (2 * 128 = 256 B). */                         // | || [O.3.1] DOC_RC2 ||
#define OMNI_REGBANK_CACHELINES_MAX OMNI_U_CONST(2)                                                                  // | || [PIN] RB_CL2    ||
/** @brief Cache-line-aligned RegBank stride in bytes at 64/128 B lines (256 B). */                                  // | || [O.3.1] DOC_RS6 ||
#define OMNI_REGBANK_STRIDE_BYTES OMNI_U_CONST(256)                                                                  // | || [PIN] RB_256    ||
/** @brief Physical 6-transistor CMOS SRAM cell count per bit (3072 T per 64 B line). */                             // | || [O.3.1] DOC_6TB ||
#define OMNI_SRAM_6T_TRANSISTORS_PER_BIT OMNI_U_CONST(6)                                                             // | || [PIN] SRAM_6T   ||
/** @brief Static 6T SRAM transistors per 8-bit cacheline byte (6 * 8 = 48 T/B). */                                  // | || [O.3.1] DOC_6BY ||
#define OMNI_SRAM_6T_PER_BYTE (OMNI_SRAM_6T_TRANSISTORS_PER_BIT * OMNI_U_CONST(8))                                   // | || [PIN] SRAM_48   ||
/** @brief Static 6T SRAM transistors per 32 B rescue cache line (48 * 32 = 1536 T). */                              // | || [O.3.1] DOC_6MN ||
#define OMNI_SRAM_6T_PER_MIN_LINE (OMNI_SRAM_6T_PER_BYTE * OMNI_CACHELINE_BYTES_MIN)                                 // | || [PIN] SRAM_1536 ||
/** @brief Static baseline 6T SRAM transistors per 64 B workstation cache line (3072 T). */                          // | || [O.3.1] DOC_6WK ||
#define OMNI_SRAM_6T_PER_WORKSTATION_LINE (OMNI_SRAM_6T_PER_BYTE * OMNI_CACHELINE_BYTES)                             // | || [PIN] SRAM_3072 ||
/** @brief Static 6T SRAM transistors per 128 B wide cache line (48 * 128 = 6144 T). */                              // | || [O.3.1] DOC_6MX ||
#define OMNI_SRAM_6T_PER_MAX_LINE (OMNI_SRAM_6T_PER_BYTE * OMNI_CACHELINE_BYTES_MAX)                                 // | || [PIN] SRAM_6144 ||
/** @brief Exact stack-only byte footprint of omnicode_cells_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_CELLS_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_cells_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_CELLS_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 1 Leaf 2 baton bit (0x04 = Silicon Cells & Alignment). */                                 // | || [O.3.1] DOC_BTN ||
#define OMNI_CELLS_BATON_BIT OMNI_U_CONST(4)                                                                         // | || [PIN] BATON_04  ||
/** @brief Required upstream Floor 0 prelude.h frontier mask beneath Floor 1 (0xFF = 255). */                        // | || [O.3.1] DOC_UPM ||
#define OMNI_CELLS_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(255)                                                           // | || [PIN] UP_0XFF   ||
// || | ---[ O.3.2: Hoverable Cells Axiom Enum Mirrors & Fault-Probe Sentinels ]--------------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 silicon-cell pins, slabs, strides & batons. */                         // | || [O.3.2] DOC_AXE ||
enum omnicode_chassis_cells_axioms {                                                                                 // | || [O.3.2] AX_OPEN ||
  OMNI_CELLS_AXIOM_REV = 5,         /**< Immutable Floor 1 Leaf 2 Cells ABI rev (Rev 5). */                          // | || [O.3.2] AX_REV  ||
  OMNI_CELLS_AXIOM_TIER_MAX = 2,    /**< Inclusive max silicon elasticity tier (2). */                               // | || [O.3.2] AX_TMX  ||
  OMNI_CELLS_AXIOM_TIER_NULL = 255, /**< Invalid silicon-cell trap sentinel (0xFF). */                               // | || [O.3.2] AX_TNL  ||
  OMNI_CELLS_AXIOM_CL_MIN = 32,     /**< Minimum L1/L2 cacheline rung (32 B). */                                     // | || [O.3.2] AX_CL32 ||
  OMNI_CELLS_AXIOM_CL_IDEAL = 64,   /**< Ideal workstation L1/L2 cacheline rung (64 B). */                           // | || [O.3.2] AX_CL64 ||
  OMNI_CELLS_AXIOM_CL_MAX = 128,    /**< Wide spatial L1/L2 cacheline rung (128 B). */                               // | || [O.3.2] AX_C128 ||
  OMNI_CELLS_AXIOM_SIMD_MIN = 8,    /**< Minimum scalar/MMX SIMD width (8 B). */                                     // | || [O.3.2] AX_SM8  ||
  OMNI_CELLS_AXIOM_SIMD_IDEAL = 32, /**< Ideal AVX2 workstation SIMD width (32 B). */                                // | || [O.3.2] AX_SM32 ||
  OMNI_CELLS_AXIOM_SIMD_MAX = 64,   /**< Maximum AVX-512 SIMD width (64 B). */                                       // | || [O.3.2] AX_SM64 ||
  OMNI_CELLS_AXIOM_SLAB_IDEAL = 576,/**< Ideal 9-line Vault slab span (4 * 144 = 576 B). */                          // | || [O.3.2] AX_S576 ||
  OMNI_CELLS_AXIOM_RB_MIN = 224,    /**< Minimum 32B RegBank stride (7 * 32 = 224 B). */                             // | || [O.3.2] AX_R224 ||
  OMNI_CELLS_AXIOM_RB_IDEAL = 256,  /**< Ideal 64/128B RegBank stride (256 B). */                                    // | || [O.3.2] AX_R256 ||
  OMNI_CELLS_AXIOM_SRAM_6T = 3072,  /**< Workstation 6T SRAM transistors/64B line (3072). */                         // | || [O.3.2] AX_6T   ||
  OMNI_CELLS_AXIOM_CFG_B = 8,       /**< Stack-only 8B omnicode_cells_cfg_t footprint. */                            // | || [O.3.2] AX_CFG  ||
  OMNI_CELLS_AXIOM_FC_B = 20,       /**< Stack-only 20B omnicode_cells_flight_card_t size. */                        // | || [O.3.2] AX_FC   ||
  OMNI_CELLS_AXIOM_BATON = 4        /**< Canonical Floor 1 Leaf 2 baton bit (0x04). */                               // | || [O.3.2] AX_BTN  ||
};                                                                                                                 // ==| || [O.3.2] AX_END  ||
/** @brief Ontological void sentinel for corrupted 32-bit revision tags (0xFFFFFFFFU). */                            // | || [O.3.2] DOC_VRV ||
#define OMNI_CELLS_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                               // | || [PIN] VOID_32   ||
/** @brief Ontological void sentinel for corrupted 16-bit cacheline widths (0xFFFFU). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_CELLS_VOID_U16 ((uint16_t)0xFFFFU)                                                                      // | || [PIN] VOID_16   ||
/** @brief Ontological void sentinel for corrupted 8-bit SIMD or tier fields (0xFFU). */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_CELLS_VOID_U8 ((uint8_t)0xFFU)                                                                          // | || [PIN] VOID_8    ||
/** @brief Canonical stale revision probe constant (Rev 4 != Rev 5) for fault-inversion tests. */                    // | || [O.3.2] DOC_SR4 ||
#define OMNI_CELLS_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Sub-minimum non-rung cacheline probe constant (16 B < 32 B) for fault tests. */                           // | || [O.3.2] DOC_C16 ||
#define OMNI_CELLS_BAD_CL16 ((uint16_t)OMNI_U_CONST(16))                                                             // | || [PIN] BAD_CL16  ||
/** @brief Non-canonical page granule probe constant (8192 B not in {4K,16K,64K,2M,1G}). */                          // | || [O.3.2] DOC_P8K ||
#define OMNI_CELLS_BAD_PG8K ((uint64_t)OMNI_U_CONST(8192))                                                           // | || [PIN] BAD_PG8K  ||
/** @brief Off-by-one above single 512 B sector probe constant (513 B -> 2 sectors). */                              // | || [O.3.2] DOC_513 ||
#define OMNI_CELLS_PROBE_513 ((uint64_t)OMNI_U_CONST(513))                                                           // | || [PIN] PRB_513   ||
/** @brief Canonical count of discrete cacheline elasticity tiers (3: MIN/IDEAL/MAX). */                             // | || [O.3.2] DOC_TSL ||
#define OMNI_CELLS_TIER_SLOTS OMNI_U_CONST(3)                                                                        // | || [PIN] TIERS_3   ||
/** @brief Expected ceiling sector count for 513 B probe (2 sectors). */                                             // | || [O.3.2] DOC_SC2 ||
#define OMNI_CELLS_EXPECT_2_SECTORS ((uint64_t)OMNI_U_CONST(2))                                                      // | || [PIN] EXP_SC2   ||
/** @brief Off-by-one below-32B cacheline edge probe constant (31 B). */                                             // | || [O.3.2] DOC_C31 ||
#define OMNI_CELLS_BAD_CL31 ((uint16_t)OMNI_U_CONST(31))                                                             // | || [PIN] BAD_CL31  ||
/** @brief Off-by-one above-32B cacheline edge probe constant (33 B). */                                             // | || [O.3.2] DOC_C33 ||
#define OMNI_CELLS_BAD_CL33 ((uint16_t)OMNI_U_CONST(33))                                                             // | || [PIN] BAD_CL33  ||
/** @brief Canonical non-pow2 cacheline trap probe constant (48 B) matching Track 0 tests. */                        // | || [O.3.2] DOC_C48 ||
#define OMNI_CELLS_BAD_CL48 ((uint16_t)OMNI_U_CONST(48))                                                             // | || [PIN] BAD_CL48  ||
/** @brief Off-by-one below-64B cacheline edge probe constant (63 B). */                                             // | || [O.3.2] DOC_C63 ||
#define OMNI_CELLS_BAD_CL63 ((uint16_t)OMNI_U_CONST(63))                                                             // | || [PIN] BAD_CL63  ||
/** @brief Off-by-one above-64B cacheline edge probe constant (65 B). */                                             // | || [O.3.2] DOC_C65 ||
#define OMNI_CELLS_BAD_CL65 ((uint16_t)OMNI_U_CONST(65))                                                             // | || [PIN] BAD_CL65  ||
/** @brief Canonical non-pow2 cacheline trap probe constant (96 B) matching Track 0 tests. */                        // | || [O.3.2] DOC_C96 ||
#define OMNI_CELLS_BAD_CL96 ((uint16_t)OMNI_U_CONST(96))                                                             // | || [PIN] BAD_CL96  ||
/** @brief Off-by-one below-128B cacheline edge probe constant (127 B). */                                           // | || [O.3.2] DOC_127 ||
#define OMNI_CELLS_BAD_CL127 ((uint16_t)OMNI_U_CONST(127))                                                           // | || [PIN] BAD_CL127 ||
/** @brief Off-by-one above-128B cacheline edge probe constant (129 B). */                                           // | || [O.3.2] DOC_129 ||
#define OMNI_CELLS_BAD_CL129 ((uint16_t)OMNI_U_CONST(129))                                                           // | || [PIN] BAD_CL129 ||
/** @brief Over-ceiling cacheline probe constant (256 B > 128 B) matching Track 0 tests. */                          // | || [O.3.2] DOC_256 ||
#define OMNI_CELLS_BAD_CL256 ((uint16_t)OMNI_U_CONST(256))                                                           // | || [PIN] BAD_CL256 ||
/** @brief Sub-minimum SIMD width probe constant (4 B < 8 B) for fault tests. */                                     // | || [O.3.2] DOC_S4  ||
#define OMNI_CELLS_BAD_SIMD4 ((uint8_t)OMNI_U_CONST(4))                                                              // | || [PIN] BAD_SM4   ||
/** @brief Off-by-one below-8B SIMD edge probe constant (7 B). */                                                    // | || [O.3.2] DOC_S7  ||
#define OMNI_CELLS_BAD_SIMD7 ((uint8_t)OMNI_U_CONST(7))                                                              // | || [PIN] BAD_SM7   ||
/** @brief Off-by-one above-8B SIMD edge probe constant (9 B). */                                                    // | || [O.3.2] DOC_S9  ||
#define OMNI_CELLS_BAD_SIMD9 ((uint8_t)OMNI_U_CONST(9))                                                              // | || [PIN] BAD_SM9   ||
/** @brief Off-by-one below-16B SIMD edge probe constant (15 B). */                                                  // | || [O.3.2] DOC_S15 ||
#define OMNI_CELLS_BAD_SIMD15 ((uint8_t)OMNI_U_CONST(15))                                                            // | || [PIN] BAD_SM15  ||
/** @brief Off-by-one above-16B SIMD edge probe constant (17 B). */                                                  // | || [O.3.2] DOC_S17 ||
#define OMNI_CELLS_BAD_SIMD17 ((uint8_t)OMNI_U_CONST(17))                                                            // | || [PIN] BAD_SM17  ||
/** @brief Canonical non-pow2 SIMD trap probe constant (24 B) matching Track 0 tests. */                             // | || [O.3.2] DOC_S24 ||
#define OMNI_CELLS_BAD_SIMD24 ((uint8_t)OMNI_U_CONST(24))                                                            // | || [PIN] BAD_SM24  ||
/** @brief Off-by-one below-32B SIMD edge probe constant (31 B). */                                                  // | || [O.3.2] DOC_S31 ||
#define OMNI_CELLS_BAD_SIMD31 ((uint8_t)OMNI_U_CONST(31))                                                            // | || [PIN] BAD_SM31  ||
/** @brief Off-by-one above-32B SIMD edge probe constant (33 B). */                                                  // | || [O.3.2] DOC_S33 ||
#define OMNI_CELLS_BAD_SIMD33 ((uint8_t)OMNI_U_CONST(33))                                                            // | || [PIN] BAD_SM33  ||
/** @brief Mid-corridor non-pow2 SIMD probe constant (48 B). */                                                      // | || [O.3.2] DOC_S48 ||
#define OMNI_CELLS_BAD_SIMD48 ((uint8_t)OMNI_U_CONST(48))                                                            // | || [PIN] BAD_SM48  ||
/** @brief Off-by-one below-64B SIMD edge probe constant (63 B). */                                                  // | || [O.3.2] DOC_S63 ||
#define OMNI_CELLS_BAD_SIMD63 ((uint8_t)OMNI_U_CONST(63))                                                            // | || [PIN] BAD_SM63  ||
/** @brief Off-by-one above-64B SIMD edge probe constant (65 B). */                                                  // | || [O.3.2] DOC_S65 ||
#define OMNI_CELLS_BAD_SIMD65 ((uint8_t)OMNI_U_CONST(65))                                                            // | || [PIN] BAD_SM65  ||
/** @brief Over-ceiling SIMD probe constant (128 B > 64 B) matching Track 0 tests. */                                // | || [O.3.2] DOC_128S||
#define OMNI_CELLS_BAD_SIMD128 ((uint8_t)OMNI_U_CONST(128))                                                          // | || [PIN] BAD_SM128 ||
/** @brief Canonical out-of-corridor elasticity tier probe constant (3 > OMNI_TIER_MAX). */                          // | || [O.3.2] DOC_BT3 ||
#define OMNI_CELLS_BAD_TIER3 ((uint8_t)OMNI_U_CONST(3))                                                              // | || [PIN] BAD_TR3   ||
/** @brief Canonical high invalid elasticity tier probe constant (99 > 2, != 0xFF). */                               // | || [O.3.2] DOC_B99 ||
#define OMNI_CELLS_BAD_TIER99 ((uint8_t)OMNI_U_CONST(99))                                                            // | || [PIN] BAD_TR99  ||
/** @brief Exact log2 shift exponents matching {8,16,32,64}B SIMD & {32,64,128}B cachelines. */                      // | || [O.3.2] DOC_SHF ||
enum omnicode_cells_shift_axioms {                                                                                   // | || [O.3.2] SHF_EN  ||
  OMNI_CELLS_SHIFT_SIMD8 = 3,   /**< Trailing zero count for 8B rescue SIMD (ctz32(8) == 3). */                      // | || [O.3.2] SH_S8   ||
  OMNI_CELLS_SHIFT_SIMD16 = 4,  /**< Trailing zero count for 16B base SIMD (ctz32(16) == 4). */                      // | || [O.3.2] SH_S16  ||
  OMNI_CELLS_SHIFT_CL32 = 5,    /**< Trailing zero count for 32B CL / SIMD (ctz32(32) == 5). */                      // | || [O.3.2] SH_C32  ||
  OMNI_CELLS_SHIFT_CL64 = 6,    /**< Trailing zero count for 64B CL / SIMD (ctz32(64) == 6). */                      // | || [O.3.2] SH_C64  ||
  OMNI_CELLS_SHIFT_CL128 = 7    /**< Trailing zero count for 128B wide CL (ctz32(128) == 7). */                      // | || [O.3.2] SH_C128 ||
};                                                                                                                   // | || [O.3.2] SHF_END ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Silicon-Cell Policy Clamps & 8B/20B Cells POD Ontology | Z=0 FALLBACK ]-------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps cacheline/SIMD/tier valves, exports ALIGNED(64) & defines 8B/20B Cells PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors {32,64,128}B lines, {8..64}B SIMD & tiers [0..2] before Block 3 classifiers & T4 gates run. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps discrete rungs & exports ALIGNED; O.4.3 binds Twin-Rail & PODs.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Cells Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CELLS_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CELLS_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CELLS_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BG  ||
/** @brief Shared bedrock generated-config latch mirrored from OMNI_CELLS_HAS_GEN_CONFIG. */                         // | || [O.4.1] DOC_BG  ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CELLS_HAS_GEN_CONFIG                                                        // | || [O.4.1] SET_BG  ||
#endif                                                                                                               // | || [O.4.1] END_BG  ||
#if (OMNI_CELLS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_CELLS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_CHASSIS_IDEAL_CACHELINE)                                                                          // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or IDEAL_CACHELINE override applied. */                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_CELLS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CHASSIS_IDEAL_SIMD) || defined(OMNI_CHASSIS_ELASTIC_TIER)                                         // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when IDEAL_SIMD or ELASTIC_TIER override applied. */                           // | || [O.4.1] DOC_IN2 ||
#define OMNI_CELLS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 silicon-cell defaults apply. */                        // | || [O.4.1] DOC_IN0 ||
#define OMNI_CELLS_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Silicon-Cell Policy Valves, Discrete-Rung Clamps & Alignment ]------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CHASSIS_IDEAL_CACHELINE                                                                                 // | || [O.4.2] IF_ICL  ||
/** @brief Overridable ideal hardware cacheline width (64 B default; must sit in {32, 64, 128}). */                  // | || [O.4.2] DOC_ICL ||
#define OMNI_CHASSIS_IDEAL_CACHELINE OMNI_CACHELINE_BYTES                                                            // | || [DFLT] CL=64B   ||
#endif /* OMNI_CHASSIS_IDEAL_CACHELINE */                                                                            // | || [O.4.2] END_ICL ||
#ifndef OMNI_CHASSIS_IDEAL_SIMD                                                                                      // | || [O.4.2] IF_ISM  ||
/** @brief Overridable ideal workstation SIMD vector width (32 B default; in {8, 16, 32, 64}). */                    // | || [O.4.2] DOC_ISM ||
#define OMNI_CHASSIS_IDEAL_SIMD OMNI_SIMD_BYTES_IDEAL                                                                // | || [DFLT] SM=32B   ||
#endif /* OMNI_CHASSIS_IDEAL_SIMD */                                                                                 // | || [O.4.2] END_ISM ||
#ifndef OMNI_CHASSIS_ELASTIC_TIER                                                                                    // | || [O.4.2] IF_ET   ||
#if (OMNI_CHASSIS_IDEAL_CACHELINE == OMNI_CACHELINE_BYTES_MIN)                                                       // | || [O.4.2] ET_CL32 ||
/** @brief Overridable elasticity tier defaulted to MIN (0) on 32 B cacheline builds. */                             // | || [O.4.2] DOC_ET0 ||
#define OMNI_CHASSIS_ELASTIC_TIER OMNI_TIER_MIN                                                                      // | || [DFLT] TIER=0A  ||
#elif (OMNI_CHASSIS_IDEAL_SIMD <= OMNI_SIMD_BYTES_BASE)                                                              // | || [O.4.2] ET_SM16 ||
/** @brief Overridable elasticity tier defaulted to MIN (0) on <=16 B SIMD builds. */                                // | || [O.4.2] DOC_ET1 ||
#define OMNI_CHASSIS_ELASTIC_TIER OMNI_TIER_MIN                                                                      // | || [DFLT] TIER=0B  ||
#else                                                                                                                // | || [O.4.2] ET_EL   ||
/** @brief Overridable host elasticity tier default (0=MIN rescue, 1=IDEAL workstation, 2=MAX). */                   // | || [O.4.2] DOC_ET2 ||
#define OMNI_CHASSIS_ELASTIC_TIER OMNI_TIER_IDEAL                                                                    // | || [DFLT] TIER=1   ||
#endif                                                                                                               // | || [O.4.2] END_ETC ||
#endif /* OMNI_CHASSIS_ELASTIC_TIER */                                                                               // | || [O.4.2] END_ET  ||
#if !OMNI_CELLS_IS_CACHELINE_RUNG(OMNI_CHASSIS_IDEAL_CACHELINE)                                                      // | || [O.4.2] CLM_CL  ||
#error "O.4 OMNI_CHASSIS_IDEAL_CACHELINE must sit on {32, 64, 128} B rung"                                           // | || [O.4.2] ERR_CL  ||
#endif                                                                                                               // | || [O.4.2] END_CCL ||
#if !OMNI_CELLS_IS_SIMD_RUNG(OMNI_CHASSIS_IDEAL_SIMD)                                                                // | || [O.4.2] CLM_SM1 ||
#error "O.4 OMNI_CHASSIS_IDEAL_SIMD must sit on {8, 16, 32, 64} B rung"                                              // | || [O.4.2] ERR_SM1 ||
#elif (OMNI_CHASSIS_IDEAL_SIMD > OMNI_CHASSIS_IDEAL_CACHELINE)                                                       // | || [O.4.2] CLM_SM2 ||
#error "O.4 OMNI_CHASSIS_IDEAL_SIMD cannot exceed OMNI_CHASSIS_IDEAL_CACHELINE"                                      // | || [O.4.2] ERR_SM2 ||
#endif                                                                                                               // | || [O.4.2] END_CSM ||
#if (OMNI_CHASSIS_ELASTIC_TIER > OMNI_TIER_MAX)                                                                      // | || [O.4.2] CLM_ET1 ||
#error "O.4 OMNI_CHASSIS_ELASTIC_TIER exceeded OMNI_TIER_MAX (2)"                                                    // | || [O.4.2] ERR_ET1 ||
#elif (OMNI_CHASSIS_ELASTIC_TIER > OMNI_TIER_MIN) && (OMNI_CHASSIS_IDEAL_CACHELINE == 32)                            // | || [O.4.2] CLM_ET2 ||
#error "O.4 OMNI_CHASSIS_ELASTIC_TIER > MIN invalid on 32B cacheline"                                                // | || [O.4.2] ERR_ET2 ||
#elif (OMNI_CHASSIS_ELASTIC_TIER > OMNI_TIER_MIN) && (OMNI_CHASSIS_IDEAL_SIMD <= 16)                                 // | || [O.4.2] CLM_ET3 ||
#error "O.4 OMNI_CHASSIS_ELASTIC_TIER > MIN invalid on <=16B SIMD"                                                   // | || [O.4.2] ERR_ET3 ||
#elif (OMNI_CHASSIS_ELASTIC_TIER == OMNI_TIER_MAX) && (OMNI_CHASSIS_IDEAL_CACHELINE < 128)                           // | || [O.4.2] CLM_ET4 ||
#error "O.4 OMNI_CHASSIS_ELASTIC_TIER == MAX requires 128B cacheline"                                                // | || [O.4.2] ERR_ET4 ||
#elif (OMNI_CHASSIS_ELASTIC_TIER == OMNI_TIER_MAX) && (OMNI_CHASSIS_IDEAL_SIMD < 64)                                 // | || [O.4.2] CLM_ET5 ||
#error "O.4 OMNI_CHASSIS_ELASTIC_TIER == MAX requires 64B SIMD"                                                      // | || [O.4.2] ERR_ET5 ||
#endif                                                                                                               // | || [O.4.2] END_CET ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.2] NO_ASM  ||
/**
 * @brief Align an object or struct member cleanly onto a 64-byte workstation cache line.
 * @note Everyday: Keeps hot hardware buffers aligned to a standard 64-byte CPU cache line.
 * @note Systems: Expands cleanly to Floor 0 OMNI_ALIGNAS(64) matching OMNI_CACHELINE_BYTES.
 */                                                                                                                  // | || [O.4.2] DOC_ALN ||
#define OMNI_CACHELINE_ALIGNED OMNI_ALIGNAS(64)                                                                    // ==| || [O.4.2] CL_ALN  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.2] END_AL  ||
// || | ---[ O.4.3: Provenance, Quad-State Twin-Rail Enums & 8B/20B Stack-Only Cells POD Ontology ]-------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Provenance tag distinguishing survival fallback (0:AWAIT) from config or live data. */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_cells_source {                                                                                 // | || [O.4.3] SRC_ENM ||
  OMNI_CELLS_SRC_FALLBACK = 0, /**< Block 2 O.4.2 silicon-cell fallback defaults (0:AWAIT base). */                  // | || [O.4.3] SRC_FLB ||
  OMNI_CELLS_SRC_CONFIG = 1,      /**< Compile-time config via O.4.1 header or -D flag. */                           // | || [O.4.3] SRC_CFG ||
  OMNI_CELLS_SRC_DATA = 2,        /**< Explicit caller cells policy card verified cleanly (+1). */                   // | || [O.4.3] SRC_DAT ||
  OMNI_CELLS_SRC_CONFIG_DATA = 3  /**< Config-seeded + data-hydrated (SRC_CONFIG|SRC_DATA). */                       // | || [O.4.3] SRC_CD  ||
} omnicode_cells_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Silicon Cells resolution and geometry gates. */                         // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_cells_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_CELLS_PROCEED = 1,   /**< Nominal +1:PROCEED: 64B workstation line & >=32B SIMD verified. */                  // | || [+1] PROCEED    ||
  OMNI_CELLS_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, 32/128B line, 8/16B SIMD or MIN. */                     // | || [0] AWAIT       ||
  OMNI_CELLS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, non-rung, fracture or over-tier. */                  // | || [-1] ROLLBACK   ||
  OMNI_CELLS_HALT = -2      /**< Fail-closed NULL:HALT (-2): 0/0xFF/0xFFFF poison or seal err. */                    // | || [NULL] HALT     ||
} omnicode_cells_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_cells_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_CELLS_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed silicon-cell ground & 0xFF seal clear. */                   // | || [+1] CPI_CLEAR  ||
  OMNI_CELLS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or elastic step. */                   // | || [0] CPI_CATCH   ||
  OMNI_CELLS_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on bad rung/tier/fracture. */                    // | || [-1] CPI_THROW  ||
  OMNI_CELLS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or poison trap. */                   // | || [NULL] CPI_TRIP ||
} omnicode_cells_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Silicon-Cells policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                   // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_cells_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;     /**< Interface rev matching OMNI_CELLS_INTERFACE_REV (bytes 0..3). */                    // | || [POD] VERSION   ||
  uint16_t cacheline_bytes; /**< Hardware cacheline rung in {32, 64, 128} B (bytes 4..5). */                         // | || [POD] CL_BYTES  ||
  uint8_t simd_bytes;       /**< Vector SIMD rung in {8, 16, 32, 64} B (<= cacheline, byte 6). */                    // | || [POD] SM_BYTES  ||
  uint8_t elastic_tier;     /**< Elasticity tier in {0, 1, 2} (0=MIN valid; 0xFF=poison, b7). */                     // | || [POD] EL_TIER   ||
} omnicode_cells_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 slabs, widths, tiers, T4 & 0x04 baton. */                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_cells_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev matching OMNI_CELLS_INTERFACE_REV (bytes 0..3). */                     // | || [FC] INTF_REV   ||
  uint16_t slab_bytes;     /**< Aligned 9-line Vault slab in {288, 576, 1152} B (bytes 4..5). */                     // | || [FC] SLAB_B     ||
  uint8_t cacheline_bytes; /**< Active hardware cacheline width in {32, 64, 128} B (byte 6). */                      // | || [FC] CL_BYTES   ||
  uint8_t simd_bytes;      /**< Active SIMD vector width in {8, 16, 32, 64} B (byte 7). */                           // | || [FC] SM_BYTES   ||
  uint8_t cacheline_tier;  /**< Classified cacheline tier in [0..2] or 0xFF (byte 8). */                             // | || [FC] CL_TIER    ||
  uint8_t simd_tier;       /**< Classified SIMD tier in [0..2] or 0xFF (byte 9). */                                  // | || [FC] SM_TIER    ||
  uint8_t source;          /**< Provenance omnicode_cells_source_t (0..3, byte 10). */                               // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, b11). */                     // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 static/cell caliber verdict in {-2..+1} (byte 12). */                    // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion & poison-trap verdict (byte 13). */                      // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                      // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 boundary-edge & ladder emergence verdict (b15). */                       // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                       // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                          // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                     // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Floor 1 Leaf 2 baton (0x04 on commit_ok=1, else 0, byte 19). */                      // | || [FC] BATON_MSK  ||
} omnicode_cells_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Internal short narrowing-safe u32 alias for Rev 5 axiom inside default initializer. */                    // | || [O.4.3] DOC_SR1 ||
#define OMNI_CL_REV ((uint32_t)OMNI_CELLS_AXIOM_REV)                                                                 // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u16 alias for OMNI_CHASSIS_IDEAL_CACHELINE. */                                    // | || [O.4.3] DOC_SR2 ||
#define OMNI_CL_LINE ((uint16_t)OMNI_CHASSIS_IDEAL_CACHELINE)                                                        // | || [O.4.3] SH_LINE ||
/** @brief Internal narrowing-safe u8 alias for OMNI_CHASSIS_IDEAL_SIMD. */                                          // | || [O.4.3] DOC_SR3 ||
#define OMNI_CL_SIMD ((uint8_t)OMNI_CHASSIS_IDEAL_SIMD)                                                              // | || [O.4.3] SH_SIMD ||
/** @brief Internal narrowing-safe u8 alias for OMNI_CHASSIS_ELASTIC_TIER. */                                        // | || [O.4.3] DOC_SR4 ||
#define OMNI_CL_TIER ((uint8_t)OMNI_CHASSIS_ELASTIC_TIER)                                                            // | || [O.4.3] SH_TIER ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 silicon-cell valves. */                          // | || [O.4.3] DOC_INI ||
#define OMNI_CELLS_DEFAULT_CFG {OMNI_CL_REV, OMNI_CL_LINE, OMNI_CL_SIMD, OMNI_CL_TIER}                               // | || [O.4.3] DFLT_CF ||
/** @brief Internal short alias for fallback 64B cacheline inside OMNI_CELLS_FALLBACK_CFG. */                        // | || [O.4.3] DOC_FL  ||
#define OMNI_CL_FB_LN ((uint16_t)OMNI_CACHELINE_BYTES)                                                               // | || [O.4.3] FB_LN   ||
/** @brief Internal short alias for fallback 32B SIMD inside OMNI_CELLS_FALLBACK_CFG. */                             // | || [O.4.3] DOC_FS  ||
#define OMNI_CL_FB_SM ((uint8_t)OMNI_SIMD_BYTES_IDEAL)                                                               // | || [O.4.3] FB_SM   ||
/** @brief Internal short alias for fallback IDEAL tier inside OMNI_CELLS_FALLBACK_CFG. */                           // | || [O.4.3] DOC_FT  ||
#define OMNI_CL_FB_TR ((uint8_t)OMNI_TIER_IDEAL)                                                                     // | || [O.4.3] FB_TR   ||
/** @brief Immutable in-file fallback POD baseline (Rev 5, 64B line, 32B SIMD, IDEAL tier). */                       // | || [O.4.3] DOC_FLB ||
#define OMNI_CELLS_FALLBACK_CFG {OMNI_CL_REV, OMNI_CL_FB_LN, OMNI_CL_FB_SM, OMNI_CL_FB_TR}                           // | || [O.4.3] FLBK_CF ||
/** @brief Return true iff src is a valid 2-bit cells provenance tag (0..3). */                                      // | || [O.4.3] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SVL  ||
omni_cells_source_is_valid(omnicode_cells_source_t src) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SVL  ||
  return (unsigned int)src <= (unsigned int)OMNI_CELLS_SRC_CONFIG_DATA;                                            // ==| || [O.4.3] SVL_RET ||
}                                                                                                                    // | || [O.4.3] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (neither config nor data bit set). */                        // | || [O.4.3] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SFB  ||
omni_cells_source_is_fallback(omnicode_cells_source_t src) OMNI_NOEXCEPT {                                           // | || [O.4.3] FN_SFB  ||
  return src == OMNI_CELLS_SRC_FALLBACK;                                                                           // ==| || [O.4.3] SFB_RET ||
}                                                                                                                    // | || [O.4.3] END_SFB ||
/** @brief Return true iff src carries config bit (SRC_CONFIG or SRC_CONFIG_DATA). */                                // | || [O.4.3] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SCG  ||
omni_cells_source_has_config(omnicode_cells_source_t src) OMNI_NOEXCEPT {                                            // | || [O.4.3] FN_SCG  ||
  return omni_cells_source_is_valid(src)                                                                             // | || [O.4.3] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_CELLS_SRC_CONFIG)) != 0U);                                    // ==| || [O.4.3] SCG_RET ||
}                                                                                                                    // | || [O.4.3] END_SCG ||
/** @brief Return true iff src carries data bit (SRC_DATA or SRC_CONFIG_DATA). */                                    // | || [O.4.3] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SDT  ||
omni_cells_source_has_data(omnicode_cells_source_t src) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SDT  ||
  return omni_cells_source_is_valid(src)                                                                             // | || [O.4.3] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_CELLS_SRC_DATA)) != 0U);                                      // ==| || [O.4.3] SDT_RET ||
}                                                                                                                    // | || [O.4.3] END_SDT ||
/** @brief Return compiled active cells policy card (config-injected or fallback). */                                // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_cells_cfg_t                                                                    // | || [O.4.3] RT_DCF  ||
omni_cells_default_cfg(void) OMNI_NOEXCEPT {                                                                         // | || [O.4.3] FN_DCF  ||
  const omnicode_cells_cfg_t cfg = OMNI_CELLS_DEFAULT_CFG;                                                           // | || [O.4.3] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return immutable in-file fallback cells policy card (ignores O.4.1 valves). */                            // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_cells_cfg_t                                                                    // | || [O.4.3] RT_FCF  ||
omni_cells_fallback_cfg(void) OMNI_NOEXCEPT {                                                                        // | || [O.4.3] FN_FCF  ||
  const omnicode_cells_cfg_t cfg = OMNI_CELLS_FALLBACK_CFG;                                                          // | || [O.4.3] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps hardware cacheline, vector, page, and slab rules in one clear place so fast      : || [O.5] HUMAN     ||
// ||   :   records never split across cache boundaries or claim more speed than the underlying chip supports.          : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 1 Leaf 2 over prelude.h (0xFF): : || [O.5] ENGINE    ||
// ||   :   ASM-safe cacheline/SIMD/slab/stride/6T pins, discrete-rung clamps, OMNI_CACHELINE_ALIGNED & 8B/20B PODs.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 1 Leaf 2); yielding across OPENING --> BODY to classifiers & T4 cell cogs. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Silicon Cells, Slabs, Policy & T4 Cogs    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Cells & Slabs | [B.2] Policy & Resolve | [B.3] Meet & Gates | [B.4] Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 1 Leaf 2 silicon classifiers, slab/stride/6T math & T4 policy cogs.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Cells & Slabs      : Cacheline/SIMD classifiers (B.1.1) + slab/stride/6T math (B.1.2).       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Resolver   : 8B cells cfg validator (B.2.1) & atomic OMNI_RESTRICT resolver (B.2.2). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & T4 Gates    : Monotone t4_meet, cacheline/SIMD/geometry & protocol_status (B.3.1).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Pure Y-Space boundary yielding cleanly to Block 4 live Cells bench.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Silicon-Cell Resonance Classifiers, 9-Line Slabs, Strides & 6T SRAM | Z=0 CELL MATH ]---------+ || [B.1] CELL_MATH ||
// || | DOC: WHAT - Exposes cacheline/SIMD tier classifiers (B.1.1) and 9-line slab, RegBank stride & 6T SRAM (B.1.2).  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects misaligned widths with 0xFF or 0 instead of guessing strides or splitting cache boundaries. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 maps {32,64,128} & {8,16,32,64} to tiers; B.1.2 lowers exact symbolic slab/stride/6T pins.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Elasticity Tier Bounds & Cacheline / SIMD Width Classifiers ]-------------------------------------- | || [B.1.1] CLASS   ||
/** @brief Return true iff tier sits within declared Floor 1 elasticity bounds [0..2]. */                            // | || [B.1.1] DOC_TRV ||
OMNI_NODISCARD static inline bool omni_cells_is_valid_tier(uint8_t tier) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_TRV  ||
  return ((unsigned int)tier <= OMNI_TIER_MAX);                                                                    // ==| || [B.1.1] TRV_RET ||
}                                                                                                                    // | || [B.1.1] END_TRV ||
/**
 * @brief Classify L1/L2 cache line width (32/64/128 B) into elasticity tier or TIER_NULL (0xFF).
 * @note Everyday: Rates CPU cache line width as small fallback (0), ideal (1), wide (2), or bad.
 * @note Systems: Maps 32->MIN(0), 64->IDEAL(1), 128->MAX(2), unrecognized/0/0xFFFF->TIER_NULL.
 * @param[in] line_bytes Measured or configured hardware cache line width in bytes.
 * @return Elasticity tier in {0, 1, 2} or 0xFF trap sentinel on unrecognized widths.
 */                                                                                                                  // | || [B.1.1] DOC_CL  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.1] RET_CL  ||
omni_silicon_classify_cacheline(uint16_t line_bytes) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_CL   ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MIN) {                                                            // | || [B.1.1] CL_IF32 ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [B.1.1] CL_RMIN ||
  }                                                                                                                  // | || [B.1.1] CL_E32  ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES) {                                                                // | || [B.1.1] CL_IF64 ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [B.1.1] CL_RIDE ||
  }                                                                                                                  // | || [B.1.1] CL_E64  ||
  if (line_bytes == (uint16_t)OMNI_CACHELINE_BYTES_MAX) {                                                            // | || [B.1.1] CL_I128 ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [B.1.1] CL_RMAX ||
  }                                                                                                                  // | || [B.1.1] CL_E128 ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                  // ==| || [B.1.1] CL_NULL ||
}                                                                                                                    // | || [B.1.1] END_CL  ||
/**
 * @brief Classify SIMD vector width (8/16/32/64 B) into elasticity tier or TIER_NULL (0xFF).
 * @note Everyday: Rates CPU vector width: base 8/16 B, AVX2 32 B, AVX-512 64 B.
 * @note Systems: Maps 8|16->MIN(0), 32->IDEAL(1), 64->MAX(2), unrecognized/0/0xFFFF->TIER_NULL.
 * @param[in] simd_bytes Hardware SIMD register width in bytes.
 * @return Elasticity tier in {0, 1, 2} or 0xFF trap sentinel on unrecognized widths.
 */                                                                                                                  // | || [B.1.1] DOC_SM  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.1] RET_SM  ||
omni_silicon_classify_simd(uint16_t simd_bytes) OMNI_NOEXCEPT {                                                      // | || [B.1.1] FN_SM   ||
  if ((simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MIN)                                                                  // | || [B.1.1] SM_IF8  ||
      || (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_BASE)) {                                                           // | || [B.1.1] SM_IF16 ||
    return (uint8_t)OMNI_TIER_MIN;                                                                                   // | || [B.1.1] SM_RMIN ||
  }                                                                                                                  // | || [B.1.1] SM_E16  ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_IDEAL) {                                                               // | || [B.1.1] SM_IF32 ||
    return (uint8_t)OMNI_TIER_IDEAL;                                                                                 // | || [B.1.1] SM_RIDE ||
  }                                                                                                                  // | || [B.1.1] SM_E32  ||
  if (simd_bytes == (uint16_t)OMNI_SIMD_BYTES_MAX) {                                                                 // | || [B.1.1] SM_IF64 ||
    return (uint8_t)OMNI_TIER_MAX;                                                                                   // | || [B.1.1] SM_RMAX ||
  }                                                                                                                  // | || [B.1.1] SM_E64  ||
  return (uint8_t)OMNI_TIER_NULL;                                                                                  // ==| || [B.1.1] SM_NULL ||
}                                                                                                                    // | || [B.1.1] END_SM  ||
// || | ---[ B.1.2: Aligned 9-Line Vault Slab, RegBank Stride & 6T SRAM Calculators ]---------------------------------- | || [B.1.2] CALC    ||
/**
 * @brief Return aligned 9-cacheline Vault slab span (288/576/1152 B) or 0 on invalid width.
 * @note Everyday: Sizes whole Option A record batches so they line up cleanly on CPU cache lines.
 * @note Systems: Exact 9 * line_bytes = {2, 4, 8} * 144 B; returns 0U on unsupported line_bytes.
 * @param[in] line_bytes Supported hardware cache line byte width (32, 64, or 128).
 * @return Aligned slab byte count or 0U on unrecognized cacheline width.
 */                                                                                                                  // | || [B.1.2] DOC_SB  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1.2] RET_SB  ||
omni_silicon_slab_bytes(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [B.1.2] FN_SB   ||
  static const uint16_t k_slab_bytes[OMNI_CELLS_TIER_SLOTS] = {(uint16_t)OMNI_VAULT_SLAB_BYTES_MIN,                  // | || [B.1.2] SB_LT0  ||
      (uint16_t)OMNI_VAULT_SLAB_BYTES_IDEAL, (uint16_t)OMNI_VAULT_SLAB_BYTES_MAX};                                   // | || [B.1.2] SB_LT1  ||
  const uint8_t tier = omni_silicon_classify_cacheline(line_bytes);                                                  // | || [B.1.2] SB_CL   ||
  if (tier > (uint8_t)OMNI_TIER_MAX) { return (uint16_t)OMNI_U_CONST(0); }                                           // | || [B.1.2] SB_NULL ||
  return k_slab_bytes[omni_index_nospec((size_t)tier, (size_t)OMNI_TIER_MAX + 1U)];                                // ==| || [B.1.2] SB_RET  ||
}                                                                                                                    // | || [B.1.2] END_SB  ||
/** @brief Return Option A 144B Vault record count per 9-line slab ({2, 4, 8}) or 0 on invalid. */                   // | || [B.1.2] DOC_SR  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.2] RET_SR  ||
omni_silicon_slab_records(uint16_t line_bytes) OMNI_NOEXCEPT {                                                       // | || [B.1.2] FN_SR   ||
  static const uint8_t k_slab_recs[OMNI_CELLS_TIER_SLOTS] = {(uint8_t)OMNI_VAULT_SLAB_RECORDS_MIN,                   // | || [B.1.2] SR_LT0  ||
      (uint8_t)OMNI_VAULT_SLAB_RECORDS_IDEAL, (uint8_t)OMNI_VAULT_SLAB_RECORDS_MAX};                                 // | || [B.1.2] SR_LT1  ||
  const uint8_t tier = omni_silicon_classify_cacheline(line_bytes);                                                  // | || [B.1.2] SR_CL   ||
  if (tier > (uint8_t)OMNI_TIER_MAX) { return (uint8_t)OMNI_U_CONST(0); }                                            // | || [B.1.2] SR_NULL ||
  return k_slab_recs[omni_index_nospec((size_t)tier, (size_t)OMNI_TIER_MAX + 1U)];                                 // ==| || [B.1.2] SR_RET  ||
}                                                                                                                    // | || [B.1.2] END_SR  ||
/**
 * @brief Return cache-aligned stride in bytes for 208 B RegBank (224 at 32B, 256 at 64/128B).
 * @note Everyday: Leaves zero cache-sharing interference between adjacent CPU register banks.
 * @note Systems: Computes smallest multiple of line_bytes >= 208 B; 0U signals invalid line_bytes.
 * @param[in] line_bytes Supported hardware cache line byte width (32, 64, or 128).
 * @return Cache-aligned RegBank stride (224 or 256) or 0U on unrecognized line_bytes.
 */                                                                                                                  // | || [B.1.2] DOC_RB  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1.2] RET_RB  ||
omni_silicon_regbank_stride(uint16_t line_bytes) OMNI_NOEXCEPT {                                                     // | || [B.1.2] FN_RB   ||
  static const uint16_t k_strides[OMNI_CELLS_TIER_SLOTS] = {(uint16_t)OMNI_REGBANK_STRIDE_BYTES_MIN,                 // | || [B.1.2] RB_LT0  ||
      (uint16_t)OMNI_REGBANK_STRIDE_BYTES, (uint16_t)OMNI_REGBANK_STRIDE_BYTES};                                     // | || [B.1.2] RB_LT1  ||
  const uint8_t tier = omni_silicon_classify_cacheline(line_bytes);                                                  // | || [B.1.2] RB_CL   ||
  if (tier > (uint8_t)OMNI_TIER_MAX) { return (uint16_t)OMNI_U_CONST(0); }                                           // | || [B.1.2] RB_NULL ||
  return k_strides[omni_index_nospec((size_t)tier, (size_t)OMNI_TIER_MAX + 1U)];                                   // ==| || [B.1.2] RB_RET  ||
}                                                                                                                    // | || [B.1.2] END_RB  ||
/** @brief Return physical 6T CMOS SRAM transistors per cache line ({1536,3072,6144}) or 0. */                       // | || [B.1.2] DOC_6T  ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1.2] RET_6T  ||
omni_silicon_sram_6t_transistors(uint16_t line_bytes) OMNI_NOEXCEPT {                                                // | || [B.1.2] FN_6T   ||
  static const uint16_t k_sram_6t[OMNI_CELLS_TIER_SLOTS] = {(uint16_t)OMNI_SRAM_6T_PER_MIN_LINE,                     // | || [B.1.2] S6_LT0  ||
      (uint16_t)OMNI_SRAM_6T_PER_WORKSTATION_LINE, (uint16_t)OMNI_SRAM_6T_PER_MAX_LINE};                             // | || [B.1.2] S6_LT1  ||
  const uint8_t tier = omni_silicon_classify_cacheline(line_bytes);                                                  // | || [B.1.2] S6_CL   ||
  if (tier > (uint8_t)OMNI_TIER_MAX) { return (uint16_t)OMNI_U_CONST(0); }                                           // | || [B.1.2] S6_NULL ||
  return k_sram_6t[omni_index_nospec((size_t)tier, (size_t)OMNI_TIER_MAX + 1U)];                                   // ==| || [B.1.2] S6_RET  ||
}                                                                                                                    // | || [B.1.2] END_6T  ||
/** @brief Return true iff bytes matches a canonical MMU page granule {4K,16K,64K,2M,1G}. */                         // | || [B.1.2] DOC_PGV ||
OMNI_NODISCARD static inline bool omni_cell_is_valid_page_granule(uint64_t bytes) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_PGV  ||
  return (bytes == (uint64_t)OMNI_CELL_PAGE_4K) || (bytes == (uint64_t)OMNI_CELL_PAGE_16K)                           // | || [B.1.2] PGV_LO  ||
      || (bytes == (uint64_t)OMNI_CELL_PAGE_64K) || (bytes == (uint64_t)OMNI_CELL_HUGEPAGE_2M)                       // | || [B.1.2] PGV_MID ||
      || (bytes == (uint64_t)OMNI_CELL_HUGEPAGE_1G);                                                               // ==| || [B.1.2] PGV_HI  ||
}                                                                                                                    // | || [B.1.2] END_PGV ||
/** @brief Compute ceiling 512 B sector count via overflow-free Floor 0 omni_div_ceil_u64. */                        // | || [B.1.2] DOC_B2S ||
OMNI_NODISCARD static inline bool omni_cell_bytes_to_sectors_ceil(                                                   // | || [B.1.2] FN_B2S1 ||
    uint64_t bytes, uint64_t *OMNI_RESTRICT out_sectors                                                              // | || [B.1.2] FN_B2S2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_B2S3 ||
  return omni_div_ceil_u64(                                                                                          // | || [B.1.2] B2S_R1  ||
      bytes, (uint64_t)OMNI_SECTOR_SIZE_BYTES, out_sectors) == OMNI_BITS_PROCEED;                                  // ==| || [B.1.2] B2S_RET ||
}                                                                                                                    // | || [B.1.2] END_B2S ||
/** @brief Compute ceiling 4 KiB page count via overflow-free Floor 0 omni_div_ceil_u64. */                          // | || [B.1.2] DOC_B2P ||
OMNI_NODISCARD static inline bool omni_cell_bytes_to_pages_4k_ceil(                                                  // | || [B.1.2] FN_B2P1 ||
    uint64_t bytes, uint64_t *OMNI_RESTRICT out_pages                                                                // | || [B.1.2] FN_B2P2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_B2P3 ||
  return omni_div_ceil_u64(                                                                                          // | || [B.1.2] B2P_R1  ||
      bytes, (uint64_t)OMNI_CELL_PAGE_4K, out_pages) == OMNI_BITS_PROCEED;                                         // ==| || [B.1.2] B2P_RET ||
}                                                                                                                    // | || [B.1.2] END_B2P ||
/** @brief Compute ceiling Option A 144 B Vault record count via Floor 0 omni_div_ceil_u64. */                       // | || [B.1.2] DOC_B2V ||
OMNI_NODISCARD static inline bool omni_cell_bytes_to_vault_records_ceil(                                             // | || [B.1.2] FN_B2V1 ||
    uint64_t bytes, uint64_t *OMNI_RESTRICT out_records                                                              // | || [B.1.2] FN_B2V2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_B2V3 ||
  return omni_div_ceil_u64(                                                                                          // | || [B.1.2] B2V_R1  ||
      bytes, (uint64_t)OMNI_CELLS_VAULT_RECORD_BYTES, out_records) == OMNI_BITS_PROCEED;                           // ==| || [B.1.2] B2V_RET ||
}                                                                                                                    // | || [B.1.2] END_B2V ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Silicon-Cells Policy Validator & Atomic Non-Mutating Resolver | Z=0 RESOLVE SURFACE ]-------+ || [B.2] RESOLVE   ||
// || | DOC: WHAT - Validates 8B cells policy cards (B.2.1) and resolves stack sinks atomically (B.2.2).                | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Isolates 0/0xFF/0xFFFF poison (-2) from fracture/over-tier (-1) without mutating caller RAM.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks Rev 5, rungs, SIMD<=CL & tier<=min(cl,sm); B.2.2 writes OMNI_RESTRICT sinks last.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Silicon-Cells Policy Card Validator ]------------------------------------------------ | || [B.2.1] VALID   ||
/** @brief Validate 8B cells card: +1 PROCEED, -1 ROLLBACK (rung/fracture/tier), -2 HALT (void). */                  // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.2.1] RET_VAL ||
omni_cells_validate_cfg(const omnicode_cells_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  uint8_t cl_tier;                                                                                                   // | || [B.2.1] VAR_CLT ||
  uint8_t sm_tier;                                                                                                   // | || [B.2.1] VAR_SMT ||
  bool over_claim;                                                                                                   // | || [B.2.1] VAR_OVR ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_CELLS_ROLLBACK);                                                              // | || [B.2.1] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_CELLS_VOID_REV32)                                  // | || [B.2.1] HL_1    ||
      && (cfg->cacheline_bytes != 0U) && (cfg->cacheline_bytes != OMNI_CELLS_VOID_U16)                               // | || [B.2.1] HL_2    ||
      && (cfg->simd_bytes != 0U) && (cfg->simd_bytes != OMNI_CELLS_VOID_U8)                                          // | || [B.2.1] HL_3    ||
      && (cfg->elastic_tier != OMNI_CELLS_VOID_U8);                                                                  // | || [B.2.1] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_CELLS_HALT);                                                                      // | || [B.2.1] HLT_GT  ||
  cl_tier = omni_silicon_classify_cacheline(cfg->cacheline_bytes);                                                   // | || [B.2.1] GET_CL  ||
  sm_tier = omni_silicon_classify_simd((uint16_t)cfg->simd_bytes);                                                   // | || [B.2.1] GET_SM  ||
  over_claim = ((uint16_t)cfg->simd_bytes > cfg->cacheline_bytes)                                                    // | || [B.2.1] OVR_1   ||
      || (cfg->elastic_tier > cl_tier) || (cfg->elastic_tier > sm_tier);                                             // | || [B.2.1] OVR_2   ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_CELLS_INTERFACE_REV)                                                       // | || [B.2.1] REV_CHK ||
          || (cl_tier == (uint8_t)OMNI_TIER_NULL) || (sm_tier == (uint8_t)OMNI_TIER_NULL)                            // | || [B.2.1] RNG_CHK ||
          || !omni_cells_is_valid_tier(cfg->elastic_tier) || over_claim,                                             // | || [B.2.1] OVR_CHK ||
      OMNI_CELLS_ROLLBACK);                                                                                          // | || [B.2.1] BAD_THW ||
  return OMNI_CELLS_PROCEED;                                                                                       // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Silicon-Cells Policy & Provenance Resolver ]--------------------------------- | || [B.2.2] RESOLVE ||
/**
 * @brief Resolve Leaf 2 silicon-cells policy card with explicit 2-bit caller provenance.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback/config).
 * @param[in] caller_src Provenance tag (0..3) stamped verbatim when raw_cfg is non-NULL.
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for 2-bit provenance (0..3).
 * @return PROCEED (+1) 64B ideal & >=32B SIMD & tier>=1, AWAIT (0) fallback/elastic step, -1, -2.
 */                                                                                                                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_cells_status omni_cells_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_cells_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_cells_source_t caller_src,                                                                              // | || [B.2.2] PF_CSR  ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_cells_cfg_t def_cfg = OMNI_CELLS_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_CELLS_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  enum omnicode_cells_status v_st;                                                                                   // | || [B.2.2] VAR_VST ||
  bool ideal_cell;                                                                                                   // | || [B.2.2] VAR_IDL ||
  if ((out_cfg == OMNI_NULL) || !omni_cells_source_is_valid(caller_src)) {                                           // | || [B.2.2] SINK_IF ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [B.2.2] SNK_W1  ||
        (raw_cfg == OMNI_NULL) || (omni_cells_validate_cfg(raw_cfg) != OMNI_CELLS_HALT),                             // | || [B.2.2] SNK_W2  ||
        OMNI_CELLS_HALT);                                                                                            // | || [B.2.2] SNK_W3  ||
    return OMNI_CELLS_ROLLBACK;                                                                                      // | || [B.2.2] SINK_RB ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    v_st = omni_cells_validate_cfg(&def_cfg);                                                                        // | || [B.2.2] FLB_VAL ||
    OMNI_TRIPWIRE_GATE(v_st != OMNI_CELLS_HALT, OMNI_CELLS_HALT);                                                    // | || [B.2.2] FLB_HLT ||
    OMNI_THROW_IF(v_st != OMNI_CELLS_PROCEED, v_st);                                                                 // | || [B.2.2] FLB_THW ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_CELLS_SRC_CONFIG, OMNI_CELLS_SRC_FALLBACK);                            // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_CELLS_AWAIT;                                                                                       // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_cells_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_CELLS_HALT, OMNI_CELLS_HALT);                                                      // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_CELLS_PROCEED, v_st);                                                                   // | || [B.2.2] VAL_THW ||
  {                                                                                                                  // | || [B.2.2] EFF_BLK ||
    const omnicode_cells_source_t eff_src = OMNI_CATCH_OR(                                                           // | || [B.2.2] EFF_1   ||
        caller_src == OMNI_CELLS_SRC_FALLBACK, OMNI_CELLS_SRC_DATA, caller_src);                                     // | || [B.2.2] EFF_2   ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.2] WRT_CFG ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] SRC_IF  ||
      *out_src = eff_src;                                                                                            // | || [B.2.2] SRC_DAT ||
    }                                                                                                                // | || [B.2.2] SRC_EN  ||
    ideal_cell = (raw_cfg->cacheline_bytes == (uint16_t)OMNI_CHASSIS_IDEAL_CACHELINE)                                // | || [B.2.2] CHK_ID1 ||
        && (raw_cfg->simd_bytes >= (uint8_t)OMNI_CHASSIS_IDEAL_SIMD)                                                 // | || [B.2.2] CHK_ID2 ||
        && (raw_cfg->elastic_tier >= (uint8_t)OMNI_TIER_IDEAL)                                                       // | || [B.2.2] CHK_ID3 ||
        && !omni_cells_source_has_config(eff_src);                                                                   // | || [B.2.2] CHK_CFG ||
    OMNI_CLEAR_IF(ideal_cell, OMNI_CELLS_PROCEED);                                                                   // | || [B.2.2] CLR_OUT ||
  }                                                                                                                  // | || [B.2.2] EFF_END ||
  return OMNI_CELLS_AWAIT;                                                                                         // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/**
 * @brief Resolve Leaf 2 silicon-cells policy card and provenance atomically into stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback card).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for fallback/config/data provenance.
 * @return PROCEED (+1) 64B ideal & >=32B SIMD & tier>=1, AWAIT (0) fallback/elastic step, -1, -2.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_cells_status omni_cells_resolve_cfg(                                      // | || [B.2.2] FN_RES1 ||
    const omnicode_cells_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_cells_resolve_cfg_from(raw_cfg, OMNI_CELLS_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Cacheline/SIMD/Geometry Evaluators & Protocol Selector | Z=0 DISPATCH ]-----+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, cacheline/SIMD/geometry T4 gates & pure stack-only protocol_status.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Covers all 4 T4 states (+1/0/-1/-2) so every fracture, non-rung, or poison trap stays distinct.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 classifiers & B.2 resolver into pure header-only gates for Block 4..Floor 7.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Cacheline/SIMD/Geometry Evaluators & Protocol Selector ]---------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 silicon-cell states via meet-semilattice (-2 < -1 < 0 < +1). */                            // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.3.1] RET_MET ||
omni_cells_t4_meet(enum omnicode_cells_status a, enum omnicode_cells_status b) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_CELLS_HALT) || ((int)b <= (int)OMNI_CELLS_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_CELLS_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_CELLS_ROLLBACK) || ((int)b == (int)OMNI_CELLS_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_CELLS_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_CELLS_AWAIT) || ((int)b == (int)OMNI_CELLS_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_CELLS_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_CELLS_PROCEED;                                                                                       // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Evaluate cacheline width: +1 ideal 64B, 0 32/128B elastic, -1 non-rung, -2 void. */                       // | || [B.3.1] DOC_EVC ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.3.1] RET_EVC ||
omni_cells_eval_cacheline(uint16_t line_bytes) OMNI_NOEXCEPT {                                                       // | || [B.3.1] FN_EVC  ||
  const bool healthy = (line_bytes != (uint16_t)0U)                                                                  // | || [B.3.1] EVC_HL1 ||
      && (line_bytes != (uint16_t)OMNI_CELLS_VOID_U8) && (line_bytes != OMNI_CELLS_VOID_U16);                        // | || [B.3.1] EVC_HL2 ||
  const uint8_t cls = omni_silicon_classify_cacheline(line_bytes);                                                   // | || [B.3.1] EVC_CLS ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_CELLS_HALT);                                                                      // | || [B.3.1] EVC_HLT ||
  OMNI_THROW_IF(cls == (uint8_t)OMNI_TIER_NULL, OMNI_CELLS_ROLLBACK);                                                // | || [B.3.1] EVC_THW ||
  OMNI_CLEAR_IF(line_bytes == (uint16_t)OMNI_CHASSIS_IDEAL_CACHELINE, OMNI_CELLS_PROCEED);                           // | || [B.3.1] EVC_CLR ||
  return OMNI_CELLS_AWAIT;                                                                                         // ==| || [B.3.1] EVC_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVC ||
/** @brief Evaluate SIMD width: +1 >=32B (AVX2/512), 0 8/16B baseline, -1 non-rung, -2 void. */                      // | || [B.3.1] DOC_EVS ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.3.1] RET_EVS ||
omni_cells_eval_simd(uint16_t simd_bytes) OMNI_NOEXCEPT {                                                            // | || [B.3.1] FN_EVS  ||
  const bool healthy = (simd_bytes != (uint16_t)0U)                                                                  // | || [B.3.1] EVS_HL1 ||
      && (simd_bytes != (uint16_t)OMNI_CELLS_VOID_U8) && (simd_bytes != OMNI_CELLS_VOID_U16);                        // | || [B.3.1] EVS_HL2 ||
  const uint8_t cls = omni_silicon_classify_simd(simd_bytes);                                                        // | || [B.3.1] EVS_CLS ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_CELLS_HALT);                                                                      // | || [B.3.1] EVS_HLT ||
  OMNI_THROW_IF(cls == (uint8_t)OMNI_TIER_NULL, OMNI_CELLS_ROLLBACK);                                                // | || [B.3.1] EVS_THW ||
  OMNI_CLEAR_IF(simd_bytes >= (uint16_t)OMNI_CHASSIS_IDEAL_SIMD, OMNI_CELLS_PROCEED);                                // | || [B.3.1] EVS_CLR ||
  return OMNI_CELLS_AWAIT;                                                                                         // ==| || [B.3.1] EVS_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVS ||
/**
 * @brief Evaluate paired (cacheline, SIMD) silicon geometry across the full quad-state T4 lattice.
 * @param[in] line_bytes Measured or configured hardware L1/L2 cache line width in bytes.
 * @param[in] simd_bytes Measured or configured hardware SIMD vector register width in bytes.
 * @return +1 PROCEED (64B & >=32B), 0 AWAIT (32/128B or 8/16B), -1 ROLLBACK (bad rung/split), -2.
 */                                                                                                                  // | || [B.3.1] DOC_EVG ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.3.1] RET_EVG ||
omni_cells_eval_geometry(uint16_t line_bytes, uint16_t simd_bytes) OMNI_NOEXCEPT {                                   // | || [B.3.1] FN_EVG  ||
  const enum omnicode_cells_status cl_st = omni_cells_eval_cacheline(line_bytes);                                    // | || [B.3.1] EVG_CL  ||
  const enum omnicode_cells_status sm_st = omni_cells_eval_simd(simd_bytes);                                         // | || [B.3.1] EVG_SM  ||
  OMNI_TRIPWIRE_GATE((cl_st != OMNI_CELLS_HALT) && (sm_st != OMNI_CELLS_HALT), OMNI_CELLS_HALT);                     // | || [B.3.1] EVG_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] EVG_TH1 ||
      (cl_st == OMNI_CELLS_ROLLBACK) || (sm_st == OMNI_CELLS_ROLLBACK) || (simd_bytes > line_bytes),                 // | || [B.3.1] EVG_TH2 ||
      OMNI_CELLS_ROLLBACK);                                                                                          // | || [B.3.1] EVG_TH3 ||
  return omni_cells_t4_meet(cl_st, sm_st);                                                                         // ==| || [B.3.1] EVG_RET ||
}                                                                                                                    // | || [B.3.1] END_EVG ||
/** @brief Evaluate pure quad-state T4 cells status (+1/0/-1/-2) over optional policy card. */                       // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [B.3.1] RET_PRO ||
omni_cells_protocol_status(const omnicode_cells_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_cells_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_cells_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_cells_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps cacheline grading, SIMD width checks, Vault batch slabs, and register strides    : || [B.4] HUMAN     ||
// ||   :   honest so poison widths or split-line claims are rejected before any caller memory is touched.              : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering zero-magic classifiers, slab/stride/6T math,      : || [B.4] ENGINE    ||
// ||   :   atomic OMNI_RESTRICT policy resolution, monotone t4_meet & 4-state silicon geometry gates atop 0xFF.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 BENCH | AUDIT --> CLOSING | Silicon Cells 4x4 Bench      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad | [A.4] Emerge | [A.5] Proof | [A.6] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Silicon Cells 4x4 Bench Map (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 1 Leaf 2 4x4 silicon-cells bench (zero heap, ASM-safe, OMNI_NULL).   | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 9 static calipers (slabs/strides/6T/tiers/SIMD/8B+20B PODs/T4) & Floor 0 0xFF intake.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Poison-trap inversion (0/0xFF/0xFFFF -> -2), fracture/over-tier (-1) & atomic sinks.    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    : Build OMNI_TRIPWIRE + live 4-Signal Quad interlock (`omni_cells_triad_gate` & legacy).  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : Off-by-one cacheline/SIMD cuts, geometry/meet laws, 1-up edges & DAR_MAP error cards.   | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail transducers (`si<->cpi`), Macro CPI- clarity, Proof Sheet & 4-room arbiter.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & 20-key `@audit_contract` sealing Block 4 prior to Block 5 Closing.  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Floor 0/Cells Intake) | Z=0 CALIBERS ]-------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 OMNI_STATIC_ASSERT ABI calipers (A.1.1) and checks live Floor 0 0xFF + cells intake (A.1.2).| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops slab/stride/6T/SIMD/POD drift at compile time and verifies live prelude readiness at runtime. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 pins arithmetic, POD sizes & T4 orders; A.1.2 runs omni_cells_sec1_always_pass() across rungs.| || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (0xFF ready + 64B & >=32B & tier>=1) | 0=AWAIT (32/128B, <=16B SIMD, tier 0, override)  | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (rung/slab/stride/6T classifier mismatch) | NULL=HALT (Floor 0 0xFF or vault breach)   | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Slab, Stride, 6T SRAM, Tier, SIMD, POD & Twin-Rail Calipers ]-------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SL_OPN  ||
    ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MIN) == OMNI_VAULT_SLAB_BYTES_MIN)                           // | || [A.1.1] SL_A    ||
        && ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES) == OMNI_VAULT_SLAB_BYTES_IDEAL)                      // | || [A.1.1] SL_B    ||
        && ((OMNI_VAULT_SLAB_CACHELINES * OMNI_CACHELINE_BYTES_MAX) == OMNI_VAULT_SLAB_BYTES_MAX)                    // | || [A.1.1] SL_C    ||
        && ((OMNI_VAULT_SLAB_RECORDS_MIN * OMNI_CELLS_VAULT_RECORD_BYTES)                                            // | || [A.1.1] SL_D1   ||
            == OMNI_VAULT_SLAB_BYTES_MIN)                                                                            // | || [A.1.1] SL_D2   ||
        && ((OMNI_VAULT_SLAB_RECORDS_IDEAL * OMNI_CELLS_VAULT_RECORD_BYTES)                                          // | || [A.1.1] SL_E1   ||
            == OMNI_VAULT_SLAB_BYTES_IDEAL)                                                                          // | || [A.1.1] SL_E2   ||
        && ((OMNI_VAULT_SLAB_RECORDS_MAX * OMNI_CELLS_VAULT_RECORD_BYTES)                                            // | || [A.1.1] SL_F1   ||
            == OMNI_VAULT_SLAB_BYTES_MAX),                                                                           // | || [A.1.1] SL_F2   ||
    chassis_cells_nine_cacheline_slab_pin, "9 cache lines (32/64/128B) must equal {2,4,8}*144B"                      // | || [A.1.1] SL_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SL_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] RB_OPN  ||
    ((OMNI_REGBANK_CACHELINES_MIN * OMNI_CACHELINE_BYTES_MIN) == OMNI_REGBANK_STRIDE_BYTES_MIN)                      // | || [A.1.1] RB_A    ||
        && ((OMNI_REGBANK_CACHELINES_IDEAL * OMNI_CACHELINE_BYTES) == OMNI_REGBANK_STRIDE_BYTES)                     // | || [A.1.1] RB_B    ||
        && ((OMNI_REGBANK_CACHELINES_MAX * OMNI_CACHELINE_BYTES_MAX) == OMNI_REGBANK_STRIDE_BYTES)                   // | || [A.1.1] RB_C    ||
        && (OMNI_REGBANK_STRIDE_BYTES_MIN >= OMNI_REGBANK_RAW_BYTES)                                                 // | || [A.1.1] RB_D    ||
        && (OMNI_REGBANK_STRIDE_BYTES >= OMNI_REGBANK_RAW_BYTES),                                                    // | || [A.1.1] RB_E    ||
    chassis_cells_regbank_stride_pin, "RegBank strides (224/256B) must span 208B on whole lines"                     // | || [A.1.1] RB_MSG  ||
);                                                                                                                 // ==| || [A.1.1] RB_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PG_OPN  ||
    ((OMNI_SECTOR_SIZE_BYTES * OMNI_CELL_SECTORS_PER_4K) == OMNI_PAGE_SIZE_BYTES)                                    // | || [A.1.1] PG_S512 ||
        && ((OMNI_PAGE_SIZE_BYTES % OMNI_CACHELINE_BYTES) == OMNI_U_CONST(0))                                        // | || [A.1.1] PG_A    ||
        && ((OMNI_PAGE_HUGE_MULTIPLIER * OMNI_PAGE_SIZE_BYTES) == OMNI_PAGE_HUGE_BYTES)                              // | || [A.1.1] PG_B    ||
        && ((OMNI_CELL_HUGEPAGE_1G / OMNI_CELL_HUGEPAGE_2M) == OMNI_PAGE_HUGE_MULTIPLIER)                            // | || [A.1.1] PG_1G   ||
        && OMNI_IS_POW2_U64(OMNI_CELL_PAGE_16K) && OMNI_IS_POW2_U64(OMNI_CELL_PAGE_64K)                              // | || [A.1.1] PG_ARM  ||
        && (OMNI_SRAM_6T_PER_MIN_LINE == OMNI_U_CONST(1536))                                                         // | || [A.1.1] PG_C    ||
        && (OMNI_SRAM_6T_PER_WORKSTATION_LINE == OMNI_U_CONST(3072))                                                 // | || [A.1.1] PG_D    ||
        && (OMNI_SRAM_6T_PER_MAX_LINE == OMNI_U_CONST(6144)),                                                        // | || [A.1.1] PG_E    ||
    chassis_cells_page_and_6t_sram_pin, "512B/4K/16K/64K/2M/1G ladder & 6T SRAM T/line must hold"                    // | || [A.1.1] PG_MSG  ||
);                                                                                                                 // ==| || [A.1.1] PG_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] TR_OPN  ||
    (OMNI_TIER_MIN == OMNI_U_CONST(0)) && (OMNI_TIER_IDEAL == OMNI_U_CONST(1))                                       // | || [A.1.1] TR_A    ||
        && (OMNI_TIER_MAX == OMNI_U_CONST(2)) && (OMNI_TIER_NULL == OMNI_U_CONST(0xFF)),                             // | || [A.1.1] TR_B    ||
    chassis_cells_tier_and_null_pin, "Elastic tiers {0,1,2} & TIER_NULL=0xFF must stay pinned"                       // | || [A.1.1] TR_MSG  ||
);                                                                                                                 // ==| || [A.1.1] TR_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SM_OPN  ||
    (OMNI_SIMD_BYTES_MIN < OMNI_SIMD_BYTES_BASE) && (OMNI_SIMD_BYTES_BASE < OMNI_SIMD_BYTES_IDEAL)                   // | || [A.1.1] SM_A    ||
        && (OMNI_SIMD_BYTES_IDEAL < OMNI_SIMD_BYTES_MAX)                                                             // | || [A.1.1] SM_B    ||
        && OMNI_IS_POW2_U64(OMNI_SIMD_BYTES_MIN) && OMNI_IS_POW2_U64(OMNI_SIMD_BYTES_BASE)                           // | || [A.1.1] SM_P1   ||
        && OMNI_IS_POW2_U64(OMNI_SIMD_BYTES_IDEAL) && OMNI_IS_POW2_U64(OMNI_SIMD_BYTES_MAX)                          // | || [A.1.1] SM_P2   ||
        && OMNI_CELLS_IS_SIMD_RUNG(OMNI_SIMD_BYTES_ACTIVE),                                                          // | || [A.1.1] SM_C    ||
    chassis_cells_simd_ladder_pin, "SIMD ladder 8<16<32<64 & active rung must stay pinned"                           // | || [A.1.1] SM_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SM_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (sizeof(omnicode_cells_cfg_t) == OMNI_CELLS_CFG_BYTES)                                                           // | || [A.1.1] POD_A   ||
        && (sizeof(omnicode_cells_flight_card_t) == OMNI_CELLS_FLIGHT_CARD_BYTES),                                   // | || [A.1.1] POD_B   ||
    chassis_cells_pod_sizes_pin, "Cells cfg (8B) and Flight Card (20B) must carry zero pad"                          // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_CELLS_HALT == -2) && (OMNI_CELLS_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_CELLS_AWAIT == 0) && (OMNI_CELLS_PROCEED == 1)                                                      // | || [A.1.1] SI_POS  ||
        && (OMNI_CELLS_SRC_FALLBACK == 0) && (OMNI_CELLS_SRC_CONFIG == 1)                                            // | || [A.1.1] SI_SR0  ||
        && (OMNI_CELLS_SRC_DATA == 2) && (OMNI_CELLS_SRC_CONFIG_DATA == 3),                                          // | || [A.1.1] SI_SR1  ||
    chassis_cells_si_lattice_pin,                                                                                    // | || [A.1.1] SI_ID   ||
    "-SI T4 lattice (-2..+1) and 2-bit provenance (0..3) must stay pinned"                                           // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_CELLS_CPI_TRIP == -2) && (OMNI_CELLS_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_CELLS_CPI_CATCH == 0) && (OMNI_CELLS_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    chassis_cells_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BT_OPN  ||
    (OMNI_CELLS_BATON_BIT == OMNI_U_CONST(4))                                                                        // | || [A.1.1] BT_A    ||
        && (OMNI_CELLS_UPSTREAM_PRELUDE_MASK == OMNI_U_CONST(255))                                                   // | || [A.1.1] BT_B    ||
        && (OMNI_CACHELINE_BYTES_MIN < OMNI_CACHELINE_BYTES)                                                         // | || [A.1.1] BT_C    ||
        && (OMNI_CACHELINE_BYTES < OMNI_CACHELINE_BYTES_MAX)                                                         // | || [A.1.1] BT_D    ||
        && OMNI_IS_POW2_U64(OMNI_CACHELINE_BYTES_MIN) && OMNI_IS_POW2_U64(OMNI_CACHELINE_BYTES)                      // | || [A.1.1] BT_P1   ||
        && OMNI_IS_POW2_U64(OMNI_CACHELINE_BYTES_MAX),                                                               // | || [A.1.1] BT_P2   ||
    chassis_cells_baton_and_line_pin, "Baton 0x04, prelude 0xFF & 32<64<128B line order must hold"                   // | || [A.1.1] BT_MSG  ||
);                                                                                                                 // ==| || [A.1.1] BT_PIN  ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Floor 0 Seal Evaluator ]----------------------------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 2 health, Floor 0 0xFF seal & nominal cell routing. @return T4. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.1.2] RET_S1  ||
omni_cells_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const omnicode_cells_cfg_t def_cfg = OMNI_CELLS_DEFAULT_CFG;                                                       // | || [A.1.2] S1_DEF  ||
  const uint32_t rev = (uint32_t)OMNI_CHASSIS_INTERFACE_REV;                                                         // | || [A.1.2] S1_REV  ||
  const uint32_t pre_seal = (uint32_t)OMNI_PRELUDE_SEALED;                                                           // | || [A.1.2] S1_PSL  ||
  const uint32_t pre_mask = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                      // | || [A.1.2] S1_PMK  ||
  const bool injected = (OMNI_CELLS_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const uint16_t cl32 = (uint16_t)OMNI_CACHELINE_BYTES_MIN;                                                          // | || [A.1.2] S1_C32  ||
  const uint16_t cl64 = (uint16_t)OMNI_CACHELINE_BYTES;                                                              // | || [A.1.2] S1_C64  ||
  const uint16_t cl128 = (uint16_t)OMNI_CACHELINE_BYTES_MAX;                                                         // | || [A.1.2] S1_C128 ||
  const uint16_t sm8 = (uint16_t)OMNI_SIMD_BYTES_MIN;                                                                // | || [A.1.2] S1_S8   ||
  const uint16_t sm16 = (uint16_t)OMNI_SIMD_BYTES_BASE;                                                              // | || [A.1.2] S1_S16  ||
  const uint16_t sm32 = (uint16_t)OMNI_SIMD_BYTES_IDEAL;                                                             // | || [A.1.2] S1_S32  ||
  const uint16_t sm64 = (uint16_t)OMNI_SIMD_BYTES_MAX;                                                               // | || [A.1.2] S1_S64  ||
  const uint16_t act_sm = (uint16_t)OMNI_SIMD_BYTES_ACTIVE;                                                          // | || [A.1.2] S1_ASM  ||
  const bool vault_ok = ((uint16_t)OMNI_CELLS_VAULT_RECORD_BYTES == (uint16_t)OMNI_U_CONST(144));                    // | || [A.1.2] S1_VL   ||
  const bool base_ok = (pre_seal != 0U) && (pre_mask == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK)                  // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_CELLS_AXIOM_REV) && vault_ok;                                                        // | || [A.1.2] S1_BS2B ||
  const bool cl_ok = (omni_silicon_classify_cacheline(cl32) == (uint8_t)OMNI_TIER_MIN)                               // | || [A.1.2] S1_CL1  ||
      && (omni_silicon_classify_cacheline(cl64) == (uint8_t)OMNI_TIER_IDEAL)                                         // | || [A.1.2] S1_CL2  ||
      && (omni_silicon_classify_cacheline(cl128) == (uint8_t)OMNI_TIER_MAX);                                         // | || [A.1.2] S1_CL3  ||
  const bool sm_ok = (omni_silicon_classify_simd(sm8) == (uint8_t)OMNI_TIER_MIN)                                     // | || [A.1.2] S1_SM1  ||
      && (omni_silicon_classify_simd(sm16) == (uint8_t)OMNI_TIER_MIN)                                                // | || [A.1.2] S1_SM2  ||
      && (omni_silicon_classify_simd(sm32) == (uint8_t)OMNI_TIER_IDEAL)                                              // | || [A.1.2] S1_SM3  ||
      && (omni_silicon_classify_simd(sm64) == (uint8_t)OMNI_TIER_MAX)                                                // | || [A.1.2] S1_SM4  ||
      && (omni_silicon_classify_simd(act_sm) != (uint8_t)OMNI_TIER_NULL);                                            // | || [A.1.2] S1_SM5  ||
  const bool slab_ok = (omni_silicon_slab_bytes(cl32) == (uint16_t)OMNI_VAULT_SLAB_BYTES_MIN)                        // | || [A.1.2] S1_SB1  ||
      && (omni_silicon_slab_bytes(cl64) == (uint16_t)OMNI_VAULT_SLAB_BYTES_IDEAL)                                    // | || [A.1.2] S1_SB2  ||
      && (omni_silicon_slab_bytes(cl128) == (uint16_t)OMNI_VAULT_SLAB_BYTES_MAX)                                     // | || [A.1.2] S1_SB3  ||
      && (omni_silicon_slab_records(cl32) == (uint8_t)OMNI_VAULT_SLAB_RECORDS_MIN)                                   // | || [A.1.2] S1_SR1  ||
      && (omni_silicon_slab_records(cl64) == (uint8_t)OMNI_VAULT_SLAB_RECORDS_IDEAL)                                 // | || [A.1.2] S1_SR2  ||
      && (omni_silicon_slab_records(cl128) == (uint8_t)OMNI_VAULT_SLAB_RECORDS_MAX);                                 // | || [A.1.2] S1_SR3  ||
  const bool rb_ok = (omni_silicon_regbank_stride(cl32) == (uint16_t)OMNI_REGBANK_STRIDE_BYTES_MIN)                  // | || [A.1.2] S1_RB1  ||
      && (omni_silicon_regbank_stride(cl64) == (uint16_t)OMNI_REGBANK_STRIDE_BYTES)                                  // | || [A.1.2] S1_RB2  ||
      && (omni_silicon_regbank_stride(cl128) == (uint16_t)OMNI_REGBANK_STRIDE_BYTES)                                 // | || [A.1.2] S1_RB3  ||
      && (omni_silicon_sram_6t_transistors(cl32) == (uint16_t)OMNI_SRAM_6T_PER_MIN_LINE)                             // | || [A.1.2] S1_6T1  ||
      && (omni_silicon_sram_6t_transistors(cl64) == (uint16_t)OMNI_SRAM_6T_PER_WORKSTATION_LINE)                     // | || [A.1.2] S1_6T2  ||
      && (omni_silicon_sram_6t_transistors(cl128) == (uint16_t)OMNI_SRAM_6T_PER_MAX_LINE);                           // | || [A.1.2] S1_6T3  ||
  const enum omnicode_cells_status def_v = omni_cells_validate_cfg(&def_cfg);                                        // | || [A.1.2] S1_CFV  ||
  const enum omnicode_cells_status geom_st = omni_cells_eval_geometry(                                               // | || [A.1.2] S1_GM1  ||
      (uint16_t)OMNI_CHASSIS_IDEAL_CACHELINE, (uint16_t)OMNI_CHASSIS_IDEAL_SIMD);                                    // | || [A.1.2] S1_GM2  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_HL1  ||
      base_ok && (def_v != OMNI_CELLS_HALT) && (geom_st != OMNI_CELLS_HALT), OMNI_CELLS_HALT);                       // | || [A.1.2] S1_HL2  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.1.2] S1_RB1B ||
      !cl_ok || !sm_ok || !slab_ok || !rb_ok                                                                         // | || [A.1.2] S1_RB2B ||
          || (def_v != OMNI_CELLS_PROCEED) || (geom_st == OMNI_CELLS_ROLLBACK),                                      // | || [A.1.2] S1_RB3B ||
      OMNI_CELLS_ROLLBACK);                                                                                          // | || [A.1.2] S1_RB4B ||
  OMNI_CLEAR_IF(                                                                                                     // | || [A.1.2] S1_CL1B ||
      (geom_st == OMNI_CELLS_PROCEED) && (def_cfg.elastic_tier >= (uint8_t)OMNI_TIER_IDEAL)                          // | || [A.1.2] S1_CL2B ||
          && (!injected || allow_injected_proceed),                                                                  // | || [A.1.2] S1_CL3B ||
      OMNI_CELLS_PROCEED);                                                                                           // | || [A.1.2] S1_CL4B ||
  return OMNI_CELLS_AWAIT;                                                                                         // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Poison Traps, Fracture/Over-Tier & Atomic Sinks) | Z=0 NEVER_FAIL ]-+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects 0/0xFF/0xFFFF poison (-2), bad rung/fracture/over-tier (-1), rescue (0) & sink canaries.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 separates HALT, ROLLBACK & AWAIT while keeping tier=0 valid and sinks untouched.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), T4 self_audit() & legacy omni_chassis_cells_self_audit().  | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, AWAIT==0 & sinks clean) | 0=AWAIT (rescue/elastic step hold)   | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (poison trap passed >=0 or mutated caller stack sink)   | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Guard & Legacy Self-Audit Bridge ]------------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT, -1 ROLLBACK & 0 AWAIT traps plus atomic sink guard. @return T4 status. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.2.1] RET_S2  ||
omni_cells_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_cells_cfg_t seed = OMNI_CELLS_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_CELLS_AXIOM_REV;                                                              // | || [A.2.1] REV5    ||
  const uint16_t cl32 = (uint16_t)OMNI_CACHELINE_BYTES_MIN;                                                          // | || [A.2.1] CL32    ||
  const uint16_t cl64 = (uint16_t)OMNI_CACHELINE_BYTES;                                                              // | || [A.2.1] CL64    ||
  const uint16_t cl128 = (uint16_t)OMNI_CACHELINE_BYTES_MAX;                                                         // | || [A.2.1] CL128   ||
  const uint8_t sm8 = (uint8_t)OMNI_SIMD_BYTES_MIN;                                                                  // | || [A.2.1] SM8     ||
  const uint8_t sm16 = (uint8_t)OMNI_SIMD_BYTES_BASE;                                                                // | || [A.2.1] SM16    ||
  const uint8_t sm32 = (uint8_t)OMNI_SIMD_BYTES_IDEAL;                                                               // | || [A.2.1] SM32    ||
  const uint8_t sm64 = (uint8_t)OMNI_SIMD_BYTES_MAX;                                                                 // | || [A.2.1] SM64    ||
  const uint8_t t_min = (uint8_t)OMNI_TIER_MIN;                                                                      // | || [A.2.1] T_MIN   ||
  const uint8_t t_idl = (uint8_t)OMNI_TIER_IDEAL;                                                                    // | || [A.2.1] T_IDL   ||
  const uint8_t t_max = (uint8_t)OMNI_TIER_MAX;                                                                      // | || [A.2.1] T_MAX   ||
  omnicode_cells_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_cells_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_cells_source_t guard_src = OMNI_CELLS_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_cells_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_cells_cfg_t psn_rev;                                                                                      // | || [A.2.1] PR_DCL  ||
  omnicode_cells_cfg_t psn_cl;                                                                                       // | || [A.2.1] PC_DCL  ||
  omnicode_cells_cfg_t psn_sm;                                                                                       // | || [A.2.1] PS_DCL  ||
  omnicode_cells_cfg_t psn_tr;                                                                                       // | || [A.2.1] PT_DCL  ||
  omnicode_cells_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_cells_cfg_t bad_cl;                                                                                       // | || [A.2.1] BC_DCL  ||
  omnicode_cells_cfg_t bad_sm;                                                                                       // | || [A.2.1] BS_DCL  ||
  omnicode_cells_cfg_t bad_tr;                                                                                       // | || [A.2.1] BT_DCL  ||
  omnicode_cells_cfg_t split_cfg;                                                                                    // | || [A.2.1] SP_DCL  ||
  omnicode_cells_cfg_t ovr_cl;                                                                                       // | || [A.2.1] OC_DCL  ||
  omnicode_cells_cfg_t ovr_sm;                                                                                       // | || [A.2.1] OS_DCL  ||
  omnicode_cells_cfg_t ovr_mx;                                                                                       // | || [A.2.1] OM_DCL  ||
  omnicode_cells_cfg_t rescue_cfg;                                                                                   // | || [A.2.1] RS_DCL  ||
  omnicode_cells_cfg_t min_tr_cfg;                                                                                   // | || [A.2.1] MT_DCL  ||
  omnicode_cells_cfg_t wide_cfg;                                                                                     // | || [A.2.1] WD_DCL  ||
  enum omnicode_cells_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_cells_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_cells_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_cells_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  enum omnicode_cells_status h5;                                                                                     // | || [A.2.1] H5_VAR  ||
  bool psn_fns;                                                                                                      // | || [A.2.1] PSN_FN  ||
  bool rbk_a;                                                                                                        // | || [A.2.1] RBK_A   ||
  bool rbk_b;                                                                                                        // | || [A.2.1] RBK_B   ||
  bool awt_ok;                                                                                                       // | || [A.2.1] AWT_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.cacheline_bytes = 0U;                                                        // | || [A.2.1] ZV_1    ||
  zero_void.simd_bytes = 0U; zero_void.elastic_tier = 0U;                                                            // | || [A.2.1] ZV_2    ||
  psn_rev.version_tag = OMNI_CELLS_VOID_REV32; psn_rev.cacheline_bytes = cl64;                                       // | || [A.2.1] PR_1    ||
  psn_rev.simd_bytes = sm32; psn_rev.elastic_tier = t_idl;                                                           // | || [A.2.1] PR_2    ||
  psn_cl.version_tag = rev5; psn_cl.cacheline_bytes = OMNI_CELLS_VOID_U16;                                           // | || [A.2.1] PC_1    ||
  psn_cl.simd_bytes = sm32; psn_cl.elastic_tier = t_idl;                                                             // | || [A.2.1] PC_2    ||
  psn_sm.version_tag = rev5; psn_sm.cacheline_bytes = cl64;                                                          // | || [A.2.1] PS_1    ||
  psn_sm.simd_bytes = OMNI_CELLS_VOID_U8; psn_sm.elastic_tier = t_idl;                                               // | || [A.2.1] PS_2    ||
  psn_tr.version_tag = rev5; psn_tr.cacheline_bytes = cl64;                                                          // | || [A.2.1] PT_1    ||
  psn_tr.simd_bytes = sm32; psn_tr.elastic_tier = OMNI_CELLS_VOID_U8;                                                // | || [A.2.1] PT_2    ||
  stale_cfg.version_tag = OMNI_CELLS_STALE_REV4; stale_cfg.cacheline_bytes = cl64;                                   // | || [A.2.1] ST_1    ||
  stale_cfg.simd_bytes = sm32; stale_cfg.elastic_tier = t_idl;                                                       // | || [A.2.1] ST_2    ||
  bad_cl.version_tag = rev5; bad_cl.cacheline_bytes = OMNI_CELLS_BAD_CL48;                                           // | || [A.2.1] BC_1    ||
  bad_cl.simd_bytes = sm32; bad_cl.elastic_tier = t_idl;                                                             // | || [A.2.1] BC_2    ||
  bad_sm.version_tag = rev5; bad_sm.cacheline_bytes = cl64;                                                          // | || [A.2.1] BS_1    ||
  bad_sm.simd_bytes = OMNI_CELLS_BAD_SIMD24; bad_sm.elastic_tier = t_idl;                                            // | || [A.2.1] BS_2    ||
  bad_tr.version_tag = rev5; bad_tr.cacheline_bytes = cl64;                                                          // | || [A.2.1] BT_1    ||
  bad_tr.simd_bytes = sm32; bad_tr.elastic_tier = OMNI_CELLS_BAD_TIER3;                                              // | || [A.2.1] BT_2    ||
  split_cfg.version_tag = rev5; split_cfg.cacheline_bytes = cl32;                                                    // | || [A.2.1] SP_1    ||
  split_cfg.simd_bytes = sm64; split_cfg.elastic_tier = t_min;                                                       // | || [A.2.1] SP_2    ||
  ovr_cl.version_tag = rev5; ovr_cl.cacheline_bytes = cl32;                                                          // | || [A.2.1] OC_1    ||
  ovr_cl.simd_bytes = sm32; ovr_cl.elastic_tier = t_idl;                                                             // | || [A.2.1] OC_2    ||
  ovr_sm.version_tag = rev5; ovr_sm.cacheline_bytes = cl64;                                                          // | || [A.2.1] OS_1    ||
  ovr_sm.simd_bytes = sm16; ovr_sm.elastic_tier = t_idl;                                                             // | || [A.2.1] OS_2    ||
  ovr_mx.version_tag = rev5; ovr_mx.cacheline_bytes = cl64;                                                          // | || [A.2.1] OM_1    ||
  ovr_mx.simd_bytes = sm32; ovr_mx.elastic_tier = t_max;                                                             // | || [A.2.1] OM_2    ||
  rescue_cfg.version_tag = rev5; rescue_cfg.cacheline_bytes = cl32;                                                  // | || [A.2.1] RS_1    ||
  rescue_cfg.simd_bytes = sm8; rescue_cfg.elastic_tier = t_min;                                                      // | || [A.2.1] RS_2    ||
  min_tr_cfg.version_tag = rev5; min_tr_cfg.cacheline_bytes = cl64;                                                  // | || [A.2.1] MT_1    ||
  min_tr_cfg.simd_bytes = sm32; min_tr_cfg.elastic_tier = t_min;                                                     // | || [A.2.1] MT_2    ||
  wide_cfg.version_tag = rev5; wide_cfg.cacheline_bytes = cl128;                                                     // | || [A.2.1] WD_1    ||
  wide_cfg.simd_bytes = sm64; wide_cfg.elastic_tier = t_max;                                                         // | || [A.2.1] WD_2    ||
  h1 = omni_cells_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_cells_resolve_cfg(&psn_rev, &guard_cfg, &guard_src);                                                     // | || [A.2.1] RUN_H2  ||
  h3 = omni_cells_protocol_status(&psn_cl);                                                                          // | || [A.2.1] RUN_H3  ||
  h4 = omni_cells_resolve_cfg(&psn_sm, &guard_cfg, &guard_src);                                                      // | || [A.2.1] RUN_H4  ||
  h5 = omni_cells_resolve_cfg(&psn_tr, OMNI_NULL, &guard_src);                                                       // | || [A.2.1] RUN_H5  ||
  psn_fns = (omni_cells_eval_cacheline(0U) == OMNI_CELLS_HALT)                                                       // | || [A.2.1] PF_1    ||
      && (omni_cells_eval_cacheline(OMNI_CELLS_VOID_U16) == OMNI_CELLS_HALT)                                         // | || [A.2.1] PF_2    ||
      && (omni_cells_eval_simd(0U) == OMNI_CELLS_HALT)                                                               // | || [A.2.1] PF_3    ||
      && (omni_cells_eval_simd((uint16_t)OMNI_CELLS_VOID_U8) == OMNI_CELLS_HALT)                                     // | || [A.2.1] PF_4    ||
      && (omni_cells_eval_geometry(cl64, OMNI_CELLS_VOID_U16) == OMNI_CELLS_HALT)                                    // | || [A.2.1] PF_5    ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_VOID_U16) == (uint8_t)OMNI_TIER_NULL)                           // | || [A.2.1] PF_6    ||
      && (omni_silicon_classify_simd(OMNI_CELLS_VOID_U16) == (uint8_t)OMNI_TIER_NULL)                                // | || [A.2.1] PF_7    ||
      && (omni_silicon_slab_bytes(OMNI_CELLS_VOID_U16) == 0U)                                                        // | || [A.2.1] PF_8    ||
      && (omni_silicon_slab_records(OMNI_CELLS_VOID_U16) == 0U)                                                      // | || [A.2.1] PF_9    ||
      && (omni_silicon_regbank_stride(OMNI_CELLS_VOID_U16) == 0U)                                                    // | || [A.2.1] PF_10   ||
      && (omni_silicon_sram_6t_transistors(OMNI_CELLS_VOID_U16) == 0U);                                              // | || [A.2.1] PF_11   ||
  rbk_a = (omni_cells_validate_cfg(OMNI_NULL) == OMNI_CELLS_ROLLBACK)                                                // | || [A.2.1] RBK_1   ||
      && (omni_cells_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_CELLS_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_cells_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_cells_resolve_cfg(&bad_cl, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                            // | || [A.2.1] RBK_4   ||
      && (omni_cells_resolve_cfg(&bad_sm, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                            // | || [A.2.1] RBK_5   ||
      && (omni_cells_resolve_cfg(&bad_tr, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK);                           // | || [A.2.1] RBK_6   ||
  rbk_b = (omni_cells_resolve_cfg(&split_cfg, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                        // | || [A.2.1] RBK_7   ||
      && (omni_cells_resolve_cfg(&ovr_cl, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                            // | || [A.2.1] RBK_8   ||
      && (omni_cells_resolve_cfg(&ovr_sm, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                            // | || [A.2.1] RBK_9   ||
      && (omni_cells_resolve_cfg(&ovr_mx, &guard_cfg, &guard_src) == OMNI_CELLS_ROLLBACK)                            // | || [A.2.1] RBK_10  ||
      && (omni_cells_eval_geometry(cl32, (uint16_t)sm64) == OMNI_CELLS_ROLLBACK)                                     // | || [A.2.1] RBK_11  ||
      && (omni_silicon_slab_bytes(OMNI_CELLS_BAD_CL48) == 0U)                                                        // | || [A.2.1] RBK_12  ||
      && (omni_silicon_regbank_stride(OMNI_CELLS_BAD_CL96) == 0U)                                                    // | || [A.2.1] RBK_13  ||
      && !omni_cells_is_valid_tier(OMNI_CELLS_BAD_TIER99);                                                           // | || [A.2.1] RBK_14  ||
  awt_ok = (omni_cells_resolve_cfg(&rescue_cfg, &tmp_cfg, OMNI_NULL) == OMNI_CELLS_AWAIT)                            // | || [A.2.1] AWT_1   ||
      && (omni_cells_resolve_cfg(&min_tr_cfg, &tmp_cfg, OMNI_NULL) == OMNI_CELLS_AWAIT)                              // | || [A.2.1] AWT_2   ||
      && (omni_cells_validate_cfg(&wide_cfg) == OMNI_CELLS_PROCEED)                                                  // | || [A.2.1] AWT_3   ||
      && (omni_cells_protocol_status(OMNI_NULL) == OMNI_CELLS_AWAIT)                                                 // | || [A.2.1] AWT_4   ||
      && (omni_cells_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_CELLS_AWAIT)                                // | || [A.2.1] AWT_5   ||
      && (tmp_cfg.cacheline_bytes == seed.cacheline_bytes)                                                           // | || [A.2.1] AWT_6   ||
      && (tmp_cfg.simd_bytes == seed.simd_bytes);                                                                    // | || [A.2.1] AWT_7   ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.cacheline_bytes == seed.cacheline_bytes)                                                         // | || [A.2.1] SNK_2   ||
      && (guard_cfg.simd_bytes == seed.simd_bytes)                                                                   // | || [A.2.1] SNK_3   ||
      && (guard_cfg.elastic_tier == seed.elastic_tier)                                                               // | || [A.2.1] SNK_4   ||
      && (guard_src == OMNI_CELLS_SRC_DATA);                                                                         // | || [A.2.1] SNK_5   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && psn_fns && (h1 < OMNI_CELLS_AWAIT) && (h2 < OMNI_CELLS_AWAIT)                                       // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_CELLS_AWAIT) && (h4 < OMNI_CELLS_AWAIT) && (h5 < OMNI_CELLS_AWAIT),                          // | || [A.2.1] HLT_C2  ||
      OMNI_CELLS_HALT);                                                                                              // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_CELLS_HALT) || (h2 != OMNI_CELLS_HALT) || (h3 != OMNI_CELLS_HALT)                                  // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_CELLS_HALT) || (h5 != OMNI_CELLS_HALT)                                                      // | || [A.2.1] RBK_C2  ||
          || !rbk_a || !rbk_b || !awt_ok,                                                                            // | || [A.2.1] RBK_C3  ||
      OMNI_CELLS_ROLLBACK);                                                                                          // | || [A.2.1] S2_RBK  ||
  return OMNI_CELLS_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 cells self-audit combining Section 1 & Section 2 via T4 meet. */                        // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.2.1] RET_SA  ||
omni_cells_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_cells_t4_meet(omni_cells_sec1_always_pass(true), omni_cells_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/**
 * @brief Legacy bool self-audit bridge for Floor 1 probe.h, chassis.h & unit tests.
 * @note Everyday: Confirms Floor 0 and cacheline/SIMD/slab/stride rules hold cleanly before mount.
 * @note Systems: Requires Floor 0 sealed baton, sec2=+1 PROCEED and sec1 >= 0 AWAIT.
 * @return True when silicon-cell bounds and poison-trap audits hold cleanly; false on fault/halt.
 */                                                                                                                  // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_chassis_cells_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2.1] FN_LEG  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.2.1] LEG_PM  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.2.1] LEG_PRE ||
      && (pre_m == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK)                                                       // | || [A.2.1] LEG_PMK ||
      && (omni_cells_sec2_never_fail() == OMNI_CELLS_PROCEED)                                                        // | || [A.2.1] LEG_S2  ||
      && (omni_cells_sec1_always_pass(true) >= OMNI_CELLS_AWAIT);                                                  // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Quad Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live cells provenance + cacheline-corridor gating via 4-Signal Quad.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating catches stale config, 0xFFFF poison & bad rungs live.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (64B & >=32B & tier>=1 + SRC_DATA) | 0=AWAIT (OMNI_NULL fallback, 32/128B or tier 0)    | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, bad rung/split/tier) | NULL=HALT (audit fault or poison) | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Cacheline Corridor Gate ]----------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    OMNI_CELLS_IS_CACHELINE_RUNG(OMNI_CHASSIS_IDEAL_CACHELINE)                                                       // | || [A.3.1] WIRE_2A ||
        && OMNI_CELLS_IS_SIMD_RUNG(OMNI_CHASSIS_IDEAL_SIMD)                                                          // | || [A.3.1] WIRE_2B ||
        && (OMNI_CHASSIS_IDEAL_SIMD <= OMNI_CHASSIS_IDEAL_CACHELINE)                                                 // | || [A.3.1] WIRE_2C ||
        && (OMNI_CHASSIS_ELASTIC_TIER <= OMNI_TIER_MAX)                                                              // | || [A.3.1] WIRE_2D ||
        && (OMNI_CELLS_BATON_BIT == OMNI_U_CONST(4)),                                                                // | || [A.3.1] WIRE_2E ||
    chassis_cells_envelope_wire,                                                                                     // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 1 cacheline/SIMD rungs, SIMD<=CL & tier [0..2] must hold @ baton 0x04"                          // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Internal Leaf 2 triad-gate core reusing caller sec2 status & exporting cfg/src 1x. */                     // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_cells_status omni_cells_triad_gate_core_(                                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_cells_cfg_t *probe_cfg,                                                                           // | || [A.3.1] FN_TGC2 ||
    omnicode_cells_source_t caller_src,                                                                              // | || [A.3.1] FN_TCS  ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC4 ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_cells_cfg_t def_cfg = OMNI_CELLS_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_CELLS_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_cells_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_CELLS_SRC_CONFIG, OMNI_CELLS_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                        // | || [A.3.1] SL_OK1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK);                         // | || [A.3.1] SL_OK2  ||
  omnicode_cells_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_cells_source_t src = OMNI_CELLS_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_cells_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(seals_ok && sec2_ok, OMNI_CELLS_HALT);                                                          // | || [A.3.1] S3_HL1  ||
  st = omni_cells_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_CELLS_HALT, OMNI_CELLS_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_CELLS_ROLLBACK, OMNI_CELLS_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    prov_ok = (src == caller_src) && (resolved.version_tag == probe_cfg->version_tag)                                // | || [A.3.1] PRV_D1  ||
        && (resolved.cacheline_bytes == probe_cfg->cacheline_bytes)                                                  // | || [A.3.1] PRV_D2  ||
        && (resolved.simd_bytes == probe_cfg->simd_bytes)                                                            // | || [A.3.1] PRV_D3  ||
        && (resolved.elastic_tier == probe_cfg->elastic_tier);                                                       // | || [A.3.1] PRV_D4  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.cacheline_bytes == def_cfg.cacheline_bytes)                                                     // | || [A.3.1] PRV_F2  ||
        && (resolved.simd_bytes == def_cfg.simd_bytes)                                                               // | || [A.3.1] PRV_F3  ||
        && (resolved.elastic_tier == def_cfg.elastic_tier);                                                          // | || [A.3.1] PRV_F4  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_CELLS_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_CELLS_PROCEED, OMNI_CELLS_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_CELLS_PROCEED, OMNI_CELLS_PROCEED, OMNI_CELLS_AWAIT);                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 2's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed cells policy card (OMNI_NULL selects fallback card).
 * @return PROCEED (+1 64B ideal active), AWAIT (0 fallback/elastic/MIN), -1, or -2 HALT.
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.3.1] RET_TG  ||
omni_cells_triad_gate(const omnicode_cells_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_cells_sec2_never_fail() == OMNI_CELLS_PROCEED);                                         // | || [A.3.1] TG_S2   ||
  return omni_cells_triad_gate_core_(probe_cfg, OMNI_CELLS_SRC_DATA, sec2_ok,                                        // | || [A.3.1] TG_CA1  ||
      (omnicode_cells_cfg_t *)OMNI_NULL, (omnicode_cells_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live silicon-cells assertions to omni_cells_triad_gate(). */                   // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.3.1] RET_S3  ||
omni_cells_sec3_assertions(const omnicode_cells_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_cells_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/**
 * @brief Legacy int cacheline triad gate delegating to quad-state omni_cells_eval_cacheline().
 * @param[in] line_bytes Target CPU L1/L2 cache line width (0/0xFF/0xFFFF halt, non-rung rollback).
 * @return +1 (64B ideal), 0 (32/128B await), -1 (non-rung rollback), or -2 (halt/audit error).
 */                                                                                                                  // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_chassis_cells_triad_gate(uint16_t line_bytes) OMNI_NOEXCEPT {                  // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_cells_self_audit(), (int)OMNI_CELLS_HALT);                                         // | || [A.3.1] LTG_HLT ||
  return (int)omni_cells_eval_cacheline(line_bytes);                                                               // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Cacheline/SIMD Edges & DAR_MAP | Z=0 EMERGENCE ]------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes off-by-one cacheline/SIMD cuts, geometry/meet laws, 4-state triad_gate & DAR_MAP pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Uncaught 31/33/48/63/65/127/129B line or SIMD drift fractures Vault slabs & RegBank strides upward. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_cells_edge_probe(); A.4.2 binds DAR_MAP to error_codes/chassis.toml.     | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (all CL/SIMD cuts + geometry/meet laws + 4-state gates clear) | 0=AWAIT (elastic hold)  | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (edge/clamp/fracture skew) | NULL=HALT (0xFFFF poison bypassed 1-up triad_gate)        | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Off-by-One Cacheline/SIMD Cuts, Geometry/Lattice & 1-Layer-Up Convergence Probe ]------------------ | || [A.4.1] EDGE    ||
/** @brief Probe CL/SIMD off-by-one cuts, geometry/fracture, t4_meet & 4-state triad edges. */                       // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.4.1] RET_EDG ||
omni_cells_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_CELLS_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const uint16_t cl32 = (uint16_t)OMNI_CACHELINE_BYTES_MIN;                                                          // | || [A.4.1] CL32    ||
  const uint16_t cl64 = (uint16_t)OMNI_CACHELINE_BYTES;                                                              // | || [A.4.1] CL64    ||
  const uint16_t cl128 = (uint16_t)OMNI_CACHELINE_BYTES_MAX;                                                         // | || [A.4.1] CL128   ||
  const uint16_t idl_cl = (uint16_t)OMNI_CHASSIS_IDEAL_CACHELINE;                                                    // | || [A.4.1] IDL_CL  ||
  const uint16_t idl_sm = (uint16_t)OMNI_CHASSIS_IDEAL_SIMD;                                                         // | || [A.4.1] IDL_SM  ||
  const uint8_t t_nl = (uint8_t)OMNI_TIER_NULL;                                                                      // | || [A.4.1] T_NL    ||
  const omnicode_cells_cfg_t act_cfg = OMNI_CELLS_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const bool act_idl = (act_cfg.elastic_tier >= (uint8_t)OMNI_TIER_IDEAL);                                           // | || [A.4.1] ACT_IDL ||
  const enum omnicode_cells_status exp_act = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_A1  ||
      act_idl, OMNI_CELLS_PROCEED, OMNI_CELLS_AWAIT);                                                                // | || [A.4.1] EXP_A2  ||
  omnicode_cells_cfg_t rescue_cfg;                                                                                   // | || [A.4.1] RS_CF   ||
  omnicode_cells_cfg_t bad_cfg;                                                                                      // | || [A.4.1] BAD_CF  ||
  omnicode_cells_cfg_t psn_cfg;                                                                                      // | || [A.4.1] PSN_CF  ||
  enum omnicode_cells_status psn_st;                                                                                 // | || [A.4.1] PSN_ST  ||
  bool cl_edg;                                                                                                       // | || [A.4.1] CL_EDG  ||
  bool sm_edg;                                                                                                       // | || [A.4.1] SM_EDG  ||
  bool geo_ok;                                                                                                       // | || [A.4.1] GEO_OK  ||
  bool gran_ok;                                                                                                      // | || [A.4.1] GRN_OK  ||
  uint64_t sect_out = 0U;                                                                                            // | || [A.4.1] SCT_OUT ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] GAT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  rescue_cfg.version_tag = rev5; rescue_cfg.cacheline_bytes = cl32;                                                  // | || [A.4.1] RS_1    ||
  rescue_cfg.simd_bytes = (uint8_t)OMNI_SIMD_BYTES_MIN;                                                              // | || [A.4.1] RS_2    ||
  rescue_cfg.elastic_tier = (uint8_t)OMNI_TIER_MIN;                                                                  // | || [A.4.1] RS_3    ||
  bad_cfg.version_tag = rev5; bad_cfg.cacheline_bytes = OMNI_CELLS_BAD_CL48;                                         // | || [A.4.1] BD_1    ||
  bad_cfg.simd_bytes = OMNI_CELLS_BAD_SIMD24; bad_cfg.elastic_tier = OMNI_CELLS_BAD_TIER3;                           // | || [A.4.1] BD_2    ||
  psn_cfg.version_tag = rev5; psn_cfg.cacheline_bytes = OMNI_CELLS_VOID_U16;                                         // | || [A.4.1] PS_1    ||
  psn_cfg.simd_bytes = (uint8_t)OMNI_SIMD_BYTES_IDEAL;                                                               // | || [A.4.1] PS_2    ||
  psn_cfg.elastic_tier = (uint8_t)OMNI_TIER_IDEAL;                                                                   // | || [A.4.1] PS_3    ||
  cl_edg = (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL16) == t_nl)                                            // | || [A.4.1] CE_16   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL31) == t_nl)                                              // | || [A.4.1] CE_31   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL33) == t_nl)                                              // | || [A.4.1] CE_33   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL48) == t_nl)                                              // | || [A.4.1] CE_48   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL63) == t_nl)                                              // | || [A.4.1] CE_63   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL65) == t_nl)                                              // | || [A.4.1] CE_65   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL96) == t_nl)                                              // | || [A.4.1] CE_96   ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL127) == t_nl)                                             // | || [A.4.1] CE_127  ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL129) == t_nl)                                             // | || [A.4.1] CE_129  ||
      && (omni_silicon_classify_cacheline(OMNI_CELLS_BAD_CL256) == t_nl)                                             // | || [A.4.1] CE_256  ||
      && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL31) == OMNI_CELLS_ROLLBACK)                                     // | || [A.4.1] EV_31   ||
      && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL65) == OMNI_CELLS_ROLLBACK)                                     // | || [A.4.1] EV_65   ||
      && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL129) == OMNI_CELLS_ROLLBACK)                                    // | || [A.4.1] EV_129  ||
      && (omni_silicon_slab_records(OMNI_CELLS_BAD_CL63) == 0U)                                                      // | || [A.4.1] SR_63   ||
      && (omni_silicon_sram_6t_transistors(OMNI_CELLS_BAD_CL127) == 0U)                                              // | || [A.4.1] S6_127  ||
      && omni_is_pow2_u32((uint32_t)cl32) && omni_is_pow2_u32((uint32_t)cl64)                                        // | || [A.4.1] CL_PW1  ||
      && omni_is_pow2_u32((uint32_t)cl128) && !omni_is_pow2_u32((uint32_t)OMNI_CELLS_BAD_CL48)                       // | || [A.4.1] CL_PW2  ||
      && (omni_ctz32((uint32_t)cl32) == (uint8_t)OMNI_CELLS_SHIFT_CL32)                                              // | || [A.4.1] CL_CT1  ||
      && (omni_ctz32((uint32_t)cl64) == (uint8_t)OMNI_CELLS_SHIFT_CL64)                                              // | || [A.4.1] CL_CT2  ||
      && (omni_ctz32((uint32_t)cl128) == (uint8_t)OMNI_CELLS_SHIFT_CL128);                                           // | || [A.4.1] CL_CT3  ||
  sm_edg = (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD4) == t_nl)                                      // | || [A.4.1] SE_4    ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD7) == t_nl)                                        // | || [A.4.1] SE_7    ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD9) == t_nl)                                        // | || [A.4.1] SE_9    ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD15) == t_nl)                                       // | || [A.4.1] SE_15   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD17) == t_nl)                                       // | || [A.4.1] SE_17   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD24) == t_nl)                                       // | || [A.4.1] SE_24   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD31) == t_nl)                                       // | || [A.4.1] SE_31   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD33) == t_nl)                                       // | || [A.4.1] SE_33   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD48) == t_nl)                                       // | || [A.4.1] SE_48   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD63) == t_nl)                                       // | || [A.4.1] SE_63   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD65) == t_nl)                                       // | || [A.4.1] SE_65   ||
      && (omni_silicon_classify_simd((uint16_t)OMNI_CELLS_BAD_SIMD128) == t_nl)                                      // | || [A.4.1] SE_128  ||
      && (omni_cells_eval_simd((uint16_t)OMNI_CELLS_BAD_SIMD7) == OMNI_CELLS_ROLLBACK)                               // | || [A.4.1] SV_7    ||
      && (omni_cells_eval_simd((uint16_t)OMNI_CELLS_BAD_SIMD33) == OMNI_CELLS_ROLLBACK)                              // | || [A.4.1] SV_33   ||
      && (omni_cells_eval_simd((uint16_t)OMNI_CELLS_BAD_SIMD128) == OMNI_CELLS_ROLLBACK)                             // | || [A.4.1] SV_128  ||
      && omni_is_pow2_u32((uint32_t)OMNI_SIMD_BYTES_MIN)                                                             // | || [A.4.1] SM_PW1  ||
      && omni_is_pow2_u32((uint32_t)OMNI_SIMD_BYTES_BASE)                                                            // | || [A.4.1] SM_PW2  ||
      && omni_is_pow2_u32((uint32_t)OMNI_SIMD_BYTES_IDEAL)                                                           // | || [A.4.1] SM_PW3  ||
      && omni_is_pow2_u32((uint32_t)OMNI_SIMD_BYTES_MAX)                                                             // | || [A.4.1] SM_PW4  ||
      && !omni_is_pow2_u32((uint32_t)OMNI_CELLS_BAD_SIMD24)                                                          // | || [A.4.1] SM_NPW  ||
      && (omni_ctz32((uint32_t)OMNI_SIMD_BYTES_MIN) == (uint8_t)OMNI_CELLS_SHIFT_SIMD8)                              // | || [A.4.1] SM_CT1  ||
      && (omni_ctz32((uint32_t)OMNI_SIMD_BYTES_BASE) == (uint8_t)OMNI_CELLS_SHIFT_SIMD16)                            // | || [A.4.1] SM_CT2  ||
      && (omni_ctz32((uint32_t)OMNI_SIMD_BYTES_IDEAL) == (uint8_t)OMNI_CELLS_SHIFT_CL32)                             // | || [A.4.1] SM_CT3  ||
      && (omni_ctz32((uint32_t)OMNI_SIMD_BYTES_MAX) == (uint8_t)OMNI_CELLS_SHIFT_CL64);                              // | || [A.4.1] SM_CT4  ||
  geo_ok = (omni_cells_eval_geometry(idl_cl, idl_sm) == OMNI_CELLS_PROCEED)                                          // | || [A.4.1] GE_IDL  ||
      && (omni_cells_eval_geometry(cl32, (uint16_t)OMNI_SIMD_BYTES_MAX) == OMNI_CELLS_ROLLBACK)                      // | || [A.4.1] GE_SPL  ||
      && (omni_cells_eval_geometry(cl64, (uint16_t)OMNI_CELLS_BAD_SIMD128) == OMNI_CELLS_ROLLBACK)                   // | || [A.4.1] GE_128  ||
      && (omni_cells_eval_geometry(OMNI_CELLS_VOID_U16, idl_sm) == OMNI_CELLS_HALT)                                  // | || [A.4.1] GE_VCL  ||
      && (omni_cells_eval_geometry(cl128, OMNI_CELLS_VOID_U16) == OMNI_CELLS_HALT);                                  // | || [A.4.1] GE_VSM  ||
  gran_ok = omni_cell_is_valid_page_granule((uint64_t)OMNI_CELL_PAGE_4K)                                             // | || [A.4.1] GR_4K   ||
      && omni_cell_is_valid_page_granule((uint64_t)OMNI_CELL_PAGE_16K)                                               // | || [A.4.1] GR_16K  ||
      && omni_cell_is_valid_page_granule((uint64_t)OMNI_CELL_PAGE_64K)                                               // | || [A.4.1] GR_64K  ||
      && omni_cell_is_valid_page_granule((uint64_t)OMNI_CELL_HUGEPAGE_2M)                                            // | || [A.4.1] GR_2M   ||
      && omni_cell_is_valid_page_granule((uint64_t)OMNI_CELL_HUGEPAGE_1G)                                            // | || [A.4.1] GR_1G   ||
      && !omni_cell_is_valid_page_granule(0U)                                                                        // | || [A.4.1] GR_BD0  ||
      && !omni_cell_is_valid_page_granule(OMNI_CELLS_BAD_PG8K)                                                       // | || [A.4.1] GR_BD8  ||
      && omni_cell_bytes_to_sectors_ceil(OMNI_CELLS_PROBE_513, &sect_out)                                            // | || [A.4.1] GR_513  ||
      && (sect_out == OMNI_CELLS_EXPECT_2_SECTORS)                                                                   // | || [A.4.1] GR_SC2  ||
      && !omni_cell_bytes_to_sectors_ceil(                                                                           // | || [A.4.1] GR_NL1  ||
          (uint64_t)OMNI_SECTOR_SIZE_BYTES, (uint64_t *)OMNI_NULL)                                                   // | || [A.4.1] GR_NL2  ||
      && omni_cell_bytes_to_pages_4k_ceil((uint64_t)OMNI_CELL_PAGE_4K + 1U, &sect_out)                               // | || [A.4.1] GR_PG1  ||
      && (sect_out == OMNI_CELLS_EXPECT_2_SECTORS)                                                                   // | || [A.4.1] GR_PG2  ||
      && omni_cell_bytes_to_vault_records_ceil((uint64_t)OMNI_CELLS_AXIOM_SLAB_IDEAL, &sect_out)                     // | || [A.4.1] GR_VR1  ||
      && (sect_out == (uint64_t)OMNI_VAULT_SLAB_RECORDS_IDEAL);                                                      // | || [A.4.1] GR_VR2  ||
  meet_ok = (omni_cells_t4_meet(OMNI_CELLS_PROCEED, OMNI_CELLS_HALT) == OMNI_CELLS_HALT)                             // | || [A.4.1] M_HLT   ||
      && (omni_cells_t4_meet(OMNI_CELLS_AWAIT, OMNI_CELLS_ROLLBACK) == OMNI_CELLS_ROLLBACK)                          // | || [A.4.1] M_RBK   ||
      && (omni_cells_t4_meet(OMNI_CELLS_PROCEED, OMNI_CELLS_AWAIT) == OMNI_CELLS_AWAIT)                              // | || [A.4.1] M_AWT   ||
      && (omni_cells_t4_meet(OMNI_CELLS_PROCEED, OMNI_CELLS_PROCEED) == OMNI_CELLS_PROCEED);                         // | || [A.4.1] M_PRD   ||
  {                                                                                                                  // | || [A.4.1] TG_BLK  ||
    omnicode_cells_cfg_t *const n_cfg = (omnicode_cells_cfg_t *)OMNI_NULL;                                           // | || [A.4.1] N_CFG   ||
    omnicode_cells_source_t *const n_src = (omnicode_cells_source_t *)OMNI_NULL;                                     // | || [A.4.1] N_SRC   ||
    psn_st = omni_cells_triad_gate_core_(&psn_cfg, OMNI_CELLS_SRC_DATA, true, n_cfg, n_src);                         // | || [A.4.1] RUN_PSN ||
    OMNI_TRIPWIRE_GATE(psn_st == OMNI_CELLS_HALT, OMNI_CELLS_HALT);                                                  // | || [A.4.1] EDG_HLT ||
    gate_ok =                                                                                                        // | || [A.4.1] G_OPN   ||
        (omni_cells_triad_gate_core_(&act_cfg, OMNI_CELLS_SRC_DATA, true, n_cfg, n_src) == exp_act)                  // | || [A.4.1] G_ACT   ||
        && (omni_cells_triad_gate_core_(OMNI_NULL, OMNI_CELLS_SRC_DATA, true, n_cfg, n_src)                          // | || [A.4.1] G_NUL1  ||
            == OMNI_CELLS_AWAIT)                                                                                     // | || [A.4.1] G_NUL2  ||
        && (omni_cells_triad_gate_core_(&rescue_cfg, OMNI_CELLS_SRC_DATA, true, n_cfg, n_src)                        // | || [A.4.1] G_RS1   ||
            == OMNI_CELLS_AWAIT)                                                                                     // | || [A.4.1] G_RS2   ||
        && (omni_cells_triad_gate_core_(&bad_cfg, OMNI_CELLS_SRC_DATA, true, n_cfg, n_src)                           // | || [A.4.1] G_BAD1  ||
            == OMNI_CELLS_ROLLBACK)                                                                                  // | || [A.4.1] G_BAD2  ||
        && (omni_cells_triad_gate_core_(OMNI_NULL, OMNI_CELLS_SRC_DATA, false, n_cfg, n_src)                         // | || [A.4.1] G_S2F1  ||
            == OMNI_CELLS_HALT)                                                                                      // | || [A.4.1] G_S2F2  ||
        && (omni_cells_eval_cacheline(idl_cl) == OMNI_CELLS_PROCEED)                                                 // | || [A.4.1] LG_IDL  ||
        && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL48) == OMNI_CELLS_ROLLBACK)                                   // | || [A.4.1] LG_48   ||
        && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL96) == OMNI_CELLS_ROLLBACK)                                   // | || [A.4.1] LG_96   ||
        && (omni_cells_eval_cacheline(0U) == OMNI_CELLS_HALT)                                                        // | || [A.4.1] LG_0    ||
        && (omni_cells_eval_cacheline(OMNI_CELLS_VOID_U16) == OMNI_CELLS_HALT);                                      // | || [A.4.1] LG_FFFF ||
  }                                                                                                                  // | || [A.4.1] TG_END  ||
  all_ok = cl_edg && sm_edg && geo_ok && gran_ok && meet_ok && gate_ok;                                              // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_CELLS_PROCEED, OMNI_CELLS_ROLLBACK);                                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=cells.h:O.3..O.4    | res=R20 | code=T0.F1.CELLS.ERR_VOID_OR_POISON_CFG | 0xFF      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=cells.h:B.1..B.2    | res=R10 | code=T0.F1.CELLS.ERR_SLAB_6T_OR_SEAL | 0xF3         | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=cells.h:resolve     | res=R15 | code=T0.F1.CELLS.ERR_CACHELINE_OR_SIMD_OOB | 0xF9   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=probe.h+chassis.h   | res=R5  | code=T0.F1.CELLS.ERR_NULL_CFG_OR_SINK | 0xF4        | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_cells_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI cells control state into its corresponding CPI- clarity signal. */                        // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_cells_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_cells_si_to_cpi(enum omnicode_cells_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CELLS_PROCEED, OMNI_CELLS_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CELLS_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_CELLS_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CELLS_ROLLBACK, OMNI_CELLS_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_CELLS_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI cells control rail value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.5.1] RET_C2S ||
omni_cells_cpi_to_si(enum omnicode_cells_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_CELLS_CPI_CLEAR, OMNI_CELLS_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_CELLS_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_CELLS_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_CELLS_CPI_THROW, OMNI_CELLS_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_CELLS_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_cells_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_cells_macro_from_ground(enum omnicode_cells_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_CELLS_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CELLS_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_CELLS_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_cells_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Floor 0 0xFF seal on CPI- rail. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_cells_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_cells_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK);                         // | || [A.5.1] MAC_UP2 ||
  enum omnicode_cells_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_cells_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CELLS_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_cells_t4_meet(omni_cells_sec2_never_fail(), omni_cells_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_cells_t4_meet(omni_cells_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_cells_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 cells proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [A.5.1] RET_VRD ||
omni_cells_audit_verdict(const omnicode_cells_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK);                         // | || [A.5.1] VRD_UP2 ||
  const enum omnicode_cells_status s1 =                                                                              // | || [A.5.1] RUN_S1A ||
      OMNI_CATCH_OR(up_ok, omni_cells_sec1_always_pass(true), OMNI_CELLS_HALT);                                      // | || [A.5.1] RUN_S1B ||
  const enum omnicode_cells_status s2 = omni_cells_sec2_never_fail();                                                // | || [A.5.1] RUN_S2  ||
  const bool sa_ok = (omni_cells_t4_meet(s1, s2) >= OMNI_CELLS_AWAIT);                                               // | || [A.5.1] RUN_SA  ||
  const enum omnicode_cells_status s3 = omni_cells_triad_gate_core_(                                                 // | || [A.5.1] RUN_S30 ||
      cfg, OMNI_CELLS_SRC_DATA, sa_ok,                                                                               // | || [A.5.1] RUN_S3A ||
      (omnicode_cells_cfg_t *)OMNI_NULL, (omnicode_cells_source_t *)OMNI_NULL);                                      // | || [A.5.1] RUN_S3B ||
  const enum omnicode_cells_status s4 = omni_cells_edge_probe();                                                     // | || [A.5.1] RUN_S4  ||
  const enum omnicode_cells_status gnd = omni_cells_t4_meet(s1, omni_cells_t4_meet(s2, s4));                         // | || [A.5.1] RUN_GN  ||
  const enum omnicode_cells_cpi_signal mc =                                                                          // | || [A.5.1] RUN_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_cells_macro_from_ground(gnd), OMNI_CELLS_CPI_TRIP);                                  // | || [A.5.1] RUN_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_cells_t4_meet(omni_cells_cpi_to_si(mc), s3), OMNI_CELLS_HALT);                  // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves cacheline rungs, SIMD lanes, 9-line Vault slabs & RegBank strides reject poison : || [A.6] HUMAN     ||
// ||   :   or split-line claims without touching caller memory before Block 5 passes Leaf 2's 0x04 baton forward.      : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [CELLS] 4x4 state-machine bench pinning 9 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, Macro CPI- clarity & DAR_MAP error pointers.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=chassis | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | role=header_abi | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [class]  c_header  : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing (`PLAY->PROJECT->RECORD->COMMIT`).| || [C.0] CLASS     ||
// || | - [C.1]    [PLAY] [EXEC] : 20B Flight Card (`omni_cells_flight_card`), Sandwich `execute` & `is_ready` (0x04).  | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT] : 4 safe-stop T4 exits (`+1..NULL`) + double_rail `CPI- <-> -SI` & triple_rail walk.       | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]  : `PROOF_CARD`, ASM-safe `OMNI_CHASSIS_CELLS_HEADER_ID`/`SEALED` & `extern "C"` closure.   | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]  : Commit Gate Law (baton `0x04` pass_on/rest; zero-mutate refusal) & 20-key contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS] : Dual-Audience WHY, 4 Twin-Rail state witnesses, Triadic 3rd Key & EOF include guard.     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 20B Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]-----------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, Sandwich-Effect `omni_cells_execute()` & `omni_cells_is_ready()` probe.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Routes Closing -> Audit -> Body so zero poison or fractured cell geometry ever touches caller RAM.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & 0xFF prelude pre-resolve.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_cells_status omni_cells_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_cells_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_cells_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_cells_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_cells_cfg_t res_cfg = OMNI_CELLS_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_cells_source_t res_src = OMNI_CELLS_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t pre_seal = (uint32_t)OMNI_PRELUDE_SEALED;                                                           // | || [C.1.1] PRE_SL  ||
  const uint32_t pre_mask = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                      // | || [C.1.1] PRE_MK  ||
  const bool up_ok = (pre_seal != 0U)                                                                                // | || [C.1.1] UP_OK1  ||
      && (pre_mask == (uint32_t)OMNI_CELLS_UPSTREAM_PRELUDE_MASK);                                                   // | || [C.1.1] UP_OK2  ||
  enum omnicode_cells_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_cells_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_cells_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_cells_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_cells_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_cells_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_cells_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_cells_sec1_always_pass(true), OMNI_CELLS_HALT);                                     // | || [C.1.1] RUN_S1  ||
  s2 = omni_cells_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_cells_triad_gate_core_(                                                                                  // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, omni_cells_t4_meet(s1, s2) >= OMNI_CELLS_AWAIT, &res_cfg, &res_src);                          // | || [C.1.1] RUN_S3B ||
  s4 = omni_cells_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_cells_macro_from_ground(omni_cells_t4_meet(s1, omni_cells_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_CELLS_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  macro_st = omni_cells_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_cells_t4_meet(macro_st, s3), OMNI_CELLS_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_cells_t4_meet(final_st, OMNI_CELLS_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CELLS_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CELLS_BATON_BIT;                                                                      // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CELLS_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->slab_bytes = omni_silicon_slab_bytes(res_cfg.cacheline_bytes);                                           // | || [C.1.1] ST_SLB  ||
  out_card->cacheline_bytes = (uint8_t)res_cfg.cacheline_bytes;                                                      // | || [C.1.1] ST_CLB  ||
  out_card->simd_bytes = res_cfg.simd_bytes;                                                                         // | || [C.1.1] ST_SMB  ||
  out_card->cacheline_tier = omni_silicon_classify_cacheline(res_cfg.cacheline_bytes);                               // | || [C.1.1] ST_CLT  ||
  out_card->simd_tier = omni_silicon_classify_simd((uint16_t)res_cfg.simd_bytes);                                    // | || [C.1.1] ST_SMT  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 2 20B Flight Card preserving explicit 2-bit caller provenance (0..3). */                    // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [C.1.1] RET_FCF ||
omni_cells_flight_card_from(                                                                                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_cells_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCF2 ||
    omnicode_cells_source_t caller_src,                                                                              // | || [C.1.1] FN_FCF3 ||
    omnicode_cells_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_cells_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FCF_DL1 ||
      (omnicode_cells_cfg_t *)OMNI_NULL, (omnicode_cells_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0xFF seal. */                     // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [C.1.1] RET_FC  ||
omni_cells_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_cells_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_cells_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_cells_flight_card_from(cfg, OMNI_CELLS_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving explicit 2-bit caller provenance (0..3). */                       // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [C.1.1] RET_EXF ||
omni_cells_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_cells_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_cells_source_t caller_src,                                                                              // | || [C.1.1] FN_EF2B ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF3  ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF4  ||
    omnicode_cells_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_cells_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_cells_cfg_t res_cfg = OMNI_CELLS_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_cells_source_t res_src = OMNI_CELLS_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_cells_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_cells_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_cells_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CELLS_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_cells_t4_meet(card_st, OMNI_CELLS_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_CELLS_HALT, OMNI_CELLS_ROLLBACK);                           // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_cells_status                                                              // | || [C.1.1] RET_EX  ||
omni_cells_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_cells_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_cells_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_cells_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_cells_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_cells_execute_from(cfg, OMNI_CELLS_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x04 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_cells_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_cells_cfg_t act_cfg = OMNI_CELLS_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_cells_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_cells_status st = omni_cells_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CELLS_AWAIT) && (card.slab_bytes >= (uint16_t)OMNI_VAULT_SLAB_BYTES_MIN)                        // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_CELLS_BATON_BIT);                             // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 1 chassis readiness alias delegating cleanly to omni_cells_is_ready(). */                           // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_chassis_cells_is_ready(void) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_CRD  ||
  return omni_cells_is_ready();                                                                                    // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 64B line, >=32B SIMD, 576B slab & 0xFF; baton 0x04 )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, 32/128B, <=16B or tier 0; baton 0x04 )| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad rung, split, over-tier or null sink )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> 0/0xFF/0xFFFF poison, slab/6T or 0xFF Floor 0 breach )     | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives probe.h, chassis.h & ASM TUs verifiable header identity and clean C++ linkage closure.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[probe.h, chassis.h, registers.h]                    | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 1 Leaf 2 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_CHASSIS_CELLS_HEADER_ID "omnicode.track0.bedrock.chassis.cells.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 1 Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_CHASSIS_CELLS_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x04 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving cacheline rungs, SIMD lanes, 9-line Vault slabs &  : || [C.5] HUMAN     ||
// ||   :   RegBank strides hold cleanly before handing Leaf 2's 0x04 baton forward to probe.h and chassis.h.           : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0xFF Floor 0 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at floor exit.            : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 64B line, >=32B SIMD, 576B slab & 0xFF clear, baton 0x04.    : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; fallback, 32/128B, <=16B or tier 0 rests cleanly (0x04). : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad rung, split, over-tier or null sink refused.      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; 0/0xFF/0xFFFF poison, slab/6T or 0xFF seal breach locked.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Judges 11:33 (open:WEB) [C28.59[-+-0+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_CELLS_H */
