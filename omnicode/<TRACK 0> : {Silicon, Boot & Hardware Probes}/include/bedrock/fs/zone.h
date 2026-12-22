// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4B Leaf 3 T4 Zone Airlock | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 8B .health, @-8 Cap48 & T4 Zone Airlock. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 3 zone.h brief.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/fs/zone.h                          | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.fs.zone.h                                                                | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4B Leaf 3 (8B Track 3 .health, @-8 Cap48, T4 Zone Airlock & Promotion)   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_fs_leaf_3                                                                | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-20                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-20                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4B VaultFS Passive Storage Substrate (Limb 0x0400, Leaf 3 Zone Airlock)   | || [M.4] SYSTEM    ||
// || | @role          8B Track 3 .health LE Wire, @-8 Cap48 Attenuation, Academy CoW Redirect & 0:word -> +1:tov Gate  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4B Leaf 3, Baton 0x08 -> 0x0F)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 8B LE decode, @-8 Cap48 attenuation & 32B mount airlock; 8B wire + 32B mount + 8B/20B cards | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_fs_zone | asm_safe                                                  | || [EXT] FORMAT    ||
// || | @width_ladder  8B .health (LE32+LE32) | 4-State T4 [-2,-1,0,+1] | @-8 Cap48 | ACADEMY_TRIAL CoW | 0:word->+1:tov| || [EXT] LADDER    ||
// || | @envelope      AIRLOCK | 0x6939DA4D Epoch | @-8 Cap48 | 32B Mount POD | BATON=0x0F | 0x0393..0x0398             | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:fs_zone subsystems:3 class:c_header floor:4 leaf:3                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: fs/ofd.h, seal.h, covenant.h, registers/bank.h, isa/dar.h | out: fs/fs.h, track_3 VFS        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Strictly downward rank <= 3 includes only (ZERO sideways Floor 4A capabilities/ include).     | || [M.6] INVAR 2   ||
// || |                3. +1 BEDROCK_ROM write -> NULL:HALT 0x0394 (or 0:AWAIT CoW in ACADEMY_TRIAL); -2 exec -> HALT.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Matthew 16:19                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And I will give unto thee the keys of the kingdom of heaven: and whatsoever thou shalt bind on earth shall : || [Z:-1] ANCHOR   ||
// ||   :    be bound in heaven: and whatsoever thou shalt loose on earth shall be loosed in heaven."                   : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Genesis 6:18                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "But I will establish my covenant with you. You shall come into the ship, you, your sons, your wife, and    : || [Z:-1] LIGHT    ||
// ||   :    your sons' wives with you."                                                                                : || [Z:-1] LIGHT+   ||
// ||   : @principle     Decode 8B Track 3 .health & enforce 4-state T4 airlocks, @-8 Cap48 & 0:word -> +1:tov          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:28efe5c511f49a773c2713a6:3711853ec049eebc73fcd4df194e497644c451be512f1e3a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads Track 3's 8-byte `.health` seal, guards read-only bedrock from accidental      : || [M.8] HUMAN     ||
// ||   :     writes, diverts Academy practice runs into safe scratch copies, and promotes verified work to `+1:tov`.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Capstone Floor 4B Leaf 3 (0x08->0x0F) unifying 8B LE `.health` wire,  : || [M.8] ENGINE    ||
// ||   :     @-8 Cap48 attenuation via registers/bank.h, Academy CoW redirect, ISA DAR bridge & 0x0393..0x0398 band.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 8B .health wire, 4-state T4 airlock, @-8 Cap48, promotion gate & V2 seal locked; yielding -> B2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | T4 Zone & Health Wire Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4B Leaf 3 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4B Leaf 3 zone airlock. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Downward Rank<=3 Firewall    : Includes fs/ofd.h, seal, covenant, regbank, isa/dar.h (0 capabilities)| || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 8B .health, 32B mount, 4 zones (-2..+1), @-8 Cap48, 0393..98.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 8B/32B/8B/20B zero-pad ABI PODs.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience airlock model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4B Leaf 3 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across fs.h while anchoring clangd to fs/zone.h.                              | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_FS_ZONE_H outside !__ASSEMBLER__ for full GAS .S parity.              | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4B Leaf 3 8B .health Wire, @-8 Cap48 & T4 Zone Airlock ABI. */                        // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                            // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_FS_ZONE_H                                                                          // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 2 OFD & Downward Rank<=3 Intake Firewall (ZERO Sideways Capabilities Edge) | Z=0 FIREWALL ]-------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls fs/ofd.h, integrity/seal.h, vault/covenant.h, registers/bank.h & isa/dar.h + extern "C".      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward layering (rank 4 -> <=3 only) while dogfooding @-8 Cap48 & Academy Trial. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe bases before !__ASSEMBLER__; checks O(1) sealed joints at compile/run time.       | || [O.2] DOC_HOW   ||
#include "bedrock/fs/ofd.h"                                                                                          // | || [O.2] FS_OFD    ||
#include "bedrock/integrity/seal.h"                                                                                  // | || [O.2] SEAL      ||
#include "bedrock/vault/covenant.h"                                                                                  // | || [O.2] COVENANT  ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REGBANK   ||
#include "bedrock/isa/dar.h"                                                                                         // | || [O.2] ISA_DAR   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 8B .health, 4-State T4 Zones, @-8 Cap48 & 0x0393..98 | Z=0 AXIOMS ]--------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 8B .health wire, 32B mount airlock, 4 T4 zones (-2..+1), @-8 Cap48 & 0x0393..0x0398.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Track 3 `.health` decoding, ROM write lock & promotion law identical across Track 0 & Track 3.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 3 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 8B .health Wire, T4 Zone States, Cap48, Error & Baton Pins ]---------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4B Leaf 3 fs/zone ABI interface revision pin (Rev 5). */                                  // | || [O.3.1] DOC_REV ||
#define OMNI_FS_ZONE_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] REV=5     ||
#if (OMNI_FS_INTERFACE_REV != OMNI_FS_ZONE_INTERFACE_REV)                                                            // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_FS_INTERFACE_REV diverged from OMNI_FS_ZONE_INTERFACE_REV (5)"                                      // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable 4-state T4 Zone Airlock values (-2 QUARANTINE .. +1 BEDROCK_ROM_TOV). */                        // | || [O.3.1] DOC_ZN  ||
#define OMNI_FS_ZONE_STATE_COUNT OMNI_U_CONST(4)                                                                   // ==| || [PIN] ZON_4     ||
#define OMNI_FS_ZONE_QUARANTINE (-2)                                                                                 // | || [PIN] Z_QUAR    ||
#define OMNI_FS_ZONE_SCRATCH (-1)                                                                                    // | || [PIN] Z_SCR     ||
#define OMNI_FS_ZONE_ACTIVE_WORD (0)                                                                                 // | || [PIN] Z_WORD    ||
#define OMNI_FS_ZONE_BEDROCK_ROM (1)                                                                               // ==| || [PIN] Z_ROM     ||
/** @brief Immutable @-8 CSR capability register slot & golden Track 3 `.health` epoch witness. */                   // | || [O.3.1] DOC_CP  ||
#define OMNI_FS_CAP48_CSR_SLOT (-8)                                                                                // ==| || [PIN] CSR_M8    ||
#define OMNI_FS_HEALTH_GOLDEN_EPOCH OMNI_U_CONST(0x6939DA4D)                                                       // ==| || [PIN] EP_GOLD   ||
/** @brief Exact ABI POD byte sizes for Leaf 3 (8B .health, 32B mount airlock, 8B cfg, 20B FC). */                   // | || [O.3.1] DOC_SZ  ||
#define OMNI_FS_HEALTH_WIRE_BYTES OMNI_U_CONST(8)                                                                  // ==| || [PIN] HLT_8B    ||
#define OMNI_FS_HEALTH_EPOCH_OFFSET OMNI_U_CONST(4)                                                                  // | || [PIN] EP_OFF4   ||
#define OMNI_FS_MOUNT_AIRLOCK_BYTES OMNI_U_CONST(32)                                                               // ==| || [PIN] AIR_32B   ||
#define OMNI_FS_ZONE_CFG_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] CFG_8B    ||
#define OMNI_FS_ZONE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
/** @brief Leaf 3 mode lane bits (0x01 HEALTH | 0x02 CAP48 | 0x04 PROMOTE | 0x08 AIRLOCK). */                        // | || [O.3.1] DOC_MOD ||
#define OMNI_FS_ZONE_MODE_HEALTH OMNI_U_CONST(0x01)                                                                  // | || [PIN] M_HLTH    ||
#define OMNI_FS_ZONE_MODE_CAP48 OMNI_U_CONST(0x02)                                                                   // | || [PIN] M_CAP48   ||
#define OMNI_FS_ZONE_MODE_PROMOTE OMNI_U_CONST(0x04)                                                                 // | || [PIN] M_PROMO   ||
#define OMNI_FS_ZONE_MODE_AIRLOCK OMNI_U_CONST(0x08)                                                               // ==| || [PIN] AIR_LK    ||
#define OMNI_FS_ZONE_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4B Leaf 3 DAG bit & cumulative baton mask (0x08 -> 0x0F = types..zone). */                          // | || [O.3.1] DOC_BT  ||
#define OMNI_FS_ZONE_LEAF_BIT OMNI_U_CONST(0x08)                                                                     // | || [PIN] LEAF_08   ||
#define OMNI_FS_ZONE_BATON_BIT OMNI_FS_ZONE_LEAF_BIT                                                               // ==| || [PIN] BATON_08  ||
#define OMNI_FS_ZONE_UPSTREAM_MASK OMNI_U_CONST(0x07)                                                                // | || [PIN] UP_07     ||
#define OMNI_FS_ZONE_CUMULATIVE_MASK OMNI_U_CONST(0x0F)                                                            // ==| || [PIN] CUMUL_0F  ||
#define OMNI_FS_ZONE_BATON_MASK OMNI_FS_ZONE_CUMULATIVE_MASK                                                         // | || [PIN] BMASK_0F  ||
/** @brief Exact Rank-0 error codes for bedrock/fs/zone.h (0x0393..0x0398). */                                       // | || [O.3.1] DOC_EC  ||
#define OMNI_FS_ZONE_ERR_VOID_REV OMNI_U_CONST(0x0393)                                                               // | || [ERR] 0x0393    ||
#define OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM OMNI_U_CONST(0x0394)                                                         // | || [ERR] 0x0394    ||
#define OMNI_FS_ZONE_ERR_CAP48_DENIED OMNI_U_CONST(0x0395)                                                           // | || [ERR] 0x0395    ||
#define OMNI_FS_ZONE_ERR_HEALTH_PROMOTE OMNI_U_CONST(0x0396)                                                         // | || [ERR] 0x0396    ||
#define OMNI_FS_ZONE_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0397)                                                           // | || [ERR] 0x0397    ||
#define OMNI_FS_ZONE_ERR_AWAIT_HOLD OMNI_U_CONST(0x0398)                                                             // | || [ERR] 0x0398    ||
/** @brief Floor 4B unified error band (0x0381..0x039E) & hub DAR mapping pins. */                                   // | || [O.3.1] DOC_EB  ||
#define OMNI_FS_ERR_BAND_MIN OMNI_U_CONST(0x0381)                                                                    // | || [PIN] FSE_MIN   ||
#define OMNI_FS_ERR_BAND_MAX OMNI_U_CONST(0x039E)                                                                    // | || [PIN] FSE_MAX   ||
#define OMNI_FS_HUB_ERR_VOID_REV OMNI_U_CONST(0x0399)                                                                // | || [PIN] FSE_HVD   ||
#define OMNI_FS_HUB_ERR_PARITY OMNI_U_CONST(0x039C)                                                                  // | || [PIN] FSE_HPR   ||
#define OMNI_FS_ZONE_GRACE_EXHAUST OMNI_U_CONST(3)                                                                   // | || [PIN] GRC_EX3   ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Fault-Probe Tokens (!__ASSEMBLER__) ]-----------------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4B Leaf 3 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_fs_zone_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_FS_ZONE_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 3 ABI version pin. */                                   // | || [AX] REV=5      ||
  OMNI_FS_ZONE_AXIOM_STATES = 4,   /**< Canonical 4-state T4 zone airlock (-2..+1). */                               // | || [AX] ST=4       ||
  OMNI_FS_ZONE_AXIOM_HLT_B = 8,    /**< Fixed 8B Track 3 `.health` LE wire record. */                                // | || [AX] HLT=8      ||
  OMNI_FS_ZONE_AXIOM_AIR_B = 32,   /**< Fixed 32B omnicode_fs_mount_airlock_t POD size. */                           // | || [AX] AIR=32     ||
  OMNI_FS_ZONE_AXIOM_CFG_B = 8,    /**< Fixed 8B Leaf 3 policy POD size. */                                          // | || [AX] CFG=8      ||
  OMNI_FS_ZONE_AXIOM_FC_B = 20,    /**< Fixed 20B Leaf 3 Flight Card size. */                                        // | || [AX] FC=20      ||
  OMNI_FS_ZONE_AXIOM_BATON = 0x0F  /**< Cumulative Floor 4B capstone baton (0x0F). */                                // | || [AX] BATON=0X0F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0393..0x0398). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_FS_ZONE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_16   ||
