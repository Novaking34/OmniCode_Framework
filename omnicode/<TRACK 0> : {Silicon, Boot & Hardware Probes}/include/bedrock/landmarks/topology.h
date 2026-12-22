// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 3 SMP Topology    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 96B SMP, 0x7000 AP, 8x8 SLIT & resets.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 3 topology brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/topology.h               | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.topology.h                                                     | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 3 (96B SMP Topology, 0x7000 AP Guard, 8x8 SLIT & Reset Causes)   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_3                                                         | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4C Landmarks, Firmware, Topology, Modules, Flight Ring & Boot Handoff     | || [M.4] SYSTEM    ||
// || | @role          Validate 96B SMP Topology, 0x7000 AP Trampoline Guard, 8x8 SLIT NUMA Matrix & Warm Reset Causes  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 3, Baton 0x08 -> 0x0F, Limb 0x0800)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(N^2) bounded (N<=8 NUMA nodes); 96B SMP topology POD + 8B cfg + 20B Flight Card; 0 IPIs        | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_topology | asm_safe                                       | || [EXT] FORMAT    ||
// || | @width_ladder  1..256 CPUs | 1..8 NUMA | 8x8 SLIT (diag=10) | 0x7000 AP Guard | 6 IRQ | 6 Reset Causes | 96B    | || [EXT] LADDER    ||
// || | @envelope      TRAMP_LOCK | Limb 0x0800 | BATON=0x08->0x0F | Warm DRAM Gate | 0x0453..0x0458                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_topology subsystems:3 class:c_header floor:4 leaf:3           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: landmarks/firmware.h | out: landmarks/{modules..landmarks}.h, Track 2 SMP boot               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. AP trampoline colliding with zero-page <0x1000 or Stage-2 arena trips NULL:HALT (0x0454).     | || [M.6] INVAR 2   ||
// || |                3. SLIT NUMA matrix obeys dist[i][i]==10 & symmetry; warm DRAM gate feeds flight_recorder.h.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 10:19                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the border of the Canaanites was from Sidon, as thou comest to Gerar, unto Gaza; as thou goest, unto"  : || [Z:-1] ANCHOR   ||
// ||   :   "Sodom, and Gomorrah, and Admah, and Zeboim, even unto Lasha."                                              : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Genesis 49:13                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Zebulun will dwell at the haven of the sea. He will be for a haven of ships. His border will be on Sidon." : || [Z:-1] LIGHT    ||
// ||   : @principle     Chart SMP CPU counts, AP trampoline borders, symmetric SLIT NUMA distances & reset causes      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ae804b50592cd977ba2a8992:7c105eaa17a38167969cb7b678d5ff851aaa0056e6e366cf      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Counts CPU cores safely, keeps secondary-core wakeup pads away from zero-page and    : || [M.8] HUMAN     ||
// ||   :     main memory arenas, checks NUMA distance symmetry, and tells the black-box if DRAM survived a warm reset. : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4C Leaf 3 (0x08->0x0F) defining 96B SMP topology POD,    : || [M.8] ENGINE    ||
// ||   :     0x7000 AP trampoline clash trap (0x0454), 8x8 SLIT validator & warm-boot DRAM recovery gate (0453..58).   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 96B SMP topology, 0x7000 AP guard, 8x8 SLIT & warm DRAM reset gate locked; yielding Static X -> B2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | SMP Topology Intake & 96B POD     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 3 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 3 topology ABI. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 2 Firmware Firewall     : Includes landmarks/firmware.h (0x07) & opens extern "C".              | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 256 CPUs, 8 NUMA, SLIT diag=10, 6 IRQ/Reset & 0x0453..0x0458.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 96B/8B/20B zero-pad ABI PODs.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience SMP/NUMA model + verified class=c_header intake seal.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 3 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across modules.h..landmarks.h while anchoring clangd to topology.h.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_TOPOLOGY_H outside !__ASSEMBLER__ for full GAS parity.      | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 3 SMP Topology, 0x7000 AP Guard, SLIT & Resets ABI. */                        // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_TOPOLOGY_H                                                                 // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_TOPOLOGY_H                                                               // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 4C Leaf 2 Firmware Intake Firewall | Z=0 FIREWALL ]----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls landmarks/firmware.h (0x07 baton) before !__ASSEMBLER__ & opens extern "C".                   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves linear Floor 4C DAG (firmware -> topology) with single-hop O(1) upstream sealed joint.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe firmware.h outside !__ASSEMBLER__; checks OMNI_LMK_FIRMWARE_SEALED in Block 4.    | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/firmware.h"                                                                              // | || [O.2] LMK_FIRM  ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REG_BNK   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 256 CPUs, 8 NUMA, SLIT=10, 96B POD & 0x0453..0x0458 | Z=0 AXIOMS ]---------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 256 CPUs, 8 NUMA nodes, SLIT diag=10, 6 IRQ/Reset kinds, 96B POD & 0x0453..0x0458.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero unbounded SMP/NUMA loops or arbitrary reset enums leak into boot & Flight Recorder recovery.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 3 constants; O.3.2 mirrors enums & fault-probe tokens under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, CPU/NUMA Bounds, Mode, Baton & Error Pins ]--------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 3 landmarks/topology ABI interface revision pin (Rev 5). */                       // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_TOPOLOGY_INTERFACE_REV OMNI_U_CONST(5)                                                            // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_TOPOLOGY_INTERFACE_REV)                                                // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_TOPOLOGY_INTERFACE_REV diverged from Rev 5"                                                     // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable CPU [1..256], NUMA [1..8], SLIT diag=10, IRQ (6) & reset cause (6) rails. */                    // | || [O.3.1] DOC_CAP ||
#define OMNI_LMK_MIN_CPUS_ABS OMNI_U_CONST(1)                                                                        // | || [PIN] CPU_MN1   ||
#define OMNI_LMK_MAX_CPUS_ABS OMNI_U_CONST(256)                                                                    // ==| || [PIN] CPU_256   ||
#define OMNI_LMK_MIN_NUMA_NODES_ABS OMNI_U_CONST(1)                                                                  // | || [PIN] NUM_MN1   ||
#define OMNI_LMK_MAX_NUMA_NODES_ABS OMNI_U_CONST(8)                                                                // ==| || [PIN] NUM_8     ||
#define OMNI_LMK_NUMA_SELF_DIST_ABS OMNI_U_CONST(10)                                                               // ==| || [PIN] SLIT_10   ||
#define OMNI_LMK_IRQ_MODE_COUNT OMNI_U_CONST(6)                                                                      // | || [PIN] IRQ_6     ||
#define OMNI_LMK_RESET_CAUSE_COUNT OMNI_U_CONST(6)                                                                   // | || [PIN] RST_6     ||
#define OMNI_LMK_TOPO_PAD_BYTES OMNI_U_CONST(3)                                                                      // | || [PIN] PAD_3B    ||
#define OMNI_LMK_TOPO_PAD_IDX2 OMNI_U_CONST(2)                                                                       // | || [PIN] PAD_I2    ||
/** @brief Leaf 3 mode lane bits (0x01 SMP | 0x02 NUMA | 0x04 RESET | 0x08 TRAMP_LOCK). */                           // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_TOPO_MODE_SMP OMNI_U_CONST(0x01)                                                                    // | || [PIN] M_SMP     ||
#define OMNI_LMK_TOPO_MODE_NUMA OMNI_U_CONST(0x02)                                                                   // | || [PIN] M_NUMA    ||
#define OMNI_LMK_TOPO_MODE_RESET OMNI_U_CONST(0x04)                                                                  // | || [PIN] M_RST     ||
#define OMNI_LMK_TOPO_MODE_TRAMP_LOCK OMNI_U_CONST(0x08)                                                           // ==| || [PIN] TRM_LOCK  ||
#define OMNI_LMK_TOPO_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 3 DAG bit & cumulative baton mask (0x08 -> 0x0F). */                                        // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_TOPO_LEAF_BIT OMNI_U_CONST(0x08)                                                                    // | || [PIN] LEAF_08   ||
#define OMNI_LMK_TOPO_BATON_BIT OMNI_LMK_TOPO_LEAF_BIT                                                             // ==| || [PIN] BATON_08  ||
#define OMNI_LMK_TOPO_UPSTREAM_MASK OMNI_U_CONST(0x07)                                                               // | || [PIN] UP_07     ||
#define OMNI_LMK_TOPO_CUMULATIVE_MASK OMNI_U_CONST(0x0F)                                                           // ==| || [PIN] CUMUL_0F  ||
#define OMNI_LMK_TOPO_BATON_MASK OMNI_LMK_TOPO_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_0F  ||
/** @brief Exact ABI POD byte sizes for Leaf 3 (96B SMP topology, 8B cfg, 20B card). */                              // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_SMP_TOPOLOGY_BYTES OMNI_U_CONST(96)                                                               // ==| || [PIN] SMP_96B   ||
#define OMNI_LMK_TOPO_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
#define OMNI_LMK_TOPO_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/topology.h (0x0453..0x0458). */                            // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_TOPO_ERR_VOID_REV OMNI_U_CONST(0x0453)                                                              // | || [ERR] 0x0453    ||
#define OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP OMNI_U_CONST(0x0454)                                                         // | || [ERR] 0x0454    ||
#define OMNI_LMK_TOPO_ERR_CPU_OR_NUMA OMNI_U_CONST(0x0455)                                                           // | || [ERR] 0x0455    ||
#define OMNI_LMK_TOPO_ERR_SLIT_OR_ENUM OMNI_U_CONST(0x0456)                                                          // | || [ERR] 0x0456    ||
#define OMNI_LMK_TOPO_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0457)                                                          // | || [ERR] 0x0457    ||
#define OMNI_LMK_TOPO_ERR_WARM_AWAIT OMNI_U_CONST(0x0458)                                                            // | || [ERR] 0x0458    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 6 IRQ Modes, 6 Reset Causes & Fault Tokens (!__ASSEMBLER__) ]-----------   | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_topo_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_LMK_TOPO_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 3 ABI pin. */                                          // | || [AX] REV=5      ||
  OMNI_LMK_TOPO_AXIOM_SMP_B = 96,   /**< Fixed 96B omnicode_smp_topology_t size. */                                  // | || [AX] SMP=96     ||
  OMNI_LMK_TOPO_AXIOM_CPUS = 256,   /**< Max SMP CPUs supported in Track 0 (256). */                                 // | || [AX] CPU=256    ||
  OMNI_LMK_TOPO_AXIOM_NUMA = 8,     /**< Max SLIT NUMA domains (8). */                                               // | || [AX] NUMA=8     ||
  OMNI_LMK_TOPO_AXIOM_BATON = 0x0F  /**< Cumulative Floor 4C Leaf 3 baton (0x0F). */                                 // | || [AX] BATON=0X0F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Six hardware interrupt controller modes across x86_64, AArch64 & RISC-V. */                               // | || [O.3.2] DOC_IQ  ||
typedef enum omnicode_lmk_irq_mode {                                                                                 // | || [O.3.2] EN_IQ   ||
  OMNI_LMK_IRQ_LEGACY_PIC = 0, /**< 0: x86 legacy 8259A dual PIC. */                                                 // | || [IQ] 0=PIC      ||
  OMNI_LMK_IRQ_XAPIC = 1,      /**< 1: x86_64 MMIO xAPIC + IOAPIC. */                                                // | || [IQ] 1=XAPIC    ||
  OMNI_LMK_IRQ_X2APIC = 2,     /**< 2: x86_64 MSR x2APIC + IOAPIC. */                                                // | || [IQ] 2=X2APIC   ||
  OMNI_LMK_IRQ_GICV2 = 3,      /**< 3: ARM GICv2 distributor + CPU interface. */                                     // | || [IQ] 3=GIC2     ||
  OMNI_LMK_IRQ_GICV3 = 4,      /**< 4: ARM GICv3 redistributor + system-register interface. */                       // | || [IQ] 4=GIC3     ||
  OMNI_LMK_IRQ_PLIC_AIA = 5    /**< 5: RISC-V PLIC / Advanced Interrupt Architecture. */                             // | || [IQ] 5=PLIC     ||
} omnicode_lmk_irq_mode_t;                                                                                           // | || [O.3.2] END_IQ  ||
/** @brief Six platform boot / reset causes gating warm-boot Flight Recorder DRAM recovery. */                       // | || [O.3.2] DOC_RS  ||
typedef enum omnicode_lmk_reset_cause {                                                                              // | || [O.3.2] EN_RS   ||
  OMNI_LMK_RESET_COLD_POWER_ON = 0, /**< 0: Cold power-on reset (DRAM unpreserved). */                               // | || [RS] 0=COLD     ||
  OMNI_LMK_RESET_WARM_REBOOT = 1,   /**< 1: Warm software reboot (DRAM may survive). */                              // | || [RS] 1=WARM     ||
  OMNI_LMK_RESET_WATCHDOG_0XFC = 2, /**< 2: Hardware watchdog 0xFC reset (scan Flight Ring!). */                     // | || [RS] 2=WDG      ||
  OMNI_LMK_RESET_THERMAL_TRIP = 3,  /**< 3: Thermal emergency shutdown (DRAM unpreserved). */                        // | || [RS] 3=THERM    ||
  OMNI_LMK_RESET_SABBATH_WAKE = 4,  /**< 4: Floor 4E Sabbath wake from S3/quiesced DRAM. */                          // | || [RS] 4=SABB     ||
  OMNI_LMK_RESET_BROWN_OUT = 5      /**< 5: Power brown-out fault (DRAM untrusted). */                               // | || [RS] 5=BROWN    ||
} omnicode_lmk_reset_cause_t;                                                                                        // | || [O.3.2] END_RS  ||
#define OMNI_LMK_TOPO_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
#define OMNI_LMK_TOPO_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
#define OMNI_LMK_TOPO_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK     ||
#define OMNI_LMK_TOPO_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 96B/8B/20B Topology PODs | Z=0 FALLBACK ]----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 3 valves & defines 96B/8B/20B zero-pad PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps max_cpus [1..256] & max_numa_nodes [1..8] bound cleanly to config/bedrock_config.toml.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 3 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_TOPOLOGY_HAS_GEN_CONFIG 1                                                                           // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_TOPOLOGY_HAS_GEN_CONFIG                                                                             // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_TOPOLOGY_HAS_GEN_CONFIG 0                                                                           // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_TOPOLOGY_DEF_MODE_MASK) && defined(OMNI_LMK_TOPOLOGY_DEF_MODE_HEX)                             // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_TOPOLOGY_DEF_MODE_MASK OMNI_LMK_TOPOLOGY_DEF_MODE_HEX                                               // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_TOPOLOGY_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                      // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_TOPOLOGY_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_TOPOLOGY_DEF_MODE_MASK) || defined(OMNI_LMK_TOPOLOGY_MAX_CPUS)                                // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_TOPOLOGY_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES)                                                                      // | || [O.4.1] CHK_IN3 ||
#define OMNI_LMK_TOPOLOGY_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_TOPOLOGY_CFG_INJECTED 0                                                                             // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Topology Policy Valves & Immutable O.3 Axiom Clamps ]-----------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_TOPOLOGY_DEF_MODE_MASK                                                                              // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_TOPOLOGY_DEF_MODE_MASK OMNI_LMK_TOPO_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_TOPOLOGY_MAX_CPUS                                                                                   // | || [O.4.2] IF_CPU  ||
#define OMNI_LMK_TOPOLOGY_MAX_CPUS OMNI_LMK_MAX_CPUS_ABS                                                             // | || [DFLT] CPU=256  ||
#endif                                                                                                               // | || [O.4.2] END_CPU ||
#ifndef OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES                                                                             // | || [O.4.2] IF_NUM  ||
#define OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES OMNI_LMK_MAX_NUMA_NODES_ABS                                                 // | || [DFLT] NUM=8    ||
#endif                                                                                                               // | || [O.4.2] END_NUM ||
#if (OMNI_LMK_TOPOLOGY_DEF_MODE_MASK > OMNI_LMK_TOPO_MODE_ALL)                                                       // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_TOPOLOGY_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                             // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_TOPOLOGY_DEF_MODE_MASK & OMNI_LMK_TOPO_MODE_TRAMP_LOCK) == 0U)                                        // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_TOPOLOGY_DEF_MODE_MASK disarmed mandatory bit 3 TRAMP_LOCK (0x08)"                              // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_TOPOLOGY_MAX_CPUS < OMNI_LMK_MIN_CPUS_ABS)                                                             // | || [O.4.2] CLM_CPL ||
#error "O.4 OMNI_LMK_TOPOLOGY_MAX_CPUS fell below O.3 floor (1)"                                                     // | || [O.4.2] ERR_CPL ||
#endif                                                                                                               // | || [O.4.2] END_CPL ||
#if (OMNI_LMK_TOPOLOGY_MAX_CPUS > OMNI_LMK_MAX_CPUS_ABS)                                                             // | || [O.4.2] CLM_CPH ||
#error "O.4 OMNI_LMK_TOPOLOGY_MAX_CPUS exceeded O.3 ceiling (256)"                                                   // | || [O.4.2] ERR_CPH ||
#endif                                                                                                               // | || [O.4.2] END_CPH ||
#if (OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES < OMNI_LMK_MIN_NUMA_NODES_ABS)                                                 // | || [O.4.2] CLM_NL  ||
#error "O.4 OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES fell below O.3 floor (1)"                                               // | || [O.4.2] ERR_NL  ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if (OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES > OMNI_LMK_MAX_NUMA_NODES_ABS)                                                 // | || [O.4.2] CLM_NH  ||
#error "O.4 OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES exceeded O.3 ceiling (8)"                                               // | || [O.4.2] ERR_NH  ||
#endif                                                                                                               // | || [O.4.2] END_CNH ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 96B/8B/20B SMP Topology PODs ]--------------------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_topo_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_TOPO_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                  // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_TOPO_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_TOPO_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                   // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_TOPO_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                  // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_topo_source_t;                                                                                        // | || [O.4.3] END_SRC ||
#define OMNI_LMK_TOPOLOGY_SRC_CONFIG_DATA OMNI_LMK_TOPO_SRC_CONFIG_DATA                                              // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_topo_status {                                                                              // | || [O.4.3] EN_ST   ||
  OMNI_LMK_TOPO_PROCEED = 1,   /**< +1:PROCEED: SMP counts, AP pad & 8x8 SLIT verified. */                           // | || [+1] PROCEED    ||
  OMNI_LMK_TOPO_AWAIT = 0,     /**< 0:AWAIT: Warm DRAM hold, fallback or narrow mode (0x0458). */                    // | || [0] AWAIT       ||
  OMNI_LMK_TOPO_ROLLBACK = -1, /**< -1:ROLLBACK: CPU/NUMA OOB, bad SLIT/enum or cfg (0x0455..57). */                 // | || [-1] ROLLBACK   ||
  OMNI_LMK_TOPO_HALT = -2      /**< NULL:HALT (-2): AP clash, void rev or lock (53..54). */                          // | || [NULL] HALT     ||
} omnicode_lmk_topo_status_t;                                                                                        // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_topo_cpi_signal {                                                                          // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_TOPO_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed SMP & SLIT NUMA ground. */                               // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_TOPO_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on warm reset or narrow mode. */                        // | || [0] CPI_CATCH   ||
  OMNI_LMK_TOPO_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on CPU/NUMA/SLIT/cfg fault. */                          // | || [-1] CPI_THROW  ||
  OMNI_LMK_TOPO_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on AP clash/void/lock. */                   // | || [NULL] CPI_TRIP ||
} omnicode_lmk_topo_cpi_signal_t;                                                                                    // | || [O.4.3] END_CPI ||
/** @brief Portable 96B SMP/NUMA/Reset topology POD (8B align, 0 pad: 8+8+4+2+2+8+64 == 96B). */                     // | || [O.4.3] DOC_SMP ||
typedef struct omnicode_smp_topology {                                                                               // | || [O.4.3] STR_SMP ||
  omnicode_phys_addr_t ap_trampoline_phys; /**< AP pad (0x7000; 0=UP/UEFI, bytes 0..7). */                           // | || [POD] SM_TRMP   ||
  uint64_t per_cpu_stride_bytes;           /**< Cacheline-aligned CPU stride (bytes 8..15). */                       // | || [POD] SM_STRD   ||
  uint32_t bsp_hw_id;                      /**< BSP APIC/MPIDR/hart ID (bytes 16..19). */                            // | || [POD] SM_BSP    ||
  uint16_t present_cpus;                   /**< Total physical CPUs in [1..256] (bytes 20..21). */                   // | || [POD] SM_PRSN   ||
  uint16_t online_cpus;                    /**< Online CPUs in [1..present] (bytes 22..23). */                       // | || [POD] SM_ONLN   ||
  uint8_t numa_nodes;                      /**< NUMA domain count in [1..8] (byte 24). */                            // | || [POD] SM_NUMA   ||
  uint8_t irq_mode;                        /**< omnicode_lmk_irq_mode_t 0..5 (byte 25). */                           // | || [POD] SM_IRQ    ||
  uint8_t reset_cause;                     /**< omnicode_lmk_reset_cause_t 0..5 (byte 26). */                        // | || [POD] SM_RST    ||
  uint8_t dram_preserved_ok;               /**< 1 iff DRAM survived reset (byte 27). */                              // | || [POD] SM_DRAM   ||
  uint8_t flags;                           /**< Topology flags (bit 0 = SMP ready, byte 28). */                      // | || [POD] SM_FLG    ||
  uint8_t reserved_pad[3];                 /**< Explicit zero pad bytes (bytes 29..31). */                           // | || [POD] SM_PAD    ||
  /** @brief 8x8 SLIT NUMA distance matrix (diag==10, symmetric, bytes 32..95). */                                   // | || [POD] DOC_SLT   ||
  uint8_t numa_slit[OMNI_LMK_MAX_NUMA_NODES_ABS][OMNI_LMK_MAX_NUMA_NODES_ABS];                                       // | || [POD] SM_SLIT   ||
} omnicode_smp_topology_t;                                                                                         // ==| || [POD] END_SMP   ||
/** @brief Stack-only 8B POD Leaf 3 landmarks/topology policy card (2B align, 0 pad). */                             // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_topo_cfg {                                                                               // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;  /**< Interface rev pinned to 5 (bytes 0..1). */                                           // | || [POD] CF_REV    ||
  uint16_t max_cpus;       /**< Max allowed CPU count clamped [1..256] (bytes 2..3). */                              // | || [POD] CF_CPU    ||
  uint8_t mode_mask;       /**< Active 4-lane mode mask 0x08..0x0F (byte 4). */                                      // | || [POD] CF_MOD    ||
  uint8_t max_numa_nodes;  /**< Max allowed NUMA nodes clamped [1..8] (byte 5). */                                   // | || [POD] CF_NUM    ||
  uint16_t pad16;          /**< Zero pad word (must stay 0, bytes 6..7). */                                          // | || [POD] CF_P16    ||
} omnicode_lmk_topo_cfg_t;                                                                                         // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 3 posture & 0x0F baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_topo_flight_card {                                                                       // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;  /**< Interface rev (Rev 5, bytes 0..3). */                                                // | || [FC] INTF_REV   ||
  uint16_t last_err;       /**< Diagnostic error code (0 or 0x0453..0x0458, bytes 4..5). */                          // | || [FC] LAST_ERR   ||
  uint8_t max_numa_nodes;  /**< Resolved NUMA node cap [1..8] (byte 6). */                                           // | || [FC] MAX_NUMA   ||
  uint8_t max_cpus_low8;   /**< Low 8 bits of max_cpus (256 -> 0x00, 0xFF max, byte 7). */                           // | || [FC] CPU_LO8    ||
  uint8_t mode_mask;       /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;   /**< Verified Leaf 2 baton mask (0x07, byte 9). */                                        // | || [FC] UPS_MASK   ||
  uint8_t source;          /**< Provenance tag (0..3, byte 10). */                                                   // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                    // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 emergence verdict (byte 15). */                                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                    // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Composite gate meet(macro, micro) (byte 18). */                                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 4C baton (0x0F or 0, byte 19). */                                   // | || [FC] BATON_MSK  ||
} omnicode_lmk_topo_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
OMNI_NODISCARD static inline omnicode_lmk_topo_cfg_t                                                                 // | || [O.4.3] FN_DCF1 ||
omni_lmk_topo_default_cfg(void) OMNI_NOEXCEPT {                                                                      // | || [O.4.3] FN_DCF2 ||
  omnicode_lmk_topo_cfg_t c;                                                                                         // | || [O.4.3] DCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_TOPOLOGY_INTERFACE_REV;                                                       // | || [O.4.3] DCF_RV  ||
  c.max_cpus = (uint16_t)OMNI_LMK_TOPOLOGY_MAX_CPUS;                                                                 // | || [O.4.3] DCF_CP  ||
  c.mode_mask = (uint8_t)OMNI_LMK_TOPOLOGY_DEF_MODE_MASK;                                                            // | || [O.4.3] DCF_MD  ||
  c.max_numa_nodes = (uint8_t)OMNI_LMK_TOPOLOGY_MAX_NUMA_NODES;                                                      // | || [O.4.3] DCF_NM  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] DCF_P16 ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_topo_cfg_t                                                                 // | || [O.4.3] FN_FCF1 ||
omni_lmk_topo_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_FCF2 ||
  omnicode_lmk_topo_cfg_t c;                                                                                         // | || [O.4.3] FCF_V   ||
  c.interface_rev = (uint16_t)OMNI_LMK_TOPOLOGY_INTERFACE_REV;                                                       // | || [O.4.3] FCF_RV  ||
  c.max_cpus = (uint16_t)OMNI_LMK_MAX_CPUS_ABS;                                                                      // | || [O.4.3] FCF_CP  ||
  c.mode_mask = (uint8_t)OMNI_LMK_TOPO_MODE_ALL;                                                                     // | || [O.4.3] FCF_MD  ||
  c.max_numa_nodes = (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS;                                                           // | || [O.4.3] FCF_NM  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] FCF_P16 ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#define OMNI_LMK_TOPO_DEFAULT_CFG omni_lmk_topo_default_cfg()                                                        // | || [O.4.3] DEF_CF  ||
#define OMNI_LMK_TOPO_FALLBACK_CFG omni_lmk_topo_fallback_cfg()                                                      // | || [O.4.3] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_topo_source_is_valid(                                                     // | || [O.4.3] FN_SV   ||
    omnicode_lmk_topo_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_LMK_TOPO_SRC_CONFIG_DATA;                                         // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps multi-core startup honest by verifying core counts, secondary-core wakeup pads,  : || [O.5] HUMAN     ||
// ||   :   NUMA distance symmetry & whether RAM survived a warm reset for Flight Recorder playback.                    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 3 verifying 96B SMP topology POD, 0x7000 AP clash trap   : || [O.5] ENGINE    ||
// ||   :   (0x0454), 8x8 SLIT symmetry & warm-DRAM gate over Leaf 2 (0x07 -> 0x0F) with zero raw IPIs or MMIO.         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 2 intake, 256-CPU / 8-NUMA bounds & 96B/8B/20B PODs locked cleanly; yielding custody to Block 3 Body.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SMP, 0x7000 AP, 8x8 SLIT & Warm Reset     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 96B SMP & AP Guard | [B.2] SLIT & Warm Gate | [B.3] T4 Policy | [B.4] WHY           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only 96B SMP topology, 8x8 SLIT NUMA & warm-DRAM gate ABI.         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   SMP/AP      : 96B SMP validator checking 0x7000 AP trampoline clash (0x0454) & CPU/NUMA cap. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> SLIT/Warm   : 8x8 SLIT self-distance==10 & symmetry + warm/watchdog/Sabbath DRAM gate.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0453..0x0458 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 96B SMP Topology & 0x7000 AP Trampoline Clash Validator | Z=0 SMP ]---------------------------+ || [B.1] SMP       ||
// || | DOC: WHAT - Validates 96B SMP topology: AP trampoline guard (0x0454), CPU/NUMA bounds (0x0455) & enums (56).    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops AP wakeup stubs from stomping zero-page [0,0x1000) or the Stage-2 kernel arena.               | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks AP clash first (fail-closed HALT), then CPU/NUMA limits, per-CPU stride & 8x8 SLIT matrix.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 96-Byte SMP Topology Validator & Default Seeder ]-------------------------------------------------- | || [B.1.1] SMP_FN  ||
/** @brief Validate 8x8 SLIT NUMA matrix (diag==10, symmetric, all >=10 for active nodes). */                        // | || [B.1.1] DOC_SLF ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_numa_slit_validate(                              // | || [B.1.1] FN_SLF1 ||
    const omnicode_smp_topology_t *topo, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT;                             // | || [B.1.1] FN_SLF2 ||
/** @brief Validate 96B SMP topology POD (AP clash -> HALT 0x0454; CPU/NUMA -> 55; SLIT -> 56). */                   // | || [B.1.1] DOC_SMV ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_smp_topology_validate(                           // | || [B.1.1] FN_SMV1 ||
    const omnicode_smp_topology_t *topo, const omnicode_landmark_span_t *arena_opt,                                  // | || [B.1.1] FN_SMV2 ||
    const omnicode_lmk_topo_cfg_t *cfg_opt, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_SMV3 ||
  const uint16_t cap_cpu = (cfg_opt != OMNI_NULL)                                                                    // | || [B.1.1] SM_CC   ||
      ? cfg_opt->max_cpus : (uint16_t)OMNI_LMK_MAX_CPUS_ABS;                                                         // | || [B.1.1] SM_CC2  ||
  const uint8_t cap_numa = (cfg_opt != OMNI_NULL)                                                                    // | || [B.1.1] SM_CN   ||
      ? cfg_opt->max_numa_nodes : (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS;                                              // | || [B.1.1] SM_CN2  ||
  if (topo == OMNI_NULL) {                                                                                           // | || [B.1.1] SM_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] SM_NE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.1.1] SM_NR   ||
  }                                                                                                                  // | || [B.1.1] SM_ENL  ||
  if (topo->ap_trampoline_phys != 0ULL) {                                                                            // | || [B.1.1] SM_AP   ||
    const bool zpg_clash = (topo->ap_trampoline_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES);                    // | || [B.1.1] SM_AZ   ||
    const bool arn_clash = (arena_opt != OMNI_NULL)                                                                  // | || [B.1.1] SM_AA1  ||
        && omni_lmk_ranges_overlap(topo->ap_trampoline_phys, (uint64_t)OMNI_LMK_PAGE_ALIGN_BYTES,                    // | || [B.1.1] SM_AA2  ||
                                   arena_opt->base_phys, arena_opt->byte_len);                                       // | || [B.1.1] SM_AA3  ||
    if (zpg_clash || arn_clash) {                                                                                    // | || [B.1.1] SM_AC   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP; }                            // | || [B.1.1] SM_AE   ||
      return OMNI_LMK_TOPO_HALT;                                                                                     // | || [B.1.1] SM_AH   ||
    }                                                                                                                // | || [B.1.1] SM_EAC  ||
    if (!omni_is_aligned_u64(topo->ap_trampoline_phys, (uint64_t)OMNI_LMK_PAGE_ALIGN_BYTES)) {                       // | || [B.1.1] SM_AL   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA; }                              // | || [B.1.1] SM_ALE  ||
      return OMNI_LMK_TOPO_ROLLBACK;                                                                                 // | || [B.1.1] SM_ALR  ||
    }                                                                                                                // | || [B.1.1] SM_EAL  ||
  }                                                                                                                  // | || [B.1.1] SM_EAP  ||
  if ((topo->present_cpus < (uint16_t)OMNI_LMK_MIN_CPUS_ABS) || (topo->present_cpus > cap_cpu)                       // | || [B.1.1] SM_B1   ||
      || (topo->present_cpus > (uint16_t)OMNI_LMK_MAX_CPUS_ABS)                                                      // | || [B.1.1] SM_B2   ||
      || (topo->online_cpus < (uint16_t)OMNI_LMK_MIN_CPUS_ABS)                                                       // | || [B.1.1] SM_B3   ||
      || (topo->online_cpus > topo->present_cpus)                                                                    // | || [B.1.1] SM_B3B  ||
      || (topo->numa_nodes < (uint8_t)OMNI_LMK_MIN_NUMA_NODES_ABS) || (topo->numa_nodes > cap_numa)                  // | || [B.1.1] SM_B4   ||
      || (topo->numa_nodes > (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS)                                                   // | || [B.1.1] SM_B5   ||
      || (topo->per_cpu_stride_bytes < (uint64_t)OMNI_LMK_CACHELINE_ALIGN_BYTES)                                     // | || [B.1.1] SM_B6   ||
      || ((topo->per_cpu_stride_bytes % (uint64_t)OMNI_LMK_CACHELINE_ALIGN_BYTES) != 0ULL)) {                        // | || [B.1.1] SM_B7   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA; }                                // | || [B.1.1] SM_BE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.1.1] SM_BR   ||
  }                                                                                                                  // | || [B.1.1] SM_EB   ||
  if ((topo->irq_mode >= (uint8_t)OMNI_LMK_IRQ_MODE_COUNT)                                                           // | || [B.1.1] SM_E1   ||
      || (topo->reset_cause >= (uint8_t)OMNI_LMK_RESET_CAUSE_COUNT)                                                  // | || [B.1.1] SM_E2   ||
      || (topo->dram_preserved_ok > 1U) || (topo->reserved_pad[0] != 0U)                                             // | || [B.1.1] SM_E3   ||
      || (topo->reserved_pad[1] != 0U)                                                                               // | || [B.1.1] SM_E3B  ||
      || (topo->reserved_pad[OMNI_LMK_TOPO_PAD_IDX2] != 0U)) {                                                       // | || [B.1.1] SM_E3C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_SLIT_OR_ENUM; }                               // | || [B.1.1] SM_EE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.1.1] SM_ER   ||
  }                                                                                                                  // | || [B.1.1] SM_EE2  ||
  return omni_lmk_numa_slit_validate(topo, out_err);                                                               // ==| || [B.1.1] SM_RET  ||
}                                                                                                                    // | || [B.1.1] END_SMV ||
/** @brief Seed a valid baseline 1-CPU / 1-NUMA / x2APIC / cold-boot 96B SMP topology POD. */                        // | || [B.1.1] DOC_SD  ||
static inline void omni_lmk_smp_topology_seed_default(omnicode_smp_topology_t *topo) OMNI_NOEXCEPT {                 // | || [B.1.1] FN_SD   ||
  if (topo == OMNI_NULL) { return; }                                                                                 // | || [B.1.1] SD_NL   ||
  omni_zero_bytes(topo, sizeof(*topo));                                                                              // | || [B.1.1] SD_ZR   ||
  topo->ap_trampoline_phys = (uint64_t)OMNI_LMK_PHYS_AP_TRAMPOLINE;                                                  // | || [B.1.1] SD_AP   ||
  topo->per_cpu_stride_bytes = (uint64_t)OMNI_LMK_CACHELINE_ALIGN_BYTES;                                             // | || [B.1.1] SD_ST   ||
  topo->present_cpus = (uint16_t)OMNI_LMK_MIN_CPUS_ABS;                                                              // | || [B.1.1] SD_PR   ||
  topo->online_cpus = (uint16_t)OMNI_LMK_MIN_CPUS_ABS;                                                               // | || [B.1.1] SD_ON   ||
  topo->numa_nodes = (uint8_t)OMNI_LMK_MIN_NUMA_NODES_ABS;                                                           // | || [B.1.1] SD_NM   ||
  topo->irq_mode = (uint8_t)OMNI_LMK_IRQ_X2APIC;                                                                     // | || [B.1.1] SD_IQ   ||
  topo->reset_cause = (uint8_t)OMNI_LMK_RESET_COLD_POWER_ON;                                                         // | || [B.1.1] SD_RC   ||
  topo->numa_slit[0][0] = (uint8_t)OMNI_LMK_NUMA_SELF_DIST_ABS;                                                      // | || [B.1.1] SD_SL   ||
}                                                                                                                    // | || [B.1.1] END_SD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 8x8 SLIT NUMA Validator & Warm-Boot DRAM Recovery Gate | Z=0 SLIT_WARM ]--------------------+ || [B.2] SLIT_WARM ||
// || | DOC: WHAT - Verifies 8x8 SLIT symmetry (diag==10, sym >=10) & gates Flight Recorder warm DRAM recovery.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures NUMA schedulers trust distance costs and Flight Recorder scans DRAM only when preserved.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks active [0..numa_nodes) SLIT submatrix; B.2.2 evaluates warm/watchdog/Sabbath reset.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 8x8 SLIT NUMA Matrix Validator & Warm-Boot DRAM Gate ]--------------------------------------------- | || [B.2.1] SLIT_FN ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_numa_slit_validate(                              // | || [B.2.1] FN_SL1  ||
    const omnicode_smp_topology_t *topo, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_SL2  ||
  uint8_t i = 0U;                                                                                                    // | || [B.2.1] SL_I    ||
  uint8_t j = 0U;                                                                                                    // | || [B.2.1] SL_J    ||
  if (topo == OMNI_NULL) {                                                                                           // | || [B.2.1] SL_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] SL_NE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.2.1] SL_NR   ||
  }                                                                                                                  // | || [B.2.1] SL_ENL  ||
  if ((topo->numa_nodes < (uint8_t)OMNI_LMK_MIN_NUMA_NODES_ABS)                                                      // | || [B.2.1] SL_NB1  ||
      || (topo->numa_nodes > (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS)) {                                                // | || [B.2.1] SL_NB2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA; }                                // | || [B.2.1] SL_NBE  ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.2.1] SL_NBR  ||
  }                                                                                                                  // | || [B.2.1] SL_ENB  ||
  for (i = 0U; i < topo->numa_nodes; ++i) {                                                                          // | || [B.2.1] SL_LP1  ||
    if (topo->numa_slit[i][i] != (uint8_t)OMNI_LMK_NUMA_SELF_DIST_ABS) {                                             // | || [B.2.1] SL_DG   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_SLIT_OR_ENUM; }                             // | || [B.2.1] SL_DGE  ||
      return OMNI_LMK_TOPO_ROLLBACK;                                                                                 // | || [B.2.1] SL_DGR  ||
    }                                                                                                                // | || [B.2.1] SL_EDG  ||
    for (j = (uint8_t)(i + 1U); j < topo->numa_nodes; ++j) {                                                         // | || [B.2.1] SL_LP2  ||
      const uint8_t d_ij = topo->numa_slit[i][j];                                                                    // | || [B.2.1] SL_DIJ  ||
      const uint8_t d_ji = topo->numa_slit[j][i];                                                                    // | || [B.2.1] SL_DJI  ||
      if ((d_ij != d_ji) || (d_ij < (uint8_t)OMNI_LMK_NUMA_SELF_DIST_ABS)) {                                         // | || [B.2.1] SL_SYM  ||
        if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_SLIT_OR_ENUM; }                           // | || [B.2.1] SL_SYE  ||
        return OMNI_LMK_TOPO_ROLLBACK;                                                                               // | || [B.2.1] SL_SYR  ||
      }                                                                                                              // | || [B.2.1] SL_ESY  ||
    }                                                                                                                // | || [B.2.1] SL_EL2  ||
  }                                                                                                                  // | || [B.2.1] SL_EL1  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] SL_E0   ||
  return OMNI_LMK_TOPO_PROCEED;                                                                                    // ==| || [B.2.1] SL_OK   ||
}                                                                                                                    // | || [B.2.1] END_SL  ||
/** @brief True iff reset cause & dram_preserved_ok allow warm Flight Recorder DRAM scan. */                         // | || [B.2.1] DOC_WRM ||
OMNI_NODISCARD static inline bool omni_lmk_topology_can_recover_warm_dram(                                           // | || [B.2.1] FN_WRM1 ||
    const omnicode_smp_topology_t *topo) OMNI_NOEXCEPT {                                                             // | || [B.2.1] FN_WRM2 ||
  if ((topo == OMNI_NULL) || (topo->dram_preserved_ok != 1U)) { return false; }                                      // | || [B.2.1] WR_NL   ||
  return (topo->reset_cause == (uint8_t)OMNI_LMK_RESET_WARM_REBOOT)                                                  // | || [B.2.1] WR_C1   ||
      || (topo->reset_cause == (uint8_t)OMNI_LMK_RESET_WATCHDOG_0XFC)                                                // | || [B.2.1] WR_C2   ||
      || (topo->reset_cause == (uint8_t)OMNI_LMK_RESET_SABBATH_WAKE);                                              // ==| || [B.2.1] WR_RET  ||
}                                                                                                                    // | || [B.2.1] END_WRM ||
/** @brief Bind validated SMP topology identity into RegBank CSR @-3 its/local (SUPERVISOR). */                      // | || [B.2.1] DOC_CSR ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topology_bind_its_local(                         // | || [B.2.1] FN_CS1  ||
    const omnicode_smp_topology_t *topo, omnicode_regbank_t *bank, uint8_t numa_node,                                // | || [B.2.1] FN_CS2  ||
    uint8_t smt_sibling, uint16_t apic_id, uint16_t cpu_slot, uint16_t flags, uint8_t priv_mode,                     // | || [B.2.1] FN_CS3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_CS4  ||
  const omnicode_reg_bank_cfg_t rb_cfg = omni_reg_bank_fallback_cfg();                                               // | || [B.2.1] CS_CFG  ||
  enum omnicode_lmk_topo_status tst;                                                                                 // | || [B.2.1] CS_TST  ||
  if ((topo == OMNI_NULL) || (bank == OMNI_NULL)) {                                                                  // | || [B.2.1] CS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] CS_NE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.2.1] CS_NR   ||
  }                                                                                                                  // | || [B.2.1] CS_ENL  ||
  tst = omni_lmk_smp_topology_validate(                                                                              // | || [B.2.1] CS_V1   ||
      topo, (const omnicode_landmark_span_t *)OMNI_NULL,                                                             // | || [B.2.1] CS_V2   ||
      (const omnicode_lmk_topo_cfg_t *)OMNI_NULL, out_err);                                                          // | || [B.2.1] CS_V3   ||
  if (tst != OMNI_LMK_TOPO_PROCEED) { return tst; }                                                                  // | || [B.2.1] CS_VR   ||
  if ((numa_node >= topo->numa_nodes) || (cpu_slot >= topo->present_cpus)) {                                         // | || [B.2.1] CS_BD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA; }                                // | || [B.2.1] CS_BE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.2.1] CS_BR   ||
  }                                                                                                                  // | || [B.2.1] CS_EBD  ||
  if (omni_regbank_write_its_local(                                                                                  // | || [B.2.1] CS_W1   ||
          bank, numa_node, smt_sibling, apic_id, cpu_slot, flags, priv_mode, &rb_cfg)                                // | || [B.2.1] CS_W2   ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] CS_W3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] CS_WE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.2.1] CS_WR   ||
  }                                                                                                                  // | || [B.2.1] CS_EW   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] CS_E0   ||
  return OMNI_LMK_TOPO_PROCEED;                                                                                    // ==| || [B.2.1] CS_OK   ||
}                                                                                                                    // | || [B.2.1] END_CS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Config Resolver | Z=0 POLICY ]------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes T4 meet-lattice, CPI<->SI maps, validate_cfg() (0x0453..58) & 1x resolve_cfg_err_().        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice with zero mutation on faulted caller sinks.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps CPI<->SI; B.3.2 validates 8B policy PODs & resolves compiled/caller overlays cleanly.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Semilattice & CPI- <-> -SI Transducers ]--------------------------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_t4_meet(                                    // | || [B.3.1] FN_MT   ||
    enum omnicode_lmk_topo_status a, enum omnicode_lmk_topo_status b) OMNI_NOEXCEPT {                                // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_cpi_signal omni_lmk_topo_si_to_cpi(                              // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_topo_status st) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_LMK_TOPO_PROCEED, OMNI_LMK_TOPO_CPI_CLEAR);                                               // | || [B.3.1] S2C_P   ||
  if (st == OMNI_LMK_TOPO_AWAIT) { return OMNI_LMK_TOPO_CPI_CATCH; }                                                 // | || [B.3.1] S2C_A   ||
  OMNI_THROW_IF(st == OMNI_LMK_TOPO_ROLLBACK, OMNI_LMK_TOPO_CPI_THROW);                                              // | || [B.3.1] S2C_R   ||
  return OMNI_LMK_TOPO_CPI_TRIP;                                                                                   // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_cpi_to_si(                                  // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_topo_cpi_signal sig) OMNI_NOEXCEPT {                                                           // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_LMK_TOPO_CPI_CLEAR, OMNI_LMK_TOPO_PROCEED);                                              // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_TOPO_CPI_CATCH) { return OMNI_LMK_TOPO_AWAIT; }                                                // | || [B.3.1] C2S_A   ||
  OMNI_THROW_IF(sig == OMNI_LMK_TOPO_CPI_THROW, OMNI_LMK_TOPO_ROLLBACK);                                             // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_TOPO_HALT;                                                                                       // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_cpi_signal omni_lmk_topo_macro_from_ground(                      // | || [B.3.1] FN_MFG  ||
    enum omnicode_lmk_topo_status gnd) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_MFG ||
  if ((gnd == OMNI_LMK_TOPO_PROCEED) && (OMNI_LMK_TOPOLOGY_CFG_INJECTED > 0)) {                                      // | || [B.3.1] MFG_IJ  ||
    return OMNI_LMK_TOPO_CPI_CATCH;                                                                                  // | || [B.3.1] MFG_CT  ||
  }                                                                                                                  // | || [B.3.1] MFG_EIJ ||
  return omni_lmk_topo_si_to_cpi(gnd);                                                                             // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: 8-Byte Policy Validator & Single-Pass Config Resolver (0x0453..0x0458) ]--------------------------  | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_validate_cfg(                               // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_topo_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_TOPO_VOID_REV0)                                                                // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_TOPO_VOID_REV16)                                                            // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_VOID_REV; }                                   // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_TOPO_HALT;                                                                                       // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_TOPO_MODE_TRAMP_LOCK) == 0U) {                                             // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP; }                              // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_TOPO_HALT;                                                                                       // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_TOPOLOGY_INTERFACE_REV)                                              // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_TOPO_MODE_ALL) || (cfg->pad16 != 0U)) {                                 // | || [B.3.2] VC_B2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if ((cfg->max_cpus < (uint16_t)OMNI_LMK_MIN_CPUS_ABS)                                                              // | || [B.3.2] VC_C1   ||
      || (cfg->max_cpus > (uint16_t)OMNI_LMK_MAX_CPUS_ABS)                                                           // | || [B.3.2] VC_C1B  ||
      || (cfg->max_numa_nodes < (uint8_t)OMNI_LMK_MIN_NUMA_NODES_ABS)                                                // | || [B.3.2] VC_C2   ||
      || (cfg->max_numa_nodes > (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS)) {                                             // | || [B.3.2] VC_C3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA; }                                // | || [B.3.2] VC_CE   ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.3.2] VC_CR   ||
  }                                                                                                                  // | || [B.3.2] VC_EC   ||
  if (cfg->mode_mask != (uint8_t)OMNI_LMK_TOPO_MODE_ALL) {                                                           // | || [B.3.2] VC_NW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_WARM_AWAIT; }                                 // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_TOPO_AWAIT;                                                                                      // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_TOPO_PROCEED;                                                                                    // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_resolve_cfg_err_(                           // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_topo_cfg_t *raw_cfg, omnicode_lmk_topo_source_t caller_src,                                   // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src,                                                               // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_lmk_topo_cfg_t def_cfg = omni_lmk_topo_default_cfg();                                               // | || [B.3.2] RE_DEF  ||
  const omnicode_lmk_topo_cfg_t *cand = (raw_cfg != OMNI_NULL) ? raw_cfg : &def_cfg;                                 // | || [B.3.2] RE_CND  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VER  ||
  const enum omnicode_lmk_topo_status vst = omni_lmk_topo_validate_cfg(cand, &verr);                                 // | || [B.3.2] RE_VST  ||
  omnicode_lmk_topo_source_t src;                                                                                    // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_topo_status st = vst;                                                                            // | || [B.3.2] RE_ST   ||
  if (vst == OMNI_LMK_TOPO_HALT) {                                                                                   // | || [B.3.2] RE_HLT  ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_HE   ||
    return OMNI_LMK_TOPO_HALT;                                                                                       // | || [B.3.2] RE_HR   ||
  }                                                                                                                  // | || [B.3.2] RE_EHL  ||
  if ((out_cfg == OMNI_NULL) || !omni_lmk_topo_source_is_valid(caller_src)) {                                        // | || [B.3.2] RE_NS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] RE_NSE  ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.3.2] RE_NSR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENS  ||
  if (vst == OMNI_LMK_TOPO_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] RE_RBE  ||
    return OMNI_LMK_TOPO_ROLLBACK;                                                                                   // | || [B.3.2] RE_RBR  ||
  }                                                                                                                  // | || [B.3.2] RE_ERB  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_TOPOLOGY_CFG_INJECTED > 0)                                                                       // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_TOPO_SRC_CONFIG : OMNI_LMK_TOPO_SRC_FALLBACK;                                                     // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_TOPO_AWAIT;                                                                                        // | || [B.3.2] RE_FBA  ||
    verr = (uint16_t)OMNI_LMK_TOPO_ERR_WARM_AWAIT;                                                                   // | || [B.3.2] RE_FBE  ||
  } else {                                                                                                           // | || [B.3.2] RE_EL   ||
    src = (caller_src == OMNI_LMK_TOPO_SRC_FALLBACK) ? OMNI_LMK_TOPO_SRC_DATA : caller_src;                          // | || [B.3.2] RE_DTS  ||
    if (src != OMNI_LMK_TOPO_SRC_DATA) {                                                                             // | || [B.3.2] RE_CF   ||
      st = OMNI_LMK_TOPO_AWAIT;                                                                                      // | || [B.3.2] RE_CFA  ||
      verr = (uint16_t)OMNI_LMK_TOPO_ERR_WARM_AWAIT;                                                                 // | || [B.3.2] RE_CFE  ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  *out_cfg = *cand;                                                                                                  // | || [B.3.2] RE_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WSR  ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_WER  ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_resolve_cfg_from(                           // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_topo_cfg_t *raw_cfg, omnicode_lmk_topo_source_t caller_src,                                   // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RF4  ||
  return omni_lmk_topo_resolve_cfg_err_(                                                                             // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_topo_cfg_t *raw_cfg, omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RS3  ||
  return omni_lmk_topo_resolve_cfg_from(raw_cfg, OMNI_LMK_TOPO_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Counts CPUs safely, guards the 0x7000 core wakeup pad from colliding with zero-page    : || [B.4] HUMAN     ||
// ||   :   or main memory, checks NUMA distance symmetry & reports if DRAM survived a warm reset.                      : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 3 validating 96B SMP topology, 0x7000 AP clash trap      : || [B.4] ENGINE    ||
// ||   :   (NULL:HALT 0x0454), 8x8 SLIT symmetry & warm-DRAM gate cleanly over Leaf 2; yielding to Block 4.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 3 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Landmarks Topology 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (96B/8B/20B PODs, Rev 5, 256 CPUs, 8 NUMA, 0x0F) + sec1.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : AP trampoline clash HALT (0x0454), CPU/NUMA OOB (55), bad SLIT (56) & cfg.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x0F baton, 2-node SLIT & warm-DRAM recovery gate + DAR 0453..58.     | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream Leaf 2 sealed joint, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.  | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/CPU/NUMA/baton calipers and runtime sec1_always_pass() across Leaf 3.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift or NUMA ceiling skew survives compilation on 32b or 64b hosts.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 96B/8B/20B PODs & O.3 pins; sec1 checks O(1) OMNI_LMK_FIRMWARE_SEALED.           | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_smp_topology_t) == 96U, lmk_topo_smp_96b, "96B");                                 // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_topo_cfg_t) == 8U, lmk_topo_cfg_8b, "8B");                                    // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_topo_flight_card_t) == 20U, lmk_topo_fc_20b, "20B");                          // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_LMK_TOPOLOGY_INTERFACE_REV == 5U, lmk_topo_rev5, "rev5");                                    // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MAX_CPUS_ABS == 256U, lmk_topo_cpu256, "256");                                           // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_LMK_MAX_NUMA_NODES_ABS == 8U, lmk_topo_numa8, "8");                                          // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_NUMA_SELF_DIST_ABS == 10U, lmk_topo_slit10, "10");                                       // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_TOPO_BATON_BIT == 0x08U, lmk_topo_b08, "0x08");                                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_LMK_TOPO_CUMULATIVE_MASK == 0x0FU, lmk_topo_c0f, "0x0F");                                    // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_LMK_FIRMWARE_SEALED == 1U, lmk_topo_up_firm, "lmk_firm_sealed");                                  // | || [A.1.1] SA_10   ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status                                                           // | || [A.1.1] FN_S1   ||
omni_lmk_topo_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_LMK_TOPOLOGY_INTERFACE_REV == OMNI_U_CONST(5))                                               // | || [A.1.1] S1_OK1  ||
      && ((uint32_t)OMNI_LMK_FIRMWARE_SEALED != 0U);                                                                 // | || [A.1.1] S1_OK2  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_LMK_TOPO_HALT);                                                                        // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_LMK_TOPO_PROCEED : OMNI_LMK_TOPO_AWAIT;                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (AP Clash HALT, CPU/NUMA OOB, SLIT & Cfg) | Z=0 VALIDATE ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies AP trampoline clash HALT (0x0454), CPU/NUMA OOB (55), asymmetric SLIT (56) & cfg traps.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves secondary-core wakeup & SLIT distance guards fail closed cleanly with zero heap.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises smp_topology_validate, numa_slit_validate & validate_cfg on adversarial inputs.           | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED AP clash/CPU/SLIT/cfg ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT guard breach.       | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live AP-Trampoline Clash, SLIT Asymmetry & Negative Fault Inversion Bench ]------------------------ | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status                                                           // | || [A.2.1] FN_S20  ||
omni_lmk_topo_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  omnicode_smp_topology_t t;                                                                                         // | || [A.2.1] V_TP    ||
  omnicode_lmk_topo_cfg_t bad = omni_lmk_topo_fallback_cfg();                                                        // | || [A.2.1] V_BD    ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] V_ER    ||
  bool ok;                                                                                                           // | || [A.2.1] V_OK    ||
  omni_zero_bytes(&t, sizeof(t));                                                                                    // | || [A.2.1] ZR_TP   ||
  t.ap_trampoline_phys = 0x0800ULL;                                                                                  // | || [A.2.1] T_AP0   ||
  t.per_cpu_stride_bytes = 64ULL;                                                                                    // | || [A.2.1] T_ST0   ||
  t.present_cpus = 4U;                                                                                               // | || [A.2.1] T_PR0   ||
  t.online_cpus = 4U;                                                                                                // | || [A.2.1] T_ON0   ||
  t.numa_nodes = 2U;                                                                                                 // | || [A.2.1] T_NM0   ||
  t.numa_slit[0][0] = 10U; t.numa_slit[1][1] = 10U;                                                                  // | || [A.2.1] T_SL0   ||
  t.numa_slit[0][1] = 20U; t.numa_slit[1][0] = 20U;                                                                  // | || [A.2.1] T_SL1   ||
  ok = (omni_lmk_smp_topology_validate(&t, (const omnicode_landmark_span_t *)OMNI_NULL,                              // | || [A.2.1] T_AP1   ||
                                       (const omnicode_lmk_topo_cfg_t *)OMNI_NULL, &err)                             // | || [A.2.1] T_AP2   ||
        == OMNI_LMK_TOPO_HALT)                                                                                       // | || [A.2.1] T_AP2B  ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP);                                                         // | || [A.2.1] T_AP3   ||
  t.ap_trampoline_phys = (uint64_t)OMNI_LMK_PHYS_AP_TRAMPOLINE;                                                      // | || [A.2.1] T_CP0   ||
  t.online_cpus = 5U;                                                                                                // | || [A.2.1] T_CP1   ||
  ok = ok && (omni_lmk_smp_topology_validate(&t, (const omnicode_landmark_span_t *)OMNI_NULL,                        // | || [A.2.1] T_CP2   ||
                                             (const omnicode_lmk_topo_cfg_t *)OMNI_NULL, &err)                       // | || [A.2.1] T_CP3   ||
              == OMNI_LMK_TOPO_ROLLBACK)                                                                             // | || [A.2.1] T_CP4   ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_CPU_OR_NUMA);                                                           // | || [A.2.1] T_CP5   ||
  t.online_cpus = 4U;                                                                                                // | || [A.2.1] T_AS0   ||
  t.numa_slit[1][0] = 21U;                                                                                           // | || [A.2.1] T_AS1   ||
  ok = ok && (omni_lmk_numa_slit_validate(&t, &err) == OMNI_LMK_TOPO_ROLLBACK)                                       // | || [A.2.1] T_AS2   ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_SLIT_OR_ENUM);                                                          // | || [A.2.1] T_AS3   ||
  bad.interface_rev = OMNI_LMK_TOPO_VOID_REV0;                                                                       // | || [A.2.1] C_V0    ||
  ok = ok && (omni_lmk_topo_validate_cfg(&bad, &err) == OMNI_LMK_TOPO_HALT)                                          // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_VOID_REV);                                                              // | || [A.2.1] C_V0B   ||
  bad = omni_lmk_topo_fallback_cfg();                                                                                // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_LMK_TOPO_POISON_NO_LOCK;                                                                      // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_lmk_topo_validate_cfg(&bad, &err) == OMNI_LMK_TOPO_HALT)                                          // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP);                                                         // | || [A.2.1] C_LK3   ||
  bad = omni_lmk_topo_fallback_cfg();                                                                                // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_LMK_TOPO_NARROWED_MODE;                                                                       // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_lmk_topo_validate_cfg(&bad, &err) == OMNI_LMK_TOPO_AWAIT)                                         // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_LMK_TOPO_ERR_WARM_AWAIT);                                                            // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_LMK_TOPO_PROCEED : OMNI_LMK_TOPO_HALT;                                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_lmk_topo_cfg_t *cfg, omnicode_lmk_topo_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] FN_TGC2 ||
    omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC3 ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src,                                                               // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_lmk_topo_cfg_t tmp_cfg = omni_lmk_topo_default_cfg();                                                     // | || [A.3.1] TG_CF   ||
  omnicode_lmk_topo_source_t tmp_src = OMNI_LMK_TOPO_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_lmk_topo_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP; }                              // | || [A.3.1] TG_TRE  ||
    return OMNI_LMK_TOPO_HALT;                                                                                       // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_lmk_topo_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                  // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_LMK_TOPO_HALT, OMNI_LMK_TOPO_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_LMK_TOPO_ROLLBACK, OMNI_LMK_TOPO_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_LMK_TOPO_PROCEED, OMNI_LMK_TOPO_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_LMK_TOPO_AWAIT, OMNI_LMK_TOPO_AWAIT, OMNI_LMK_TOPO_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_topo_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_lmk_topo_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_LMK_TOPO_SRC_DATA, omni_lmk_topo_sec2_never_fail() == OMNI_LMK_TOPO_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_lmk_topo_cfg_t *)OMNI_NULL, (omnicode_lmk_topo_source_t *)OMNI_NULL,                                 // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_sec3_assertions(                            // | || [A.3.1] FN_S3A  ||
    const omnicode_lmk_topo_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_S3A ||
  return omni_lmk_topo_triad_gate(cfg);                                                                            // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 0x0F baton, Inspiron 10C/12T-style SMP topology & warm DRAM gate + DAR 0x0453..0x0458.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 3 feeds warm-reset DRAM recovery gating cleanly to modules.h & flight_recorder.h.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x0F baton, SMP + warm gate; A.4.2 maps Signal Quad & DAR 0x0453..0x0458.              | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x0F, SMP & warm gate ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence.    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton, SMP & Warm-DRAM Recovery Gate Probe ]---------------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status                                                           // | || [A.4.1] FN_EDG0 ||
omni_lmk_topo_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  omnicode_smp_topology_t t;                                                                                         // | || [A.4.1] E_TP    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_LMK_TOPO_BATON_BIT == 0x08U)                                                             // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_LMK_TOPO_CUMULATIVE_MASK == 0x0FU);                                                         // | || [A.4.1] E_OK2   ||
  omni_zero_bytes(&t, sizeof(t));                                                                                    // | || [A.4.1] ZR_TP   ||
  t.ap_trampoline_phys = (uint64_t)OMNI_LMK_PHYS_AP_TRAMPOLINE;                                                      // | || [A.4.1] E_AP    ||
  t.per_cpu_stride_bytes = 64ULL;                                                                                    // | || [A.4.1] E_ST    ||
  t.present_cpus = 12U;                                                                                              // | || [A.4.1] E_PR    ||
  t.online_cpus = 12U;                                                                                               // | || [A.4.1] E_ON    ||
  t.numa_nodes = 1U;                                                                                                 // | || [A.4.1] E_NM    ||
  t.irq_mode = (uint8_t)OMNI_LMK_IRQ_X2APIC;                                                                         // | || [A.4.1] E_IQ    ||
  t.reset_cause = (uint8_t)OMNI_LMK_RESET_COLD_POWER_ON;                                                             // | || [A.4.1] E_RC    ||
  t.dram_preserved_ok = 0U;                                                                                          // | || [A.4.1] E_DR    ||
  t.numa_slit[0][0] = (uint8_t)OMNI_LMK_NUMA_SELF_DIST_ABS;                                                          // | || [A.4.1] E_SL    ||
  ok = ok && (omni_lmk_smp_topology_validate(&t, (const omnicode_landmark_span_t *)OMNI_NULL,                        // | || [A.4.1] E_V1    ||
                                             (const omnicode_lmk_topo_cfg_t *)OMNI_NULL, &err)                       // | || [A.4.1] E_V2    ||
              == OMNI_LMK_TOPO_PROCEED)                                                                              // | || [A.4.1] E_V3    ||
      && !omni_lmk_topology_can_recover_warm_dram(&t);                                                               // | || [A.4.1] E_W0    ||
  t.reset_cause = (uint8_t)OMNI_LMK_RESET_WATCHDOG_0XFC;                                                             // | || [A.4.1] E_RW    ||
  t.dram_preserved_ok = 1U;                                                                                          // | || [A.4.1] E_DW    ||
  ok = ok && omni_lmk_topology_can_recover_warm_dram(&t);                                                            // | || [A.4.1] E_W1    ||
  return ok ? OMNI_LMK_TOPO_PROCEED : OMNI_LMK_TOPO_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0453..0x0458) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> SMP, 0x7000 AP & 8x8 SLIT ok | 0:CATCH -> warm DRAM hold or narrow mode (0x0458)       | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> CPU/NUMA OOB, bad SLIT or cfg (55..57) | NULL:TRIP -> AP clash/void/lock (0453..54)    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=topology.h:O.3 | res=R20 | code=T0.F4C.TOPOLOGY.LOCK_OR_TRAMPOLINE_CLASH | 0xF3     | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=topology.h:B.1 | res=R10 | code=T0.F4C.TOPOLOGY.CPU_OR_NUMA_BOUNDS | 0xF9           | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=topology.h:B.3 | res=R15 | code=T0.F4C.TOPOLOGY.CFG_CORRIDOR | 0xF4                 | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=modules+ring   | res=R5  | code=T0.F4C.TOPOLOGY.NUMA_MATRIX_OR_IRQ_SKEW | 0xFB      | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) Leaf 2 sealed joint, Macro CPI- clarity & VALID+SOUND proof sheet summary.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks OMNI_LMK_FIRMWARE_SEALED in O(1).                       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_lmk_topo_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_LMK_FIRMWARE_SEALED != 0U);                                                               // ==| || [A.5.1] UPR_RET ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_lmk_topo_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_lmk_topo_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_lmk_topo_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_lmk_topo_status s_gnd;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_LMK_TOPO_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_lmk_topo_t4_meet(omni_lmk_topo_sec2_never_fail(), omni_lmk_topo_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_gnd = omni_lmk_topo_t4_meet(omni_lmk_topo_sec1_always_pass(true), s24);                                          // | || [A.5.1] MAC_CGN ||
  return omni_lmk_topo_macro_from_ground(s_gnd);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_topo_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_lmk_topo_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_lmk_topo_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_lmk_topo_sec1_always_pass(true), OMNI_LMK_TOPO_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_lmk_topo_status s2 = omni_lmk_topo_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_lmk_topo_status s3 = omni_lmk_topo_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_LMK_TOPO_SRC_DATA, s2 == OMNI_LMK_TOPO_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_lmk_topo_cfg_t *)OMNI_NULL, (omnicode_lmk_topo_source_t *)OMNI_NULL,                                 // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_lmk_topo_status s4 = omni_lmk_topo_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_lmk_topo_status gnd =                                                                          // | || [A.5.1] VRD_G1  ||
      omni_lmk_topo_t4_meet(s1, omni_lmk_topo_t4_meet(s2, s4));                                                      // | || [A.5.1] VRD_G2  ||
  const enum omnicode_lmk_topo_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [A.5.1] VRD_M1  ||
      up_ok, omni_lmk_topo_macro_from_ground(gnd), OMNI_LMK_TOPO_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_lmk_topo_t4_meet(omni_lmk_topo_cpi_to_si(mc), s3), OMNI_LMK_TOPO_HALT);                          // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline bool omni_lmk_topo_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_SA   ||
  return omni_lmk_topo_upstreams_ready_()                                                                            // | || [A.5.1] SA_1    ||
      && (omni_lmk_topo_sec1_always_pass(true) >= OMNI_LMK_TOPO_AWAIT)                                               // | || [A.5.1] SA_2    ||
      && (omni_lmk_topo_sec2_never_fail() == OMNI_LMK_TOPO_PROCEED)                                                  // | || [A.5.1] SA_3    ||
      && (omni_lmk_topo_edge_probe() == OMNI_LMK_TOPO_PROCEED);                                                    // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves CPU counts, AP trampoline safety, NUMA distance symmetry & warm-DRAM flags      : || [A.6] HUMAN     ||