#define OMNI_FS_ZONE_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] VOID_0    ||
#define OMNI_FS_ZONE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LK     ||
#define OMNI_FS_ZONE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 8B/32B/8B/20B Zone PODs | Z=0 FALLBACK ]-----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 3 valves & defines 8B/32B/8B/20B zero-pad PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, enforce_cap48 & academy_cow bound cleanly to config/bedrock_config.toml.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 3 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FS_ZONE_HAS_GEN_CONFIG 1                                                                                // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FS_ZONE_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FS_ZONE_HAS_GEN_CONFIG 0                                                                                // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_FS_ZONE_DEF_MODE_MASK) && defined(OMNI_FS_ZONE_DEF_MODE_HEX)                                       // | || [O.4.1] BR_HEX  ||
#define OMNI_FS_ZONE_DEF_MODE_MASK OMNI_FS_ZONE_DEF_MODE_HEX                                                         // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_FS_ZONE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                           // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FS_ZONE_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FS_ZONE_DEF_MODE_MASK) || defined(OMNI_FS_ZONE_ENFORCE_CAP48)                                     // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or ENFORCE_CAP48 override was set. */                    // | || [O.4.1] DOC_IN2 ||
#define OMNI_FS_ZONE_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FS_ZONE_ACADEMY_COW) || (OMNI_FS_OFD_CFG_INJECTED > 0)                                            // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D ACADEMY_COW or Leaf 2 override was set. */                             // | || [O.4.1] DOC_IN3 ||
#define OMNI_FS_ZONE_CFG_INJECTED 1                                                                                  // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_FS_ZONE_CFG_INJECTED 0                                                                                  // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Zone Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_FS_ZONE_DEF_MODE_MASK                                                                                   // | || [O.4.2] IF_MOD  ||
#define OMNI_FS_ZONE_DEF_MODE_MASK OMNI_FS_ZONE_MODE_ALL                                                             // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_FS_ZONE_ENFORCE_CAP48                                                                                   // | || [O.4.2] IF_CAP  ||
#define OMNI_FS_ZONE_ENFORCE_CAP48 OMNI_U_CONST(1)                                                                   // | || [DFLT] CAP=1    ||
#endif                                                                                                               // | || [O.4.2] END_CAP ||
#ifndef OMNI_FS_ZONE_ACADEMY_COW                                                                                     // | || [O.4.2] IF_ACD  ||
#define OMNI_FS_ZONE_ACADEMY_COW OMNI_U_CONST(1)                                                                     // | || [DFLT] ACD=1    ||
#endif                                                                                                               // | || [O.4.2] END_ACD ||
#if (OMNI_FS_ZONE_DEF_MODE_MASK > OMNI_FS_ZONE_MODE_ALL)                                                             // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_FS_ZONE_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                            // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_FS_ZONE_DEF_MODE_MASK & OMNI_FS_ZONE_MODE_AIRLOCK) == 0U)                                                 // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_FS_ZONE_DEF_MODE_MASK disarmed mandatory bit 3 AIRLOCK (0x08)"                                      // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_FS_ZONE_ENFORCE_CAP48 > 1U)                                                                                // | || [O.4.2] CLM_CAP ||
#error "O.4 OMNI_FS_ZONE_ENFORCE_CAP48 must lie in [0..1]"                                                           // | || [O.4.2] ERR_CAP ||
#endif                                                                                                               // | || [O.4.2] END_CCP ||
#if (OMNI_FS_ZONE_ACADEMY_COW > 1U)                                                                                  // | || [O.4.2] CLM_ACD ||
#error "O.4 OMNI_FS_ZONE_ACADEMY_COW must lie in [0..1]"                                                             // | || [O.4.2] ERR_ACD ||
#endif                                                                                                               // | || [O.4.2] END_CAC ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 8B/32B/8B/20B Zone PODs ]-------------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fs_zone_source OMNI_ENUM_U32 {                                                                 // | || [O.4.3] EN_SRC  ||
  OMNI_FS_ZONE_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                  // | || [O.4.3] SRC_FLB ||
  OMNI_FS_ZONE_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_FS_ZONE_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                   // | || [O.4.3] SRC_DAT ||
  OMNI_FS_ZONE_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                  // | || [O.4.3] SRC_CFD ||
} omnicode_fs_zone_source_t;                                                                                         // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 4B Leaf 3 fs/zone (+1/0/-1/-2). */                                // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fs_zone_status {                                                                               // | || [O.4.3] EN_ST   ||
  OMNI_FS_ZONE_PROCEED = 1,   /**< +1:PROCEED: .health green, Cap48 ok, airlock or promote ok. */                    // | || [+1] PROCEED    ||
  OMNI_FS_ZONE_AWAIT = 0,     /**< 0:AWAIT: Fallback, ACADEMY_TRIAL CoW redirect or narrow (98). */                  // | || [0] AWAIT       ||
  OMNI_FS_ZONE_ROLLBACK = -1, /**< -1:ROLLBACK: Cap48 denied, bad health/promote or cfg (95..97). */                 // | || [-1] ROLLBACK   ||
  OMNI_FS_ZONE_HALT = -2      /**< NULL:HALT (-2): Void rev, +1 ROM write or -2 exec (93..94). */                    // | || [NULL] HALT     ||
} omnicode_fs_zone_status_t;                                                                                         // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fs_zone_cpi_signal {                                                                           // | || [O.4.3] EN_CPI  ||
  OMNI_FS_ZONE_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed T4 Zone Airlock & .health ground. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_FS_ZONE_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on Academy CoW or narrow mode. */                        // | || [0] CPI_CATCH   ||
  OMNI_FS_ZONE_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on Cap48 deny or bad promotion. */                       // | || [-1] CPI_THROW  ||
  OMNI_FS_ZONE_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on ROM write / void. */                      // | || [NULL] CPI_TRIP ||
} omnicode_fs_zone_cpi_signal_t;                                                                                     // | || [O.4.3] END_CPI ||
/** @brief Portable 8B Track 3 `.health` LE wire record POD (4B align, 0 pad). */                                    // | || [O.4.3] DOC_HW  ||
typedef struct omnicode_fs_health_wire8 {                                                                            // | || [O.4.3] STR_HW  ||
  uint32_t status_word;     /**< LE32 health status (0x00000000 == healthy, bytes 0..3). */                          // | || [POD] HW_ST     ||
  uint32_t checked_epoch_s; /**< LE32 Unix UTC epoch seconds (> 0, bytes 4..7). */                                   // | || [POD] HW_EP     ||
} omnicode_fs_health_wire8_t;                                                                                      // ==| || [POD] END_HW    ||
/** @brief Portable 32B T4 Zone Mount Airlock descriptor POD (8B align, 0 pad). */                                   // | || [O.4.3] DOC_MA  ||
typedef struct omnicode_fs_mount_airlock {                                                                           // | || [O.4.3] STR_MA  ||
  uint64_t cap48_rights;   /**< Attenuated low-48-bit capability rights mask (bytes 0..7). */                        // | || [POD] MA_CAP    ||
  uint64_t cow_slab_lba;   /**< Non-zero CoW slab LBA for Academy Trial redirect (bytes 8..15). */                   // | || [POD] MA_COW    ||
  uint32_t ofd_crc32c;     /**< Sealed 64B OFD1 room CRC-32C witness (bytes 16..19). */                              // | || [POD] MA_CRC    ||
  uint32_t health_epoch_s; /**< Last verified `.health` Unix UTC epoch seconds (bytes 20..23). */                    // | || [POD] MA_EP     ||
  uint16_t mount_id;       /**< Mount slot index in [0..26] (bytes 24..25). */                                       // | || [POD] MA_ID     ||
  uint8_t perm_mask;       /**< Active mount W^X permission bits (byte 26). */                                       // | || [POD] MA_PRM    ||
  int8_t zone_state;       /**< T4 Zone state (-2 QUAR, -1 SCR, 0 WORD, +1 ROM, byte 27). */                         // | || [POD] MA_ZON    ||
  uint8_t mode_flags;      /**< Active mount mode flags (bit 2 = ACADEMY_TRIAL, byte 28). */                         // | || [POD] MA_MOD    ||
  uint8_t health_ok;       /**< Verified `.health` green latch [0..1] (byte 29). */                                  // | || [POD] MA_HOK    ||
  uint8_t seal_v2_ok;      /**< Verified ALGO-02 V2 scripture seal latch [0..1] (byte 30). */                        // | || [POD] MA_SOK    ||
  uint8_t ofd_valid;       /**< Verified 64B OFD1 descriptor latch [0..1] (byte 31). */                              // | || [POD] MA_OOK    ||
} omnicode_fs_mount_airlock_t;                                                                                     // ==| || [POD] END_MA    ||
/** @brief Stack-only 8B POD Leaf 3 fs/zone policy card (2B align, 0 pad). */                                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fs_zone_cfg {                                                                                // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 AIRLOCK, byte 2). */                                // | || [POD] MODE_MSK  ||
  uint8_t enforce_cap48;  /**< Enforce @-8 48-bit Cap48 attenuation [0..1] (default 1, byte 3). */                   // | || [POD] CAP48     ||
  uint8_t academy_cow;    /**< Allow Academy Trial CoW redirect [0..1] (default 1, byte 4). */                       // | || [POD] ACAD_COW  ||
  uint8_t rom_immutable;  /**< Immutable +1 BEDROCK_ROM write lock (must equal 1, byte 5). */                        // | || [POD] ROM_LK    ||
  uint8_t reserved[2];    /**< Zero-initialized ABI pad bytes (must stay 0, bytes 6..7). */                          // | || [POD] PAD_ZERO  ||
} omnicode_fs_zone_cfg_t;                                                                                          // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 3 posture & 0x0F baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fs_zone_flight_card {                                                                        // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t zone_states;   /**< Pinned 4-state T4 airlock count (4, bytes 4..5). */                                   // | || [FC] ZON_4      ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x0393..0x0398, bytes 6..7). */                           // | || [FC] LAST_ERR   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified Leaf 0..2 baton (0x07, byte 9). */                                           // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_fs_zone_source_t (0..3, byte 10). */                              // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 11). */                           // | || [FC] COMMIT     ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control (+1/0/-1/-2, byte 17). */                                 // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite verdict (byte 18). */                                             // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 4B capstone baton (0x0F on commit, byte 19). */                      // | || [FC] BATON_MSK  ||
} omnicode_fs_zone_flight_card_t;                                                                                  // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line default & fallback policy initializers. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_FZ_R ((uint16_t)OMNI_FS_ZONE_AXIOM_REV)                                                                 // | || [O.4.3] FZ_R    ||
#define OMNI_FZ_M ((uint8_t)OMNI_FS_ZONE_DEF_MODE_MASK)                                                              // | || [O.4.3] FZ_M    ||
#define OMNI_FZ_C ((uint8_t)OMNI_FS_ZONE_ENFORCE_CAP48)                                                              // | || [O.4.3] FZ_C    ||
#define OMNI_FZ_A ((uint8_t)OMNI_FS_ZONE_ACADEMY_COW)                                                                // | || [O.4.3] FZ_A    ||
#define OMNI_FS_ZONE_DEFAULT_CFG {OMNI_FZ_R, OMNI_FZ_M, OMNI_FZ_C, OMNI_FZ_A, 1U, {0U, 0U}}                          // | || [O.4.3] DFLT_CF ||
#define OMNI_FZ_FM ((uint8_t)OMNI_FS_ZONE_MODE_ALL)                                                                  // | || [O.4.3] FZ_FM   ||
#define OMNI_FS_ZONE_FALLBACK_CFG {OMNI_FZ_R, OMNI_FZ_FM, 1U, 1U, 1U, {0U, 0U}}                                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & O.6: Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - + || [O.5/O.6] Z=-1  ||
// ||   : For Everyday Builders: Decodes Track 3's 8-byte `.health` record, protects sealed `+1:tov` bedrock from       : || [O.5] HUMAN     ||
// ||   :   accidental overwrites, redirects Academy trials to scratch CoW slabs, and gates promotion on 4 real proofs. : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Capstone Floor 4B Leaf 3 (0x08->0x0F) unifying 8B LE `.health` wire,    : || [O.5] ENGINE    ||
// ||   :   @-8 Cap48 attenuation (registers/bank.h + vault/covenant.h), Academy CoW & 0x0393..0x0398 ahead of fs.h.    : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .health Wire, @-8 Cap48 & T4 Zone Airlock | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 8B .health Wire | [B.2] Cap48, Airlock & Promote | [B.3] T4 Policy | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only Floor 4B Leaf 3 `.health` wire & T4 Zone Airlock ABI.         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   8B .health  : Decodes/encodes exact Track 3 8B LE `.health` wire & checks green predicate.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> T4 Airlock  : Reads @-8 Cap48 from RegBank, enforces +1 ROM / Academy CoW & 0:word->+1:tov.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Default/fallback 8B cfg, meet-lattice, CPI<->SI & Null-Sink resolver.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Exact Track 3 8-Byte Little-Endian .health Wire Codec | Z=0 HEALTH_WIRE ]---------------------+ || [B.1] HEALTH    ||
// || | DOC: WHAT - Decodes/encodes Track 3's 8B LE `.health` file (`u32 status_word`, `u32 checked_epoch_s`).          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero endian assumptions or UB pointer casts: dogfoods omni_load_le32_unaligned/store_le32_unaligned.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 parses bytes 0..3 & 4..7 and checks healthy green status (`status==0 && epoch>0`).            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 8B LE .health Wire Decode, Encode & Green Predicate ]---------------------------------------------- | || [B.1.1] HLT_FN  ||
/** @brief Decode 8-byte LE Track 3 `.health` wire record into omnicode_fs_health_wire8_t. */                        // | || [B.1.1] DOC_HD  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_health_decode_le8(                                 // | || [B.1.1] FN_HD1  ||
    const uint8_t raw[OMNI_FS_HEALTH_WIRE_BYTES],                                                                    // | || [B.1.1] FN_HD2  ||
    omnicode_fs_health_wire8_t *OMNI_RESTRICT out_h,                                                                 // | || [B.1.1] FN_HD3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_HD4  ||
  if ((raw == OMNI_NULL) || (out_h == OMNI_NULL)) {                                                                  // | || [B.1.1] HD_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.1.1] HD_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.1.1] HD_NR   ||
  }                                                                                                                  // | || [B.1.1] HD_ENL  ||
  out_h->status_word = omni_load_le32_unaligned((const void *)raw);                                                  // | || [B.1.1] HD_ST   ||
  out_h->checked_epoch_s =                                                                                           // | || [B.1.1] HD_EP1  ||
      omni_load_le32_unaligned((const void *)(raw + (size_t)OMNI_FS_HEALTH_EPOCH_OFFSET));                           // | || [B.1.1] HD_EP2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HD_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.1.1] HD_OK   ||
}                                                                                                                    // | || [B.1.1] END_HD  ||
/** @brief Encode omnicode_fs_health_wire8_t into 8-byte LE Track 3 `.health` wire record. */                        // | || [B.1.1] DOC_HE  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_health_encode_le8(                                 // | || [B.1.1] FN_HE1  ||
    const omnicode_fs_health_wire8_t *h, uint8_t out_raw[OMNI_FS_HEALTH_WIRE_BYTES],                                 // | || [B.1.1] FN_HE2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_HE3  ||
  if ((h == OMNI_NULL) || (out_raw == OMNI_NULL)) {                                                                  // | || [B.1.1] HE_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.1.1] HE_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.1.1] HE_NR   ||
  }                                                                                                                  // | || [B.1.1] HE_ENL  ||
  omni_store_le32_unaligned((void *)out_raw, h->status_word);                                                        // | || [B.1.1] HE_ST   ||
  omni_store_le32_unaligned(                                                                                         // | || [B.1.1] HE_EP1  ||
      (void *)(out_raw + (size_t)OMNI_FS_HEALTH_EPOCH_OFFSET), h->checked_epoch_s);                                  // | || [B.1.1] HE_EP2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HE_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.1.1] HE_OK   ||
}                                                                                                                    // | || [B.1.1] END_HE  ||
/** @brief Check whether decoded `.health` record is green (status_word==0 && epoch>0). */                           // | || [B.1.1] DOC_HG  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_health_is_green(                                   // | || [B.1.1] FN_HG1  ||
    const omnicode_fs_health_wire8_t *h, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_HG2  ||
  if (h == OMNI_NULL) {                                                                                              // | || [B.1.1] HG_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.1.1] HG_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.1.1] HG_NR   ||
  }                                                                                                                  // | || [B.1.1] HG_ENL  ||
  if ((h->status_word != 0U) || (h->checked_epoch_s == 0U)) {                                                        // | || [B.1.1] HG_BAD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_HEALTH_PROMOTE; }                              // | || [B.1.1] HG_BE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.1.1] HG_BR   ||
  }                                                                                                                  // | || [B.1.1] HG_EBD  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HG_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.1.1] HG_OK   ||
}                                                                                                                    // | || [B.1.1] END_HG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> @-8 Cap48 Attenuation, 4-State T4 Airlock & 0:word -> +1:tov Promotion | Z=0 AIRLOCK ]------+ || [B.2] AIRLOCK   ||
// || | DOC: WHAT - Attenuates @-8 Cap48 via RegBank, guards +1 ROM / -2 Quarantine & gates `0:word -> +1:tov`.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces immutable +1 ROM, Academy Trial CoW safety & 4-proof promotion with zero escalation.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 dogfoods omni_regbank_read(OMNI_REG_WHOSE), OMNI_VAULT_COVENANT_RIGHTS_MASK48 & ACADEMY.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: @-8 Cap48 Attenuation, T4 Zone Access Check & 0:word -> +1:tov Promotion Gate ]-------------------- | || [B.2.1] AIR_FN  ||
/** @brief Attenuate requested 48-bit rights against RegBank @-8 CSR (0x0395 on deny/hi16). */                       // | || [B.2.1] DOC_CA  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_attenuate_cap48(                              // | || [B.2.1] FN_CA1  ||
    const omnicode_regbank_t *bank, uint64_t req_rights,                                                             // | || [B.2.1] FN_CA2  ||
    uint64_t *OMNI_RESTRICT out_granted, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_CA3  ||
  uint64_t csr_cap = 0ULL;                                                                                           // | || [B.2.1] CA_CSR  ||
  uint64_t granted = 0ULL;                                                                                           // | || [B.2.1] CA_GRT  ||
  if ((bank == OMNI_NULL) || (out_granted == OMNI_NULL)) {                                                           // | || [B.2.1] CA_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] CA_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] CA_NR   ||
  }                                                                                                                  // | || [B.2.1] CA_ENL  ||
  if (!omni_regbank_read(bank, (int8_t)OMNI_REG_WHOSE, &csr_cap)                                                     // | || [B.2.1] CA_RD1  ||
      || ((csr_cap & OMNI_VAULT_COVENANT_RIGHTS_HI16) != 0ULL)                                                       // | || [B.2.1] CA_RD2  ||
      || ((req_rights & OMNI_VAULT_COVENANT_RIGHTS_HI16) != 0ULL)) {                                                 // | || [B.2.1] CA_RD3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED; }                                // | || [B.2.1] CA_RE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] CA_RR   ||
  }                                                                                                                  // | || [B.2.1] CA_ERD  ||
  granted = csr_cap & req_rights & OMNI_VAULT_COVENANT_RIGHTS_MASK48;                                                // | || [B.2.1] CA_AND  ||
  *out_granted = granted;                                                                                            // | || [B.2.1] CA_WR   ||
  if ((granted & req_rights) != req_rights) {                                                                        // | || [B.2.1] CA_DN   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED; }                                // | || [B.2.1] CA_DE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] CA_DR   ||
  }                                                                                                                  // | || [B.2.1] CA_EDN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] CA_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.2.1] CA_OK   ||
}                                                                                                                    // | || [B.2.1] END_CA  ||
/** @brief Enforce 4-state T4 Airlock (+1 ROM write -> HALT or Academy CoW; -2 exec -> HALT). */                     // | || [B.2.1] DOC_ZA  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_access_check(                                 // | || [B.2.1] FN_ZA1  ||
    const omnicode_fs_mount_airlock_t *mnt, uint8_t req_perm, uint8_t req_mode_flags,                                // | || [B.2.1] FN_ZA2  ||
    uint64_t *OMNI_RESTRICT out_effective_lba, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_ZA3  ||
  const bool want_write = ((req_perm & (uint8_t)OMNI_FS_PERM_WRITE) != 0U);                                          // | || [B.2.1] ZA_WW   ||
  const bool want_exec = ((req_perm & (uint8_t)OMNI_FS_PERM_EXEC) != 0U);                                            // | || [B.2.1] ZA_WX   ||
  const bool academy_on = (((req_mode_flags | ((mnt != OMNI_NULL) ? mnt->mode_flags : 0U))                           // | || [B.2.1] ZA_AC1  ||
                            & (uint8_t)OMNI_MODE_ACADEMY_TRIAL) != 0U);                                              // | || [B.2.1] ZA_AC2  ||
  if ((mnt == OMNI_NULL) || (mnt->mount_id >= (uint16_t)OMNI_FS_MAX_MOUNTS_ABS)                                      // | || [B.2.1] ZA_N1   ||
      || (mnt->zone_state < (int8_t)OMNI_FS_ZONE_QUARANTINE)                                                         // | || [B.2.1] ZA_N2   ||
      || (mnt->zone_state > (int8_t)OMNI_FS_ZONE_BEDROCK_ROM)) {                                                     // | || [B.2.1] ZA_N3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] ZA_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] ZA_NR   ||
  }                                                                                                                  // | || [B.2.1] ZA_ENL  ||
  if (want_write && want_exec) {                                                                                     // | || [B.2.1] ZA_WXB  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                              // | || [B.2.1] ZA_WXE  ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [B.2.1] ZA_WXH  ||
  }                                                                                                                  // | || [B.2.1] ZA_EWX  ||
  if (mnt->zone_state == (int8_t)OMNI_FS_ZONE_QUARANTINE) {                                                          // | || [B.2.1] ZA_QR   ||
    if (want_exec) {                                                                                                 // | || [B.2.1] ZA_QX   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                            // | || [B.2.1] ZA_QXE  ||
      return OMNI_FS_ZONE_HALT;                                                                                      // | || [B.2.1] ZA_QXH  ||
    }                                                                                                                // | || [B.2.1] ZA_EQX  ||
    if (want_write) {                                                                                                // | || [B.2.1] ZA_QW   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED; }                              // | || [B.2.1] ZA_QWE  ||
      return OMNI_FS_ZONE_ROLLBACK;                                                                                  // | || [B.2.1] ZA_QWR  ||
    }                                                                                                                // | || [B.2.1] ZA_EQW  ||
  }                                                                                                                  // | || [B.2.1] ZA_EQR  ||
  if ((mnt->zone_state == (int8_t)OMNI_FS_ZONE_BEDROCK_ROM) && want_write) {                                         // | || [B.2.1] ZA_RM   ||
    if (academy_on && (mnt->cow_slab_lba != 0ULL)) {                                                                 // | || [B.2.1] ZA_COW  ||
      if (out_effective_lba != OMNI_NULL) { *out_effective_lba = mnt->cow_slab_lba; }                                // | || [B.2.1] ZA_CWL  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                                // | || [B.2.1] ZA_CWE  ||
      return OMNI_FS_ZONE_AWAIT;                                                                                     // | || [B.2.1] ZA_CWA  ||
    }                                                                                                                // | || [B.2.1] ZA_ECW  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                              // | || [B.2.1] ZA_RME  ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [B.2.1] ZA_RMH  ||
  }                                                                                                                  // | || [B.2.1] ZA_ERM  ||
  if (((req_perm & mnt->perm_mask) != req_perm)                                                                      // | || [B.2.1] ZA_PR1  ||
      || (((uint64_t)req_perm & mnt->cap48_rights) != (uint64_t)req_perm)) {                                         // | || [B.2.1] ZA_PR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED; }                                // | || [B.2.1] ZA_PRE  ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] ZA_PRR  ||
  }                                                                                                                  // | || [B.2.1] ZA_EPR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] ZA_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.2.1] ZA_OK   ||
}                                                                                                                    // | || [B.2.1] END_ZA  ||
/** @brief Atomically promote `0:word` mount -> `+1:tov` ROM on 4 proofs + PROMOTE right. */                         // | || [B.2.1] DOC_ZP  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_promote_word_to_tov(                          // | || [B.2.1] FN_ZP1  ||
    omnicode_fs_mount_airlock_t *OMNI_RESTRICT mnt, const omnicode_fs_health_wire8_t *health,                        // | || [B.2.1] FN_ZP2  ||
    uint64_t actor_cap48, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                           // | || [B.2.1] FN_ZP3  ||
  if ((mnt == OMNI_NULL) || (health == OMNI_NULL)) {                                                                 // | || [B.2.1] ZP_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] ZP_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] ZP_NR   ||
  }                                                                                                                  // | || [B.2.1] ZP_ENL  ||
  if (((actor_cap48 & OMNI_VAULT_COVENANT_RIGHTS_HI16) != 0ULL)                                                      // | || [B.2.1] ZP_CP1  ||
      || ((actor_cap48 & (uint64_t)OMNI_FS_PERM_PROMOTE) == 0ULL)) {                                                 // | || [B.2.1] ZP_CP2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED; }                                // | || [B.2.1] ZP_CE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] ZP_CR   ||
  }                                                                                                                  // | || [B.2.1] ZP_ECP  ||
  if ((mnt->zone_state != (int8_t)OMNI_FS_ZONE_ACTIVE_WORD) || (mnt->ofd_valid != 1U)                                // | || [B.2.1] ZP_G1   ||
      || (mnt->seal_v2_ok != 1U) || (health->status_word != 0U)                                                      // | || [B.2.1] ZP_G2A  ||
      || (health->checked_epoch_s == 0U)) {                                                                          // | || [B.2.1] ZP_G2B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_HEALTH_PROMOTE; }                              // | || [B.2.1] ZP_GE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] ZP_GR   ||
  }                                                                                                                  // | || [B.2.1] ZP_EG   ||
  mnt->zone_state = (int8_t)OMNI_FS_ZONE_BEDROCK_ROM;                                                                // | || [B.2.1] ZP_W1   ||
  mnt->health_ok = 1U;                                                                                               // | || [B.2.1] ZP_W2   ||
  mnt->health_epoch_s = health->checked_epoch_s;                                                                     // | || [B.2.1] ZP_W3   ||
  mnt->perm_mask = (uint8_t)(mnt->perm_mask & (uint8_t)(~(uint8_t)OMNI_FS_PERM_WRITE));                              // | || [B.2.1] ZP_W4   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] ZP_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.2.1] ZP_OK   ||
}                                                                                                                    // | || [B.2.1] END_ZP  ||
/** @brief Pack Floor 4B fault into 16B CSR @-4 syndrome & prescribe 24B passive DAR ticket. */                      // | || [B.2.1] DOC_DT  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_issue_dar_ticket(                             // | || [B.2.1] FN_DT1  ||
    uint16_t fs_err_code, int8_t fs_t4_status, uint8_t attempt_idx, uint8_t req_mode_flags,                          // | || [B.2.1] FN_DT2  ||
    uint8_t arch_id, omnicode_trap_syndrome_t *OMNI_RESTRICT out_syn,                                                // | || [B.2.1] FN_DT3  ||
    omnicode_dar_ticket_t *OMNI_RESTRICT out_ticket,                                                                 // | || [B.2.1] FN_DT4A ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_DT4B ||
  omnicode_trap_syndrome_t syn_tmp = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                     // | || [B.2.1] DT_SYN  ||
  omnicode_dar_ticket_t tkt_tmp = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                // | || [B.2.1] DT_TKT  ||
  const omnicode_isa_dar_cfg_t dcfg = omni_isa_dar_fallback_cfg();                                                   // | || [B.2.1] DT_CFG  ||
  uint8_t snt = (uint8_t)OMNI_SENTINEL_PROCEED;                                                                      // | || [B.2.1] DT_SNT  ||
  uint8_t ring = (uint8_t)OMNI_ISA_RING_MICRO;                                                                       // | || [B.2.1] DT_RNG  ||
  uint16_t ierr = 0U;                                                                                                // | || [B.2.1] DT_IER  ||
  enum omnicode_isa_dar_status dst;                                                                                  // | || [B.2.1] DT_DST  ||
  if ((out_syn == OMNI_NULL) || (out_ticket == OMNI_NULL)                                                            // | || [B.2.1] DT_N1   ||
      || (fs_t4_status < (int8_t)OMNI_FS_T4_ZONE_MIN_ABS)                                                            // | || [B.2.1] DT_N2   ||
      || (fs_t4_status > (int8_t)OMNI_FS_T4_ZONE_MAX_ABS)) {                                                         // | || [B.2.1] DT_N3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] DT_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] DT_NR   ||
  }                                                                                                                  // | || [B.2.1] DT_ENL  ||
  if (fs_t4_status == (int8_t)OMNI_FS_T4_ZONE_MAX_ABS) {                                                             // | || [B.2.1] DT_P1   ||
    if (fs_err_code != 0U) {                                                                                         // | || [B.2.1] DT_P2   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] DT_PE   ||
      return OMNI_FS_ZONE_ROLLBACK;                                                                                  // | || [B.2.1] DT_PR   ||
    }                                                                                                                // | || [B.2.1] DT_EP2  ||
    snt = (uint8_t)OMNI_SENTINEL_PROCEED;                                                                            // | || [B.2.1] DT_PS   ||
    ring = (uint8_t)OMNI_ISA_RING_MICRO;                                                                             // | || [B.2.1] DT_PRG  ||
  } else {                                                                                                           // | || [B.2.1] DT_NF   ||
    if ((fs_err_code < (uint16_t)OMNI_FS_ERR_BAND_MIN)                                                               // | || [B.2.1] DT_B1   ||
        || (fs_err_code > (uint16_t)OMNI_FS_ERR_BAND_MAX)) {                                                         // | || [B.2.1] DT_B2   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                              // | || [B.2.1] DT_BE   ||
      return OMNI_FS_ZONE_ROLLBACK;                                                                                  // | || [B.2.1] DT_BR   ||
    }                                                                                                                // | || [B.2.1] DT_EB   ||
    if (fs_t4_status == 0) {                                                                                         // | || [B.2.1] DT_AW   ||
      snt = (uint8_t)OMNI_SENTINEL_AWAIT;                                                                            // | || [B.2.1] DT_AWS  ||
      ring = (uint8_t)OMNI_ISA_RING_MICRO;                                                                           // | || [B.2.1] DT_AWR  ||
    } else if (fs_t4_status == (int8_t)OMNI_FS_T4_ZONE_MIN_ABS) {                                                    // | || [B.2.1] DT_HL   ||
      const bool is_void = (fs_err_code == (uint16_t)OMNI_FS_TYPES_ERR_VOID_REV)                                     // | || [B.2.1] DT_VD1  ||
          || (fs_err_code == (uint16_t)OMNI_FS_SECTOR_ERR_VOID_REV)                                                  // | || [B.2.1] DT_VD2  ||
          || (fs_err_code == (uint16_t)OMNI_FS_OFD_ERR_VOID_REV)                                                     // | || [B.2.1] DT_VD3  ||
          || (fs_err_code == (uint16_t)OMNI_FS_ZONE_ERR_VOID_REV)                                                    // | || [B.2.1] DT_VD4  ||
          || (fs_err_code == (uint16_t)OMNI_FS_HUB_ERR_VOID_REV);                                                    // | || [B.2.1] DT_VD5  ||
      snt = is_void ? (uint8_t)OMNI_SENTINEL_NULL : (uint8_t)OMNI_SENTINEL_HALT;                                     // | || [B.2.1] DT_HS   ||
      ring = (uint8_t)OMNI_ISA_RING_MAJOR;                                                                           // | || [B.2.1] DT_HRG  ||
    } else {                                                                                                         // | || [B.2.1] DT_RB   ||
      const bool is_parity = (fs_err_code == (uint16_t)OMNI_FS_SECTOR_ERR_MERKLE_GEN)                                // | || [B.2.1] DT_PA1  ||
          || (fs_err_code == (uint16_t)OMNI_FS_OFD_ERR_MAGIC_OR_SCHEMA)                                              // | || [B.2.1] DT_PA2  ||
          || (fs_err_code == (uint16_t)OMNI_FS_OFD_ERR_XATTR_SEAL)                                                   // | || [B.2.1] DT_PA3  ||
          || (fs_err_code == (uint16_t)OMNI_FS_ZONE_ERR_HEALTH_PROMOTE)                                              // | || [B.2.1] DT_PA4  ||
          || (fs_err_code == (uint16_t)OMNI_FS_HUB_ERR_PARITY);                                                      // | || [B.2.1] DT_PA5  ||
      snt = is_parity ? (uint8_t)OMNI_TRAP_PARITY_CRC : (uint8_t)OMNI_TRAP_BOUNDS;                                   // | || [B.2.1] DT_RS   ||
      ring = (uint8_t)OMNI_ISA_RING_MINOR;                                                                           // | || [B.2.1] DT_RRG  ||
    }                                                                                                                // | || [B.2.1] DT_EBR  ||
  }                                                                                                                  // | || [B.2.1] DT_EP1  ||
  if (omni_isa_syndrome_pack_canonical(                                                                              // | || [B.2.1] DT_PK1  ||
          snt, arch_id, (fs_t4_status < 0), (uint8_t)OMNI_REG_PRIV_SUPERVISOR, fs_err_code,                          // | || [B.2.1] DT_PK2  ||
          (uint16_t)OMNI_ISA_OP_GUARD, 0U, &syn_tmp, &ierr) != OMNI_ISA_SYNDROME_PROCEED) {                          // | || [B.2.1] DT_PK3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] DT_PKE  ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] DT_PKR  ||
  }                                                                                                                  // | || [B.2.1] DT_EPK  ||
  dst = omni_isa_dar_prescribe(&syn_tmp, ring, attempt_idx, req_mode_flags, &dcfg, &tkt_tmp, &ierr);                 // | || [B.2.1] DT_PRB  ||
  if (dst == OMNI_ISA_DAR_ROLLBACK) {                                                                                // | || [B.2.1] DT_DRB  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] DT_DRE  ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.2.1] DT_DRR  ||
  }                                                                                                                  // | || [B.2.1] DT_EDR  ||
  *out_syn = syn_tmp;                                                                                                // | || [B.2.1] DT_WSY  ||
  *out_ticket = tkt_tmp;                                                                                             // | || [B.2.1] DT_WTK  ||
  if (dst == OMNI_ISA_DAR_HALT) {                                                                                    // | || [B.2.1] DT_DHL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                              // | || [B.2.1] DT_DHE  ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [B.2.1] DT_DHR  ||
  }                                                                                                                  // | || [B.2.1] DT_EDH  ||
  if (dst == OMNI_ISA_DAR_AWAIT) {                                                                                   // | || [B.2.1] DT_DAW  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                                  // | || [B.2.1] DT_DAE  ||
    return OMNI_FS_ZONE_AWAIT;                                                                                       // | || [B.2.1] DT_DAR  ||
  }                                                                                                                  // | || [B.2.1] DT_EDA  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] DT_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.2.1] DT_OK   ||
}                                                                                                                    // | || [B.2.1] END_DT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 3.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice cleanly across Leaf 3 config resolution.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active 8B Leaf 3 fs/zone policy card. */                                                  // | || [B.3.1] DOC_DC  ||
OMNI_NODISCARD static inline omnicode_fs_zone_cfg_t omni_fs_zone_default_cfg(void) OMNI_NOEXCEPT {                   // | || [B.3.1] FN_DC   ||
  const omnicode_fs_zone_cfg_t c = OMNI_FS_ZONE_DEFAULT_CFG;                                                         // | || [B.3.1] DC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] DC_RET  ||
}                                                                                                                    // | || [B.3.1] END_DC  ||
/** @brief Return pure un-overridden 8B Leaf 3 survival fallback policy card. */                                     // | || [B.3.1] DOC_FC  ||
OMNI_NODISCARD static inline omnicode_fs_zone_cfg_t omni_fs_zone_fallback_cfg(void) OMNI_NOEXCEPT {                  // | || [B.3.1] FN_FC   ||
  const omnicode_fs_zone_cfg_t c = OMNI_FS_ZONE_FALLBACK_CFG;                                                        // | || [B.3.1] FC_C    ||
  return c;                                                                                                        // ==| || [B.3.1] FC_RET  ||
}                                                                                                                    // | || [B.3.1] END_FC  ||
/** @brief Combine two Leaf 3 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_t4_meet(                                      // | || [B.3.1] FN_MT   ||
    enum omnicode_fs_zone_status a, enum omnicode_fs_zone_status b) OMNI_NOEXCEPT {                                  // | || [B.3.1] ARG_MT  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project Macro CPI- signal onto Micro -SI control floor. */                                                // | || [B.3.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_cpi_to_si(                                    // | || [B.3.1] FN_CS   ||
    enum omnicode_fs_zone_cpi_signal cpi) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_CS  ||
  if (cpi == OMNI_FS_ZONE_CPI_TRIP) { return OMNI_FS_ZONE_HALT; }                                                    // | || [B.3.1] CS_TRP  ||
  if (cpi == OMNI_FS_ZONE_CPI_THROW) { return OMNI_FS_ZONE_ROLLBACK; }                                               // | || [B.3.1] CS_THW  ||
  if (cpi == OMNI_FS_ZONE_CPI_CATCH) { return OMNI_FS_ZONE_AWAIT; }                                                  // | || [B.3.1] CS_CAT  ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.3.1] CS_CLR  ||
}                                                                                                                    // | || [B.3.1] END_CS  ||
/** @brief Derive Macro CPI- ground clarity from section ground status + config provenance. */                       // | || [B.3.1] DOC_MG  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_cpi_signal                                                        // | || [B.3.1] FN_MG0  ||
omni_fs_zone_macro_from_ground(enum omnicode_fs_zone_status ground) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_MG   ||
  if (ground == OMNI_FS_ZONE_HALT) { return OMNI_FS_ZONE_CPI_TRIP; }                                                 // | || [B.3.1] MG_HLT  ||
  if (ground == OMNI_FS_ZONE_ROLLBACK) { return OMNI_FS_ZONE_CPI_THROW; }                                            // | || [B.3.1] MG_RBK  ||
  if ((ground == OMNI_FS_ZONE_AWAIT) || (OMNI_FS_ZONE_CFG_INJECTED > 0)) {                                           // | || [B.3.1] MG_CAT  ||
    return OMNI_FS_ZONE_CPI_CATCH;                                                                                   // | || [B.3.1] MG_CR   ||
  }                                                                                                                  // | || [B.3.1] MG_EC   ||
  return OMNI_FS_ZONE_CPI_CLEAR;                                                                                   // ==| || [B.3.1] MG_OK   ||
}                                                                                                                    // | || [B.3.1] END_MG  ||
/** @brief Provenance tag classifiers (valid, fallback, config bit, data bit). */                                    // | || [B.3.1] DOC_PR  ||
OMNI_NODISCARD static inline bool omni_fs_zone_source_is_valid(                                                      // | || [B.3.1] FN_SV   ||
    omnicode_fs_zone_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SV  ||
  return (unsigned int)s <= (unsigned int)OMNI_FS_ZONE_SRC_CONFIG_DATA;                                            // ==| || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline bool omni_fs_zone_source_is_fallback(                                                   // | || [B.3.1] FN_SF   ||
    omnicode_fs_zone_source_t s) OMNI_NOEXCEPT { return s == OMNI_FS_ZONE_SRC_FALLBACK; }                            // | || [B.3.1] SF_RET  ||