// ||   :   hold clean before boot modules and Flight Recorder recovery run.                                            : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   AP clash NULL:HALT (0x0454), 8x8 SLIT validation & O(1) Leaf 2 sealed joint.                                : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing port (0x0F baton -> modules.h).    | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_lmk_topo_is_ready().           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x0F passes forward only after SMP, AP trampoline, SLIT & warm-DRAM checks clear.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_topo_cfg_t *cfg, omnicode_lmk_topo_source_t caller_src,                                       // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_topo_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_topo_cfg_t res_cfg = omni_lmk_topo_default_cfg();                                                     // | || [C.1.1] RES_CF  ||
  omnicode_lmk_topo_source_t res_src = OMNI_LMK_TOPO_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_lmk_topo_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_lmk_topo_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_lmk_topo_sec1_always_pass(true), OMNI_LMK_TOPO_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_lmk_topo_status s2 = omni_lmk_topo_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_lmk_topo_status s3 = omni_lmk_topo_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_LMK_TOPO_PROCEED, &res_cfg, &res_src, &triad_err);                                 // | || [C.1.1] RUN_S3B ||
  const enum omnicode_lmk_topo_status s4 = omni_lmk_topo_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_lmk_topo_status s_g =                                                                          // | || [C.1.1] RUN_MG1 ||
      omni_lmk_topo_t4_meet(s1, omni_lmk_topo_t4_meet(s2, s4));                                                      // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_lmk_topo_cpi_signal mc = OMNI_CATCH_OR(                                                        // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_lmk_topo_macro_from_ground(s_g), OMNI_LMK_TOPO_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_lmk_topo_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_lmk_topo_t4_meet(omni_lmk_topo_cpi_to_si(mc), s3), OMNI_LMK_TOPO_HALT);                            // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_lmk_topo_t4_meet(final_st, OMNI_LMK_TOPO_ROLLBACK); }                     // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_LMK_TOPO_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_LMK_TOPO_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP; }                                              // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_LMK_TOPO_PROCEED) { card_err = 0U; }                                                     // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_LMK_TOPO_AWAIT) { card_err = (uint16_t)OMNI_LMK_TOPO_ERR_WARM_AWAIT; }                   // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_LMK_TOPO_ERR_LOCK_OR_TRAMP; }                                                     // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_TOPOLOGY_INTERFACE_REV;                                               // | || [C.1.1] ST_REV  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->max_numa_nodes = res_cfg.max_numa_nodes;                                                                 // | || [C.1.1] ST_NUM  ||
  out_card->max_cpus_low8 = (uint8_t)(res_cfg.max_cpus & 0xFFU);                                                     // | || [C.1.1] ST_CPU  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_LMK_TOPO_UPSTREAM_MASK;                                                    // | || [C.1.1] ST_UPS  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)mc;                                                                                  // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_flight_card_from(                           // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_topo_cfg_t *cfg, omnicode_lmk_topo_source_t caller_src,                                       // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_topo_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FC3  ||
  return omni_lmk_topo_flight_card_resolved_(                                                                        // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_lmk_topo_cfg_t *)OMNI_NULL,                                                         // | || [C.1.1] FCF_D1  ||
      (omnicode_lmk_topo_source_t *)OMNI_NULL, out_card);                                                          // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_flight_card(                                // | || [C.1.1] FN_FCW1 ||
    const omnicode_lmk_topo_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCW2 ||
    omnicode_lmk_topo_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCW3 ||
  return omni_lmk_topo_flight_card_from(cfg, OMNI_LMK_TOPO_SRC_DATA, out_card);                                    // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_execute_from(                               // | || [C.1.1] FN_EXF1 ||
    const omnicode_lmk_topo_cfg_t *cfg, omnicode_lmk_topo_source_t caller_src,                                       // | || [C.1.1] FN_EXF2 ||
    omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EXF3 ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EXF4 ||
    omnicode_lmk_topo_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EXF5 ||
  omnicode_lmk_topo_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] EX_CRD  ||
  omnicode_lmk_topo_cfg_t res_cfg = omni_lmk_topo_default_cfg();                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_lmk_topo_source_t res_src = OMNI_LMK_TOPO_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_lmk_topo_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_lmk_topo_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_LMK_TOPO_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_lmk_topo_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_lmk_topo_t4_meet(card_st, OMNI_LMK_TOPO_ROLLBACK);                                                      // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_LMK_TOPO_HALT, OMNI_LMK_TOPO_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_LMK_TOPO_ERR_CFG_CORRIDOR; }                                     // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_topo_status omni_lmk_topo_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_topo_cfg_t *cfg, omnicode_lmk_topo_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_topo_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_topo_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EX4  ||
  return omni_lmk_topo_execute_from(cfg, OMNI_LMK_TOPO_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_topo_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_topo_cfg_t act_cfg = omni_lmk_topo_default_cfg();                                               // | || [C.1.1] RDY_CF  ||
  omnicode_lmk_topo_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_lmk_topo_status st = omni_lmk_topo_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_LMK_TOPO_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_LMK_TOPO_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> SMP, AP trampoline & SLIT ok; baton 0x0F )             | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> warm DRAM recovery or narrow mode 0x0458 )      | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> CPU/NUMA OOB, bad SLIT or cfg 0x0455..57 ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> AP trampoline clash, void rev or lock 0x0453..0x0454 )     | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives modules.h..landmarks.h & ASM TUs verifiable Floor 4C Leaf 3 identity & clean C++ closure.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[modules.h..handoff.h, landmarks.h, track_2]         | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_TOPOLOGY_HEADER_ID "omnicode.track0.bedrock.landmarks.topology.h"                                   // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_TOPOLOGY_SEALED OMNI_U_CONST(1)                                                                   // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x0F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving CPU limits, AP trampoline borders, NUMA symmetry   : || [C.5] HUMAN     ||
// ||   :   & warm-reset DRAM flags stand clear before passing baton 0x0F upward to modules.h.                          : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) Leaf 2 sealed joint,      : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_LMK_TOPOLOGY_HEADER_ID/SEALED and closing extern "C" cleanly ahead of modules.h.             : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; SMP, AP trampoline & 8x8 SLIT ok, baton 0x0F out.            : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; warm DRAM hold or narrow mode rests (0458).     : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; CPU/NUMA OOB, bad SLIT or cfg (0x0455..0x0457).       : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; AP trampoline clash, void rev or lock disarm (0x0453..0x0454).   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Acts 25:20 (open:WEB) [C114.122[0000+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Being perplexed how to inquire concerning these things, I asked whether he was willing to go to Jerusalem  : || [C.5] THIRD_TXT ||
// ||   :    and there be judged concerning these matters."                                                             : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_TOPOLOGY_H */