OMNI_NODISCARD static inline bool omni_fs_zone_source_has_config(                                                    // | || [B.3.1] FN_SC   ||
    omnicode_fs_zone_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SC  ||
  return omni_fs_zone_source_is_valid(s) && (((unsigned int)s & 1U) != 0U);                                        // ==| || [B.3.1] SC_RET  ||
}                                                                                                                    // | || [B.3.1] END_SC  ||
OMNI_NODISCARD static inline bool omni_fs_zone_source_has_data(                                                      // | || [B.3.1] FN_SD   ||
    omnicode_fs_zone_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_SD  ||
  return (s == OMNI_FS_ZONE_SRC_DATA) || (s == OMNI_FS_ZONE_SRC_CONFIG_DATA);                                      // ==| || [B.3.1] SD_RET  ||
}                                                                                                                    // | || [B.3.1] END_SD  ||
// || | ---[ B.3.2: 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 3 fs/zone policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                    // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_validate_cfg(                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_fs_zone_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                              // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_NE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_EN   ||
  if ((cfg->interface_rev == OMNI_FS_ZONE_VOID_REV0)                                                                 // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_FS_ZONE_VOID_REV16)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_VOID_REV; }                                    // | || [B.3.2] VC_VE   ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if (((cfg->mode_mask & (uint8_t)OMNI_FS_ZONE_MODE_AIRLOCK) == 0U)                                                  // | || [B.3.2] VC_LK1  ||
      || (cfg->rom_immutable != 1U)) {                                                                               // | || [B.3.2] VC_LK2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                              // | || [B.3.2] VC_LE   ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_FS_ZONE_INTERFACE_REV)                                                   // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_FS_ZONE_MODE_ALL) || (cfg->enforce_cap48 > 1U)                              // | || [B.3.2] VC_B2   ||
      || (cfg->academy_cow > 1U) || (cfg->reserved[0] != 0U) || (cfg->reserved[1] != 0U)) {                          // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_BE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_FS_ZONE_MODE_ALL) {                                                            // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                                  // | || [B.3.2] VC_AE   ||
    return OMNI_FS_ZONE_AWAIT;                                                                                       // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_FS_ZONE_PROCEED;                                                                                     // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_resolve_cfg_err_(                             // | || [B.3.2] FN_RE1  ||
    const omnicode_fs_zone_cfg_t *raw_cfg, omnicode_fs_zone_source_t caller_src,                                     // | || [B.3.2] FN_RE2  ||
    omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.3.2] FN_RE3  ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src,                                                                // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_fs_zone_cfg_t def_cfg = omni_fs_zone_default_cfg();                                                 // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_FS_ZONE_CFG_INJECTED > 0);                                                             // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_fs_zone_status vst;                                                                                  // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_fs_zone_source_is_valid(caller_src)) {                                         // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_fs_zone_validate_cfg(raw_cfg, &verr) == OMNI_FS_ZONE_HALT)) {                                       // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_FS_ZONE_HALT;                                                                                      // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_SE   ||
    return OMNI_FS_ZONE_ROLLBACK;                                                                                    // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_FS_ZONE_SRC_CONFIG, OMNI_FS_ZONE_SRC_FALLBACK);                        // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                                  // | || [B.3.2] RE_FE   ||
    return OMNI_FS_ZONE_AWAIT;                                                                                       // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_fs_zone_validate_cfg(raw_cfg, &verr);                                                                   // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_FS_ZONE_HALT, OMNI_FS_ZONE_HALT);                                                   // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_FS_ZONE_AWAIT, vst);                                                                      // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_fs_zone_source_t eff_src = OMNI_CATCH_OR(                                                         // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_FS_ZONE_SRC_FALLBACK, OMNI_FS_ZONE_SRC_DATA, caller_src);                                 // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_fs_zone_source_has_config(eff_src)) {                                                                   // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                                // | || [B.3.2] RE_CE   ||
      return OMNI_FS_ZONE_AWAIT;                                                                                     // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 3 policy card with explicit 2-bit caller provenance. */                                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_resolve_cfg_from(                             // | || [B.3.2] FN_RF1  ||
    const omnicode_fs_zone_cfg_t *raw_cfg, omnicode_fs_zone_source_t caller_src,                                     // | || [B.3.2] FN_RF2  ||
    omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [B.3.2] FN_RF3  ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RF4  ||
  return omni_fs_zone_resolve_cfg_err_(                                                                              // | || [B.3.2] RF_R1   ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 3 policy card using default SRC_DATA provenance. */                                          // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_resolve_cfg(                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_fs_zone_cfg_t *raw_cfg, omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_cfg,                            // | || [B.3.2] FN_RS2  ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RS3  ||
  return omni_fs_zone_resolve_cfg_from(raw_cfg, OMNI_FS_ZONE_SRC_DATA, out_cfg, out_src);                          // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Reads Track 3's 8-byte `.health` stamp, locks sealed `+1:tov` bedrock against writes,  : || [B.4] HUMAN     ||
// ||   :   diverts Academy trials to safe scratch slabs, and promotes finished work only when all 4 proofs clear.      : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap capstone Leaf 3 (0x08->0x0F) unifying LE `.health`, @-8       : || [B.4] ENGINE    ||
// ||   :   Cap48 attenuation, T4 airlock & `0:word -> +1:tov` with strictly downward rank <= 3 edges; yielding -> B4.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 3 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: FS Zone 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (8B/32B/8B/20B, 4 zones, @-8, 0x0F) + sec1.                | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live Track 3 `.health` bytes, +1 ROM write HALT, Academy CoW, Cap48 & cfg.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x0F capstone baton & `0:word -> +1:tov` promotion + DAR 0393..98.    | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) upstream sealed joints, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.        | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/.health/zone/@-8 calipers and runtime sec1_always_pass() across Leaf 3.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero ABI padding drift, slot skew, or seal bypass survives compilation on 32b or 64b hosts.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 8B/32B/8B/20B PODs & O.3 constants; sec1 gate mirrors T4_COND at runtime.        | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_health_wire8_t) == 8U, fs_zone_hlt_8b, "8B");                                  // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_mount_airlock_t) == 32U, fs_zone_air_32b, "32B");                              // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_zone_cfg_t) == 8U, fs_zone_cfg_8b, "8B");                                      // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fs_zone_flight_card_t) == 20U, fs_zone_fc_20b, "20B");                            // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_FS_ZONE_INTERFACE_REV == 5U, fs_zone_rev5, "rev5");                                          // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_FS_ZONE_STATE_COUNT == 4U, fs_zone_st4, "st4");                                              // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_FS_CAP48_CSR_SLOT == OMNI_REG_WHOSE, fs_zone_csr_m8, "csr_m8");                              // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_FS_HEALTH_GOLDEN_EPOCH == 0x6939DA4DU, fs_zone_ep, "epoch");                                 // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_FS_ZONE_CUMULATIVE_MASK == 0x0FU, fs_zone_b0f, "0x0F");                                      // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE((OMNI_FS_OFD_SEALED == 1U) && (OMNI_ISA_DAR_SEALED == 1U), fs_zone_up, "ofd_dar");                     // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 3 ABI bounds & upstream seals. */                            // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status                                                            // | || [A.1.1] FN_S1   ||
omni_fs_zone_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                  // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_FS_ZONE_INTERFACE_REV == OMNI_U_CONST(5))                                                    // | || [A.1.1] S1_OK1  ||
      && ((uint32_t)OMNI_FS_OFD_SEALED != 0U) && ((uint32_t)OMNI_SEAL_SEALED != 0U)                                  // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_VAULT_COVENANT_SEALED != 0U)                                                                // | || [A.1.1] S1_OK3  ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED != 0U)                                                                // | || [A.1.1] S1_OK4  ||
      && ((uint32_t)OMNI_ISA_DAR_SEALED != 0U);                                                                      // | || [A.1.1] S1_OK5  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_FS_ZONE_HALT);                                                                         // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_FS_ZONE_PROCEED : OMNI_FS_ZONE_AWAIT;                                              // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (.health Wire, ROM Lock, Academy CoW & Cap48) | Z=0 VALIDATE ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies Track 3 `.health` bytes, +1 ROM write HALT, Academy CoW redirect, Cap48 & cfg traps.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves immutable ROM protection, quarantine exec lock & @-8 Cap48 attenuation never relax.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises health_decode_le8, attenuate_cap48, access_check & validate_cfg cleanly.                  | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED .health/ROM/Cap48 traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT ROM breach.       | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Track 3 .health Wire, Airlock, Cap48 & Negative Fault Bench ]--------------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying .health wire, ROM lock, Academy CoW & Cap48. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status                                                            // | || [A.2.1] FN_S20  ||
omni_fs_zone_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2   ||
  const uint8_t raw8[8] = {0x00U, 0x00U, 0x00U, 0x00U, 0x4DU, 0xDAU, 0x39U, 0x69U};                                  // | || [A.2.1] RAW_8   ||
  omnicode_fs_health_wire8_t h = {1U, 0U};                                                                           // | || [A.2.1] VAR_H   ||
  omnicode_regbank_t bank;                                                                                           // | || [A.2.1] VAR_BK  ||
  uint64_t granted = 0ULL;                                                                                           // | || [A.2.1] VAR_GR  ||
  uint64_t eff_lba = 0ULL;                                                                                           // | || [A.2.1] VAR_LB  ||
  omnicode_fs_mount_airlock_t mnt = {                                                                                // | || [A.2.1] VAR_MN1 ||
      0x0FULL, 512ULL, 0x1234U, 0x6939DA4DU, 0U, 0x01U, 1, 0U, 1U, 1U, 1U};                                          // | || [A.2.1] VAR_MN2 ||
  omnicode_fs_zone_cfg_t bad = omni_fs_zone_fallback_cfg();                                                          // | || [A.2.1] VAR_BD  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = (omni_fs_health_decode_le8(raw8, &h, &err) == OMNI_FS_ZONE_PROCEED)                                      // | || [A.2.1] T_HL1   ||
      && (h.status_word == 0U) && (h.checked_epoch_s == (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH)                       // | || [A.2.1] T_HL2   ||
      && (omni_fs_health_is_green(&h, &err) == OMNI_FS_ZONE_PROCEED);                                                // | || [A.2.1] T_HL3   ||
  omni_regbank_init(&bank);                                                                                          // | || [A.2.1] T_BK0   ||
  ok = ok && omni_regbank_write(&bank, (int8_t)OMNI_REG_WHOSE, 0x0000000000000009ULL)                                // | || [A.2.1] T_BK1   ||
      && (omni_fs_zone_attenuate_cap48(&bank, 0x01ULL, &granted, &err) == OMNI_FS_ZONE_PROCEED)                      // | || [A.2.1] T_CP1   ||
      && (granted == 0x01ULL)                                                                                        // | || [A.2.1] T_CP2   ||
      && (omni_fs_zone_attenuate_cap48(&bank, 0x02ULL, &granted, &err) == OMNI_FS_ZONE_ROLLBACK)                     // | || [A.2.1] T_CP3   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED);                                                           // | || [A.2.1] T_CP4   ||
  ok = ok && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_WRITE, 0U, &eff_lba, &err)                       // | || [A.2.1] T_RM1   ||
              == OMNI_FS_ZONE_HALT)                                                                                  // | || [A.2.1] T_RM2   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM)                                                          // | || [A.2.1] T_RM3   ||
      && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_WRITE,                                               // | || [A.2.1] T_AC1A  ||
                                    (uint8_t)OMNI_MODE_ACADEMY_TRIAL, &eff_lba, &err)                                // | || [A.2.1] T_AC1B  ||
          == OMNI_FS_ZONE_AWAIT)                                                                                     // | || [A.2.1] T_AC2   ||
      && (eff_lba == 512ULL) && (err == (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD);                                      // | || [A.2.1] T_AC3   ||
  mnt.zone_state = (int8_t)OMNI_FS_ZONE_QUARANTINE;                                                                  // | || [A.2.1] T_QR0   ||
  ok = ok && (omni_fs_zone_access_check(&mnt, (uint8_t)OMNI_FS_PERM_EXEC, 0U, &eff_lba, &err)                        // | || [A.2.1] T_QR1   ||
              == OMNI_FS_ZONE_HALT)                                                                                  // | || [A.2.1] T_QR2   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM);                                                         // | || [A.2.1] T_QR3   ||
  bad.interface_rev = OMNI_FS_ZONE_VOID_REV0;                                                                        // | || [A.2.1] C_V0    ||
  ok = ok && (omni_fs_zone_validate_cfg(&bad, &err) == OMNI_FS_ZONE_HALT)                                            // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_VOID_REV);                                                               // | || [A.2.1] C_V0B   ||
  bad = omni_fs_zone_fallback_cfg();                                                                                 // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_FS_ZONE_POISON_NO_LOCK;                                                                       // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_fs_zone_validate_cfg(&bad, &err) == OMNI_FS_ZONE_HALT)                                            // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM);                                                         // | || [A.2.1] C_LK3   ||
  bad = omni_fs_zone_fallback_cfg();                                                                                 // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_FS_ZONE_NARROWED_MODE;                                                                        // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_fs_zone_validate_cfg(&bad, &err) == OMNI_FS_ZONE_AWAIT)                                           // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD);                                                             // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_FS_ZONE_PROCEED : OMNI_FS_ZONE_HALT;                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_triad_gate_core_(                             // | || [A.3.1] FN_TGC1 ||
    const omnicode_fs_zone_cfg_t *cfg, omnicode_fs_zone_source_t caller_src, bool sec2_ok,                           // | || [A.3.1] FN_TGC2 ||
    omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [A.3.1] FN_TGC3 ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src,                                                                // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_fs_zone_cfg_t tmp_cfg = omni_fs_zone_default_cfg();                                                       // | || [A.3.1] TG_CF   ||
  omnicode_fs_zone_source_t tmp_src = OMNI_FS_ZONE_SRC_FALLBACK;                                                     // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_fs_zone_status rst;                                                                                  // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                              // | || [A.3.1] TG_TRE  ||
    return OMNI_FS_ZONE_HALT;                                                                                        // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_fs_zone_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                   // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_FS_ZONE_HALT, OMNI_FS_ZONE_HALT);                                                   // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_FS_ZONE_ROLLBACK, OMNI_FS_ZONE_ROLLBACK);                                                // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_FS_ZONE_PROCEED, OMNI_FS_ZONE_PROCEED);                                                  // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_FS_ZONE_AWAIT, OMNI_FS_ZONE_AWAIT, OMNI_FS_ZONE_HALT);                          // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller fs/zone policy card. */                                // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_triad_gate(                                   // | || [A.3.1] FN_TG   ||
    const omnicode_fs_zone_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.3.1] ARG_TG  ||
  return omni_fs_zone_triad_gate_core_(                                                                              // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_FS_ZONE_SRC_DATA, omni_fs_zone_sec2_never_fail() == OMNI_FS_ZONE_PROCEED,                            // | || [A.3.1] TG_DL2  ||
      (omnicode_fs_zone_cfg_t *)OMNI_NULL, (omnicode_fs_zone_source_t *)OMNI_NULL,                                   // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_sec3_assertions(                              // | || [A.3.1] FN_S3A  ||
    const omnicode_fs_zone_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.3.1] ARG_S3A ||
  return omni_fs_zone_triad_gate(cfg);                                                                             // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies capstone 0x0F baton & atomic `0:word -> +1:tov` promotion for fs.h + DAR_MAP.              | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 3 seals Floor 4B capstone 0x0F cleanly and strips WRITE upon `+1:tov` promotion.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x0F baton + promote gate; A.4.2 maps Signal Quad & DAR_MAP 0x0393..0x0398.            | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x0F & promote ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & 0:word -> +1:tov Promotion Gate Probe ]------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x0F baton & atomic 0:word -> +1:tov promotion. */                     // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status                                                            // | || [A.4.1] FN_EDG0 ||
omni_fs_zone_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EDG  ||
  omnicode_fs_mount_airlock_t mnt = {0x0FULL, 128ULL, 0xBEEFU, 0U, 1U, 0x03U, 0, 0U, 0U, 1U, 1U};                    // | || [A.4.1] EDG_MN  ||
  const omnicode_fs_health_wire8_t ok_h = {0U, (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH};                               // | || [A.4.1] EDG_HO  ||
  const omnicode_fs_health_wire8_t bad_h = {1U, (uint32_t)OMNI_FS_HEALTH_GOLDEN_EPOCH};                              // | || [A.4.1] EDG_HB  ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] EDG_ER  ||
  bool ok = ((uint32_t)OMNI_FS_ZONE_BATON_BIT == 0x08U)                                                              // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_FS_ZONE_CUMULATIVE_MASK == 0x0FU);                                                          // | || [A.4.1] E_OK2   ||
  ok = ok && (omni_fs_zone_promote_word_to_tov(&mnt, &bad_h, 0x08ULL, &err)                                          // | || [A.4.1] E_OK3A  ||
              == OMNI_FS_ZONE_ROLLBACK)                                                                              // | || [A.4.1] E_OK3B  ||
      && (err == (uint16_t)OMNI_FS_ZONE_ERR_HEALTH_PROMOTE) && (mnt.zone_state == 0);                                // | || [A.4.1] E_OK4   ||
  ok = ok && (omni_fs_zone_promote_word_to_tov(&mnt, &ok_h, 0x08ULL, &err) == OMNI_FS_ZONE_PROCEED)                  // | || [A.4.1] E_OK5   ||
      && (mnt.zone_state == (int8_t)OMNI_FS_ZONE_BEDROCK_ROM)                                                        // | || [A.4.1] E_OK6   ||
      && ((mnt.perm_mask & (uint8_t)OMNI_FS_PERM_WRITE) == 0U) && (err == 0U);                                       // | || [A.4.1] E_OK7   ||
  {                                                                                                                  // | || [A.4.1] E_DARB  ||
    omnicode_trap_syndrome_t syn = {0ULL, 0U, 0U, 0U, 0U, 0U};                                                       // | || [A.4.1] E_SYN   ||
    omnicode_dar_ticket_t tkt = {0ULL, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                  // | || [A.4.1] E_TKT   ||
    ok = ok && (omni_fs_zone_issue_dar_ticket(                                                                       // | || [A.4.1] E_D1A   ||
                    (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED, -1, 0U,                                                 // | || [A.4.1] E_D1B1  ||
                    (uint8_t)OMNI_MODE_ACADEMY_TRIAL,                                                                // | || [A.4.1] E_D1B2  ||
                    (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_PROCEED)                            // | || [A.4.1] E_D1C   ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_SINGLE_HALT_ROLLBACK)                                           // | || [A.4.1] E_D1D   ||
        && ((tkt.mode_flags & (uint8_t)OMNI_MODE_ACADEMY_TRIAL) != 0U)                                               // | || [A.4.1] E_D1E   ||
        && (omni_fs_zone_issue_dar_ticket(                                                                           // | || [A.4.1] E_D2A   ||
                (uint16_t)OMNI_FS_ZONE_ERR_CAP48_DENIED, -1,                                                         // | || [A.4.1] E_D2B1  ||
                (uint8_t)OMNI_FS_ZONE_GRACE_EXHAUST, 0U,                                                             // | || [A.4.1] E_D2B2  ||
                (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_HALT)                                   // | || [A.4.1] E_D2C   ||
        && (tkt.halt_class == (uint8_t)OMNI_ISA_HALT_DOUBLE_HALT_LOCK)                                               // | || [A.4.1] E_D2D1  ||
        && (tkt.escalate_operator == 1U)                                                                             // | || [A.4.1] E_D2D2  ||
        && (omni_fs_zone_issue_dar_ticket(                                                                           // | || [A.4.1] E_D3A   ||
                (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM, -2, 0U, 0U,                                               // | || [A.4.1] E_D3B   ||
                (uint8_t)OMNI_ARCH_X86_64, &syn, &tkt, &err) == OMNI_FS_ZONE_HALT)                                   // | || [A.4.1] E_D3C   ||
        && (tkt.blast_ring == (uint8_t)OMNI_ISA_RING_MAJOR) && (tkt.escalate_operator == 1U);                        // | || [A.4.1] E_D3D   ||
  }                                                                                                                  // | || [A.4.1] E_EDAR  ||
  return ok ? OMNI_FS_ZONE_PROCEED : OMNI_FS_ZONE_HALT;                                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0393..0x0398) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> .health, Cap48 & T4 airlock clean | 0:CATCH -> Academy CoW / narrow mode (0x0398)      | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> Cap48 deny / bad promote / cfg (95..97) | NULL:TRIP -> ROM write / -2 exec (93..94)    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=fs/zone.h:O.3..O.4 | res=R20 | code=T0.F4B.ZONE.AIRLOCK_OR_ROM_BREACH | 0xF3        | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=fs/zone.h:B.2      | res=R10 | code=T0.F4B.ZONE.CAP48_RIGHTS_DENIED | 0xF8          | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=fs/zone.h:B.3..cfg | res=R15 | code=T0.F4B.ZONE.CFG_CORRIDOR | 0xF4                 | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=fs/fs.h+track_3    | res=R5  | code=T0.F4B.ZONE.HEALTH_OR_PROMOTE_REJECT | 0xF9     | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joints, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes O(1) upstream sealed joints, Macro CPI- clarity & VALID+SOUND proof sheet summary.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks Floor 2D/2G/3A/3B + Leaf 2 SEALED & ofd_is_ready 1x.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: O(1) Upstream Sealed-Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal O(1) upstream sealed-joint probe (Downward Rank<=3 & Leaf 2 fs/ofd). */                          // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_fs_zone_upstreams_ready_(void) OMNI_NOEXCEPT {                                // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_SEAL_SEALED != 0U)                                                                          // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_VAULT_COVENANT_SEALED != 0U)                                                                // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED != 0U)                                                                // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_ISA_DAR_SEALED != 0U)                                                                       // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_FS_OFD_SEALED != 0U)                                                                        // | || [A.5.1] UPR_5   ||
      && omni_fs_ofd_is_ready();                                                                                   // ==| || [A.5.1] UPR_6   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & O(1) upstream sealed joints. */                       // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_cpi_signal                                                        // | || [A.5.1] RET_MAC ||
omni_fs_zone_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_fs_zone_upstreams_ready_();                                                                // | || [A.5.1] MAC_UP  ||
  enum omnicode_fs_zone_status s24;                                                                                  // | || [A.5.1] MAC_24  ||
  enum omnicode_fs_zone_status s_ground;                                                                             // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FS_ZONE_CPI_TRIP);                                                                  // | || [A.5.1] MAC_TRP ||
  s24 = omni_fs_zone_t4_meet(omni_fs_zone_sec2_never_fail(), omni_fs_zone_edge_probe());                             // | || [A.5.1] MAC_C1  ||
  s_ground = omni_fs_zone_t4_meet(omni_fs_zone_sec1_always_pass(true), s24);                                         // | || [A.5.1] MAC_CGN ||
  return omni_fs_zone_macro_from_ground(s_ground);                                                                 // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 fs/zone proof sections & Twin-Rail ground via T4 meet-lattice. */                           // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_audit_verdict(                                // | || [A.5.1] FN_VRD  ||
    const omnicode_fs_zone_cfg_t *cfg) OMNI_NOEXCEPT {                                                               // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_fs_zone_upstreams_ready_();                                                                // | || [A.5.1] VRD_UP  ||
  const enum omnicode_fs_zone_status s1 = OMNI_CATCH_OR(                                                             // | || [A.5.1] RUN_S1A ||
      up_ok, omni_fs_zone_sec1_always_pass(true), OMNI_FS_ZONE_HALT);                                                // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fs_zone_status s2 = omni_fs_zone_sec2_never_fail();                                            // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fs_zone_status s3 = omni_fs_zone_triad_gate_core_(                                             // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_FS_ZONE_SRC_DATA, s2 == OMNI_FS_ZONE_PROCEED,                                                        // | || [A.5.1] RUN_S3B ||
      (omnicode_fs_zone_cfg_t *)OMNI_NULL, (omnicode_fs_zone_source_t *)OMNI_NULL,                                   // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_fs_zone_status s4 = omni_fs_zone_edge_probe();                                                 // | || [A.5.1] RUN_S4  ||
  const enum omnicode_fs_zone_status gnd =                                                                           // | || [A.5.1] VRD_G1  ||
      omni_fs_zone_t4_meet(s1, omni_fs_zone_t4_meet(s2, s4));                                                        // | || [A.5.1] VRD_G2  ||
  const enum omnicode_fs_zone_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                  // | || [A.5.1] VRD_M1  ||
      up_ok, omni_fs_zone_macro_from_ground(gnd), OMNI_FS_ZONE_CPI_TRIP);                                            // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_fs_zone_t4_meet(omni_fs_zone_cpi_to_si(macro_cpi), s3), OMNI_FS_ZONE_HALT);                      // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 4B Leaf 3 T4 Zone Airlock ground. */                               // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_fs_zone_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.5.1] FN_SA   ||
  return omni_fs_zone_upstreams_ready_()                                                                             // | || [A.5.1] SA_1    ||
      && (omni_fs_zone_sec1_always_pass(true) >= OMNI_FS_ZONE_AWAIT)                                                 // | || [A.5.1] SA_2    ||
      && (omni_fs_zone_sec2_never_fail() == OMNI_FS_ZONE_PROCEED)                                                    // | || [A.5.1] SA_3    ||
      && (omni_fs_zone_edge_probe() == OMNI_FS_ZONE_PROCEED);                                                      // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms Track 3 `.health` decodes bit-exact, +1 bedrock blocks stray writes, Academy  : || [A.6] HUMAN     ||
// ||   :   runs stay safe in scratch CoW slabs, and `0:word -> +1:tov` promotion strips WRITE atomically.              : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   live Track 3 `.health` bytes, @-8 Cap48 attenuation, ROM lock (0x0394) & O(1) rank <= 3 sealed joints.      : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing port (0x0F capstone -> fs.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_fs_zone_is_ready().            | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures capstone baton 0x0F passes forward only after .health, Cap48 & T4 airlocks clear.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_flight_card_resolved_(                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_fs_zone_cfg_t *cfg, omnicode_fs_zone_source_t caller_src,                                         // | || [C.1.1] FN_FCR2 ||
    omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_res,                                                                   // | || [C.1.1] FN_FCR3 ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_fs_zone_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FCR5 ||
  omnicode_fs_zone_cfg_t res_cfg = omni_fs_zone_default_cfg();                                                       // | || [C.1.1] RES_CF  ||
  omnicode_fs_zone_source_t res_src = OMNI_FS_ZONE_SRC_FALLBACK;                                                     // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_fs_zone_upstreams_ready_();                                                                // | || [C.1.1] UP_OK   ||
  const enum omnicode_fs_zone_status s1 = OMNI_CATCH_OR(                                                             // | || [C.1.1] RUN_S1A ||
      up_ok, omni_fs_zone_sec1_always_pass(true), OMNI_FS_ZONE_HALT);                                                // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fs_zone_status s2 = omni_fs_zone_sec2_never_fail();                                            // | || [C.1.1] RUN_S2  ||
  const enum omnicode_fs_zone_status s3 = omni_fs_zone_triad_gate_core_(                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_FS_ZONE_PROCEED, &res_cfg, &res_src, &triad_err);                                  // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fs_zone_status s4 = omni_fs_zone_edge_probe();                                                 // | || [C.1.1] RUN_S4  ||
  const enum omnicode_fs_zone_status s_g =                                                                           // | || [C.1.1] RUN_MG1 ||
      omni_fs_zone_t4_meet(s1, omni_fs_zone_t4_meet(s2, s4));                                                        // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_fs_zone_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                  // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_fs_zone_macro_from_ground(s_g), OMNI_FS_ZONE_CPI_TRIP);                                            // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_fs_zone_status final_st = OMNI_CATCH_OR(                                                       // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_fs_zone_t4_meet(omni_fs_zone_cpi_to_si(macro_cpi), s3), OMNI_FS_ZONE_HALT);                        // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_fs_zone_t4_meet(final_st, OMNI_FS_ZONE_ROLLBACK); }                       // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_FS_ZONE_AWAIT)) {                                                                   // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FS_ZONE_CUMULATIVE_MASK;                                                              // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                                              // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_FS_ZONE_PROCEED) { card_err = 0U; }                                                      // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_FS_ZONE_AWAIT) { card_err = (uint16_t)OMNI_FS_ZONE_ERR_AWAIT_HOLD; }                     // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_FS_ZONE_ERR_AIRLOCK_OR_ROM; }                                                     // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_FS_ZONE_INTERFACE_REV;                                                    // | || [C.1.1] ST_REV  ||
  out_card->zone_states = (uint16_t)OMNI_FS_ZONE_STATE_COUNT;                                                        // | || [C.1.1] ST_ZON  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_FS_ZONE_UPSTREAM_MASK;                                                     // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 3 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x0F baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_flight_card_from(                             // | || [C.1.1] FN_FC1  ||
    const omnicode_fs_zone_cfg_t *cfg, omnicode_fs_zone_source_t caller_src,                                         // | || [C.1.1] FN_FC2  ||
    omnicode_fs_zone_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FC3  ||
  return omni_fs_zone_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_fs_zone_cfg_t *)OMNI_NULL,                                                          // | || [C.1.1] FCF_D1  ||
      (omnicode_fs_zone_source_t *)OMNI_NULL, out_card);                                                           // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 3 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_flight_card(                                  // | || [C.1.1] FN_FCW1 ||
    const omnicode_fs_zone_cfg_t *cfg,                                                                               // | || [C.1.1] FN_FCW2 ||
    omnicode_fs_zone_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_FCW3 ||
  return omni_fs_zone_flight_card_from(cfg, OMNI_FS_ZONE_SRC_DATA, out_card);                                      // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_execute_from(                                 // | || [C.1.1] FN_EXF1 ||
    const omnicode_fs_zone_cfg_t *cfg, omnicode_fs_zone_source_t caller_src,                                         // | || [C.1.1] FN_EXF2 ||
    omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_cfg,                                                                   // | || [C.1.1] FN_EXF3 ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EXF4 ||
    omnicode_fs_zone_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_EXF5 ||
  omnicode_fs_zone_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                       // | || [C.1.1] EX_CRD  ||
  omnicode_fs_zone_cfg_t res_cfg = omni_fs_zone_default_cfg();                                                       // | || [C.1.1] EX_RCF  ||
  omnicode_fs_zone_source_t res_src = OMNI_FS_ZONE_SRC_FALLBACK;                                                     // | || [C.1.1] EX_RSR  ||
  const enum omnicode_fs_zone_status card_st =                                                                       // | || [C.1.1] EX_BL1  ||
      omni_fs_zone_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_FS_ZONE_HALT);                                              // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fs_zone_status final_st =                                                                    // | || [C.1.1] EX_NR1  ||
        omni_fs_zone_t4_meet(card_st, OMNI_FS_ZONE_ROLLBACK);                                                        // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FS_ZONE_HALT, OMNI_FS_ZONE_ROLLBACK);                       // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_FS_ZONE_ERR_CFG_CORRIDOR; }                                      // | || [C.1.1] EX_NER  ||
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
/** @brief Sandwich-Effect closing gate routing through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_fs_zone_status omni_fs_zone_execute(                                      // | || [C.1.1] FN_EX1  ||
    const omnicode_fs_zone_cfg_t *cfg, omnicode_fs_zone_cfg_t *OMNI_RESTRICT out_cfg,                                // | || [C.1.1] FN_EX2  ||
    omnicode_fs_zone_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_fs_zone_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_EX4  ||
  return omni_fs_zone_execute_from(cfg, OMNI_FS_ZONE_SRC_DATA, out_cfg, out_src, out_card);                        // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3 Flight Card commits baton 0x0F cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fs_zone_is_ready(void) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_RDY  ||
  const omnicode_fs_zone_cfg_t act_cfg = omni_fs_zone_default_cfg();                                                 // | || [C.1.1] RDY_CF  ||
  omnicode_fs_zone_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                       // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fs_zone_status st = omni_fs_zone_flight_card(&act_cfg, &card);                                 // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_FS_ZONE_AWAIT) && (card.commit_ok != 0U)                                                        // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_FS_ZONE_CUMULATIVE_MASK);                                               // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> .health, Cap48 & T4 airlock ok; baton 0x0F )           | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, Academy CoW or narrow mode 0398 )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> Cap48 deny, bad promote or cfg 0395..97 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> +1 ROM write, -2 exec, void rev or lock disarm 0393..94 )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives fs.h, Track 3 VFS & ASM TUs verifiable Floor 4B Leaf 3 identity & clean C++ extern closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[fs.h, track_3]                                      | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4B Leaf 3 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_FS_ZONE_HEADER_ID "omnicode.track0.bedrock.fs.zone.h"                                                   // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4B Leaf 3 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_FS_ZONE_SEALED OMNI_U_CONST(1)                                                                        // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving Track 3 `.health` decodes clean, +1 ROM stays      : || [C.5] HUMAN     ||
// ||   :   locked, and promotion checks out before passing capstone baton 0x0F upward to fs.h.                         : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) rank <= 3 + Leaf 2        : || [C.5] ENGINE    ||
// ||   :   sealed joints, exporting OMNI_FS_ZONE_HEADER_ID/SEALED and closing extern "C" cleanly ahead of fs/fs.h.     : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; .health, Cap48 & T4 airlock ok, baton 0x0F out.              : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, Academy CoW or narrow mode (0398).    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; Cap48 deny, bad promote or cfg fault (0395..97).      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; +1 ROM write, -2 exec, void rev or lock disarm (0393..94).       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 85:5 (open:WEB) [C62.214[+0++0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Will you be angry with us forever? Will you draw out your anger to all generations?"                       : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_FS_ZONE_H */
