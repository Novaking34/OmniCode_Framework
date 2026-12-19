// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4A Leaf 1 Cap Envelope    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 4 envs, reserves, shedding & seams.      | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4A Leaf 1 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/capabilities/envelope.h            | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.capabilities.envelope.h                                                  | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4A Leaf 1 (4 Thermal Envelopes, Zero-Brick Reserves & SIMD Shedding)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_capabilities_leaf_1                                                      | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-12                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-13                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (Floor 4A Operating Envelopes & Zero-Brick Host Reserves)           | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe 4-Tier Thermal Envelopes, RAM/VRAM Reserve Clamps, SIMD Shedding & 8B/12B/20B PODs      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 4A Leaf 1 Operating Envelope Guard)     | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) thermal tier classification, Zero-Brick budget subtraction & 48-bit CapSet SIMD shedding    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  8B scalar | 32B balanced | 64B workstation | 0B fault | 8B env | 12B cfg | 20B Flight Card       | || [EXT] LADDER    ||
// || | @envelope      4 tiers (0/1/2/255) | 64/3072 MiB RAM | 350 MiB VRAM | MODE=0x08..0x0F | BATON=0x02->0x03        | || [EXT] ENVELOPE  ||
// || | @tags          domain:capabilities subsystem:envelope subsystems:3 class:c_header floor:4 leaf:1                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude, cells, codes, capabilities/types, data/abi/capabilities | out: bus, probe, hub      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero libc & zero scan/ dep; reuses types.h 48b masks, cells.h tiers & codes.h 0xFD/0xF9 traps.| || [M.6] INVAR 2   ||
// || |                3. Critical thermal (<5% -> 0xFF) & strict floor breach (-> 0xF3) halt (-2); step-down -> 0xFD.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 25:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "For thou hast been a strength to the poor, a strength to the needy in his distress, a refuge from the"     : || [Z:-1] ANCHOR   ||
// ||   :   "storm, a shadow from the heat, when the blast of the terrible ones is as a storm against the wall."        : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Jeremiah 17:8                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "For he shall be as a tree planted by the waters, who spreads out its roots by the river, and shall not"    : || [Z:-1] LIGHT    ||
// ||   :   "fear when heat comes, but its leaf shall be green; and shall not be careful in the year of drought,"       : || [Z:-1] LIGHT+   ||
// ||   :   "neither shall cease from yielding fruit."                                                                  : || [Z:-1] LIGHT++  ||
// ||   : @principle     Keep hardware cool, bounded and resilient by shedding burst lanes before thermal or RAM breach : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:97ab3f0b07c32b957ba55f65:ff49cd26afa42619dab05ec68a6c6001cf38ed0a2e6b0112      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Acts like the machine's thermostat and reserve tank, trimming heavy vector bursts    : || [M.8] HUMAN     ||
// ||   :     and holding back safe desktop RAM and display VRAM cushions so compute workloads never brick the host.    : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4A Leaf 1 (`0x02` -> `0x03`) binding 4 thermal tiers,    : || [M.8] ENGINE    ||
// ||   :     Zero-Brick RAM/VRAM budget clamps, 8 clamped config valves, 8B/12B/20B PODs & 48-bit CapSet SIMD shedding.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 4 operating envelopes, Zero-Brick reserve pins, W^X & V2 seal locked; yielding X -> Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Envelopes, Reserves & 8B/12B/20B  | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4A Leaf 1 Operating Envelope Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4A Leaf 1 envelope leaf.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0..4A0 Intake & C++    : Includes prelude (0xFF), cells, codes, types (0x01) & extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 4 tiers, clocks/audio/CL, reserves, shedding masks & POD pins. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 8 clamped valves, 8B env, 12B cfg & 20B Flight Card.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience thermostat/reserve model + verified c_header posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4A Leaf 1 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across bus/probe/capabilities while giving clangd one doc root.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CAPABILITIES_ENVELOPE_H outside !__ASSEMBLER__ for GAS .S parity.     | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4A Leaf 1 thermal envelopes, Zero-Brick reserves & SIMD shed. */                      // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_ENVELOPE_H                                                              // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CAPABILITIES_ENVELOPE_H                                                            // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0..4A Leaf 0 Intake & Extern-C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (0xFF), cells.h (0x04), codes.h (0x01), capabilities/types.h (0x01) & extern "C".   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 1 -> Leaf 0 & Floors 0/1/2A, zero scan/) keeping GAS .S pure.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all four upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST cleanly.      | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] CELLS     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGRITY ||
#include "bedrock/capabilities/types.h"                                                                              // | || [O.2] CAP_TYPES ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 4-Envelope, Reserve, Shedding & Probe Axioms | Z=0 AXIOMS ]----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 4 tiers (0/1/2/255), thermal/RAM/VRAM/clock/audio/CL bounds, modes, PODs & probes.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps envelope bounds anchored 1:1 to capabilities.toml & elasticity_tiers.toml with zero magic.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe scalars/modes/batons; O.3.2 mirrors hoverable enums, shedding masks & probes.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 4-Envelope, Elasticity, Reserve, Mode & Baton Pins ]------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4A Leaf 1 Operating Envelope ABI interface revision pin (Rev 5). */                       // | || [O.3.1] DOC_REV ||
#define OMNI_CAP_ENVELOPE_INTERFACE_REV OMNI_U_CONST(5)                                                            // ==| || [PIN] REV=5     ||
#if (OMNI_CAPABILITIES_INTERFACE_REV != OMNI_CAP_ENVELOPE_INTERFACE_REV)                                             // | || [O.3.1] CLM_CRV ||
#error "O.3 OMNI_CAPABILITIES_INTERFACE_REV diverged from OMNI_CAP_ENVELOPE_INTERFACE_REV (5)"                       // | || [O.3.1] ERR_CRV ||
#endif                                                                                                               // | || [O.3.1] END_CLM ||
/** @brief Total bounded operating envelopes in capabilities.toml (3 active + 1 fault = 4). */                       // | || [O.3.1] DOC_CNT ||
#define OMNI_CAP_ENVELOPE_COUNT OMNI_U_CONST(4)                                                                    // ==| || [PIN] ENVS=4    ||
/** @brief Envelope 0 (Survival Min): scalar ALU & base W^X only (matches OMNI_TIER_MIN = 0). */                     // | || [O.3.1] DOC_E0  ||
#define OMNI_CAP_ENV_SURVIVAL_MIN OMNI_U_CONST(0)                                                                    // | || [PIN] ENV_0     ||
/** @brief Envelope 1 (Balanced Ideal): 256b SIMD, bitmanip & crypto (OMNI_TIER_IDEAL = 1). */                       // | || [O.3.1] DOC_E1  ||
#define OMNI_CAP_ENV_BALANCED_IDEAL OMNI_U_CONST(1)                                                                  // | || [PIN] ENV_1     ||
/** @brief Envelope 2 (Workstation Max): 512b wide SIMD & burst lanes (OMNI_TIER_MAX = 2). */                        // | || [O.3.1] DOC_E2  ||
#define OMNI_CAP_ENV_WORKSTATION_MAX OMNI_U_CONST(2)                                                                 // | || [PIN] ENV_2     ||
/** @brief Envelope 255 (Thermal Fault Null): fail-closed 0xFD/0xFF (OMNI_TIER_NULL = 0xFF). */                      // | || [O.3.1] DOC_EF  ||
#define OMNI_CAP_ENV_THERMAL_FAULT_NULL OMNI_U_CONST(0xFF)                                                         // ==| || [PIN] ENV_FF    ||
/** @brief Highest active envelope tier index before fail-closed fault code 0xFF (2). */                             // | || [O.3.1] DOC_TMX ||
#define OMNI_CAP_ENV_TIER_MAX OMNI_CAP_ENV_WORKSTATION_MAX                                                           // | || [PIN] TIER_MX=2 ||
/** @brief Minimum thermal headroom percentage for ENV_SURVIVAL_MIN (5%). */                                         // | || [O.3.1] DOC_TF0 ||
#define OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT OMNI_U_CONST(5)                                                           // | || [PIN] THRM_5    ||
/** @brief Sustained thermal headroom percentage for ENV_BALANCED_IDEAL (15%). */                                    // | || [O.3.1] DOC_TF1 ||
#define OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT OMNI_U_CONST(15)                                                        // | || [PIN] THRM_15   ||
/** @brief Workstation peak thermal headroom percentage for ENV_WORKSTATION_MAX (30%). */                            // | || [O.3.1] DOC_TF2 ||
#define OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT OMNI_U_CONST(30)                                                          // | || [PIN] THRM_30   ||
/** @brief Upper config clamp rail for tunable thermal floor percentage (80%). */                                    // | || [O.3.1] DOC_T80 ||
#define OMNI_CAP_ENV_THERMAL_FLOOR_CLAMP_HI_PCT OMNI_U_CONST(80)                                                     // | || [PIN] THRM_HI80 ||
/** @brief Physical upper percentage ceiling for valid thermal headroom readings (100%). */                          // | || [O.3.1] DOC_T10 ||
#define OMNI_CAP_ENV_THERMAL_PCT_CEILING OMNI_U_CONST(100)                                                           // | || [PIN] THRM_100  ||
/** @brief Zero-Brick minimum headless survival RAM floor in MiB (64 MiB). */                                        // | || [O.3.1] DOC_RMN ||
#define OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB OMNI_U_CONST(64)                                                       // ==| || [PIN] RAM_64    ||
/** @brief Zero-Brick desktop OS & compositor RAM reserve floor in MiB (3072 MiB). */                                // | || [O.3.1] DOC_RDS ||
#define OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB OMNI_U_CONST(3072)                                                    // ==| || [PIN] RAM_3072  ||
/** @brief Upper config clamp rail for tunable RAM reserve in MiB (16384 MiB). */                                    // | || [O.3.1] DOC_RMX ||
#define OMNI_CAP_ENV_RAM_RESERVE_MAX_MIB OMNI_U_CONST(16384)                                                         // | || [PIN] RAM_16384 ||
/** @brief Zero-Brick active display compositor VRAM reserve floor in MiB (350 MiB). */                              // | || [O.3.1] DOC_VD  ||
#define OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB OMNI_U_CONST(350)                                                      // ==| || [PIN] VRAM_350  ||
/** @brief Upper config clamp rail for tunable display VRAM reserve in MiB (4096 MiB). */                            // | || [O.3.1] DOC_VMX ||
#define OMNI_CAP_ENV_VRAM_RESERVE_MAX_MIB OMNI_U_CONST(4096)                                                         // | || [PIN] VRAM_4096 ||
/** @brief Minimal survival tick clock cadence in Hz (1 Hz). */                                                      // | || [O.3.1] DOC_CK0 ||
#define OMNI_CAP_ENV_CLOCK_MIN_HZ OMNI_U_CONST(1)                                                                    // | || [PIN] CLK_1     ||
/** @brief Balanced desktop/Cornerstone tick clock cadence in Hz (60 Hz). */                                         // | || [O.3.1] DOC_CK1 ||
#define OMNI_CAP_ENV_CLOCK_IDEAL_HZ OMNI_U_CONST(60)                                                                 // | || [PIN] CLK_60    ||
/** @brief Workstation high-refresh tick clock cadence in Hz (240 Hz). */                                            // | || [O.3.1] DOC_CK2 ||
#define OMNI_CAP_ENV_CLOCK_MAX_HZ OMNI_U_CONST(240)                                                                  // | || [PIN] CLK_240   ||
/** @brief Minimal survival PCM audio sample rate in Hz (9600 Hz). */                                                // | || [O.3.1] DOC_AD0 ||
#define OMNI_CAP_ENV_AUDIO_MIN_HZ OMNI_U_CONST(9600)                                                                 // | || [PIN] AUD_9K6   ||
/** @brief Balanced studio/game PCM audio sample rate in Hz (48000 Hz). */                                           // | || [O.3.1] DOC_AD1 ||
#define OMNI_CAP_ENV_AUDIO_IDEAL_HZ OMNI_U_CONST(48000)                                                              // | || [PIN] AUD_48K   ||
/** @brief Workstation mastering PCM audio sample rate in Hz (192000 Hz). */                                         // | || [O.3.1] DOC_AD2 ||
#define OMNI_CAP_ENV_AUDIO_MAX_HZ OMNI_U_CONST(192000)                                                               // | || [PIN] AUD_192K  ||
/** @brief Mode lane bit 0: 4-envelope classification & vertical profile lookup active (0x01). */                    // | || [O.3.1] DOC_M0  ||
#define OMNI_CAP_ENVELOPE_MODE_TIERS OMNI_U_CONST(0x01)                                                              // | || [PIN] MODE_TIR  ||
/** @brief Mode lane bit 1: Zero-Brick RAM & display VRAM reserve clamps active (0x02). */                           // | || [O.3.1] DOC_M1  ||
#define OMNI_CAP_ENVELOPE_MODE_RESERVES OMNI_U_CONST(0x02)                                                           // | || [PIN] MODE_RSV  ||
/** @brief Mode lane bit 2: 48-bit & 24B CapSet SIMD thermal shedding active (0x04). */                              // | || [O.3.1] DOC_M2  ||
#define OMNI_CAP_ENVELOPE_MODE_SHEDDING OMNI_U_CONST(0x04)                                                           // | || [PIN] MODE_SHD  ||
/** @brief Mode lane bit 3: mandatory fail-closed thermal breach & 0xFF fault lock (0x08). */                        // | || [O.3.1] DOC_M3  ||
#define OMNI_CAP_ENVELOPE_MODE_THERMAL_LOCK OMNI_U_CONST(0x08)                                                     // ==| || [PIN] THRM_LOCK ||
/** @brief Full 4-lane Floor 4A Leaf 1 Operating Envelope mode mask (0x0F). */                                       // | || [O.3.1] DOC_MAL ||
#define OMNI_CAP_ENVELOPE_MODE_ALL OMNI_U_CONST(0x0F)                                                                // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_CAP_ENVELOPE_MODE_ALL (4). */                                    // | || [O.3.1] DOC_MCT ||
#define OMNI_CAP_ENVELOPE_MODE_COUNT OMNI_U_CONST(4)                                                                 // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_CAP_ENVELOPE_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                   // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 1 chassis/cells.h baton bit (0x04). */                                            // | || [O.3.1] DOC_UP1 ||
#define OMNI_CAP_ENVELOPE_UPSTREAM_CELLS_BIT OMNI_U_CONST(0x04)                                                      // | || [PIN] UP_CEL_04 ||
/** @brief Required upstream Floor 2A sentinels/codes.h baton bit (0x01). */                                         // | || [O.3.1] DOC_UP2 ||
#define OMNI_CAP_ENVELOPE_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                      // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 4A Leaf 0 capabilities/types.h baton mask (0x01). */                              // | || [O.3.1] DOC_UP4 ||
#define OMNI_CAP_ENVELOPE_UPSTREAM_TYPES_MASK OMNI_CAP_BIT_TYPES                                                     // | || [PIN] UP_TYP_01 ||
/** @brief Floor 4A Leaf 1 own DAG bit (0x02 = capabilities/envelope.h). */                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_CAP_ENVELOPE_LEAF_BIT OMNI_CAP_BIT_ENVELOPE                                                             // | || [PIN] LEAF_02   ||
/** @brief Floor 4A Leaf 1 baton bit handed forward to bus/probe/capabilities (0x02). */                             // | || [O.3.1] DOC_BTB ||
#define OMNI_CAP_ENVELOPE_BATON_BIT OMNI_CAP_ENVELOPE_LEAF_BIT                                                     // ==| || [PIN] BATON_02  ||
/** @brief Cumulative Floor 4A mask through Leaf 1: types + envelope (0x03). */                                      // | || [O.3.1] DOC_CMK ||
#define OMNI_CAP_ENVELOPE_CUMULATIVE_MASK OMNI_CAP_MASK_ENVELOPE                                                     // | || [PIN] CUMUL_03  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x03). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_CAP_ENVELOPE_BATON_MASK OMNI_CAP_ENVELOPE_CUMULATIVE_MASK                                             // ==| || [PIN] BMASK_03  ||
/** @brief Exact ABI byte size of omnicode_cap_envelope_t POD (8 B). */                                              // | || [O.3.1] DOC_EB  ||
#define OMNI_CAP_ENVELOPE_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] ENV_8B    ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_cap_envelope_cfg_t POD (12 B). */                                  // | || [O.3.1] DOC_CFB ||
#define OMNI_CAP_ENVELOPE_CFG_BYTES OMNI_U_CONST(12)                                                                 // | || [PIN] CFG_12B   ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_cap_envelope_flight_card_t POD (20 B). */                          // | || [O.3.1] DOC_FCB ||
#define OMNI_CAP_ENVELOPE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                         // | || [PIN] FC_20B    ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_envelope_row_t POD (24 B). */                       // | || [O.3.1] DOC_ERB ||
#define OMNI_CAP_ENVELOPE_ROW_BYTES OMNI_U_CONST(24)                                                                 // | || [PIN] ROW_24B   ||
/** @brief Exact ABI byte size of Floor 5 hydration omnicode_cap_envelope_table_t POD (104 B). */                    // | || [O.3.1] DOC_ETB ||
#define OMNI_CAP_ENVELOPE_TABLE_BYTES OMNI_U_CONST(104)                                                              // | || [PIN] TBL_104B  ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Envelope Enum, Shedding Masks & Fault Probes (!__ASSEMBLER__) ]----------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4A Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_cap_envelope_axioms {                                                                                  // | || [O.3.2] EN_AX   ||
  OMNI_CAP_ENVELOPE_AXIOM_REV = 5,            /**< Immutable Rev 5 Leaf 1 ABI version pin. */                        // | || [AX] REV=5      ||
  OMNI_CAP_ENVELOPE_AXIOM_COUNT = 4,          /**< Four bounded operating envelopes (0/1/2/255). */                  // | || [AX] ENVS=4     ||
  OMNI_CAP_ENVELOPE_AXIOM_POD_BYTES = 8,      /**< Fixed 8-byte omnicode_cap_envelope_t POD size. */                 // | || [AX] ENV=8      ||
  OMNI_CAP_ENVELOPE_AXIOM_CFG_BYTES = 12,     /**< Fixed 12-byte Leaf 1 policy card POD size. */                     // | || [AX] CFG=12     ||
  OMNI_CAP_ENVELOPE_AXIOM_FC_BYTES = 20,      /**< Fixed 20-byte Leaf 1 Flight Card POD size. */                     // | || [AX] FC=20      ||
  OMNI_CAP_ENVELOPE_AXIOM_BATON_MASK = 0x03   /**< Cumulative Floor 4A baton through Leaf 1. */                      // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Hoverable enum of all 4 bounded operating envelope tiers matching capabilities.toml. */                   // | || [O.3.2] DOC_ET  ||
typedef enum omnicode_cap_envelope_tier {                                                                            // | || [O.3.2] EN_ET   ||
  OMNI_CAP_TIER_SURVIVAL_MIN = 0,       /**< Tier 0: >=5% headroom, 8B scalar, 1 Hz, 9.6 kHz. */                     // | || [ET] T0_MIN     ||
  OMNI_CAP_TIER_BALANCED_IDEAL = 1,     /**< Tier 1: >=15% headroom, 32B SIMD, 60 Hz, 48 kHz. */                     // | || [ET] T1_IDEAL   ||
  OMNI_CAP_TIER_WORKSTATION_MAX = 2,    /**< Tier 2: >=30% headroom, 64B SIMD, 240 Hz, 192 kHz. */                   // | || [ET] T2_MAX     ||
  OMNI_CAP_TIER_THERMAL_FAULT_NULL = 255/**< Tier 255 (0xFF): fail-closed 0xFD/0xFF fault lock. */                   // | || [ET] TFF_NULL   ||
} omnicode_cap_envelope_tier_t;                                                                                      // | || [O.3.2] END_ET  ||
/** @brief Shedding mask stripping >32B vectors (bits 4|5|20: SIMD512, SCALABLE & VAES_WIDE). */                     // | || [O.3.2] DOC_S32 ||
#define OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64 ((uint64_t)0x0000000000100030ULL)                                       // ==| || [PIN] SHD_32B   ||
/** @brief Shedding mask stripping >16B vectors (reuses OMNI_CAP_WIDE_VEC_OS_GATE_MASK64). */                        // | || [O.3.2] DOC_S16 ||
#define OMNI_CAP_ENV_SHED_ABOVE_16B_MASK64 OMNI_CAP_WIDE_VEC_OS_GATE_MASK64                                        // ==| || [PIN] SHD_16B   ||
/** @brief Shedding mask stripping all Dom 0 vectors + bit 20 VAES_WIDE for 8B scalar survival. */                   // | || [O.3.2] DOC_SSC ||
#define OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64 ((uint64_t)0x00000000001000FFULL)                                       // ==| || [PIN] SHD_SCL   ||
/** @brief Shedding mask zeroing all 48 active bits on ENV_THERMAL_FAULT_NULL (0xFF). */                             // | || [O.3.2] DOC_SFL ||
#define OMNI_CAP_ENV_SHED_ALL_MASK64 OMNI_CAP_VALID_MASK48                                                           // | || [PIN] SHD_ALL   ||
/** @brief Named 0-byte / 0-Hz / 0-MiB constant avoiding bare numeric literals in Block 3. */                        // | || [O.3.2] DOC_Z0  ||
#define OMNI_CAP_ENV_ZERO_U8 ((uint8_t)OMNI_U_CONST(0))                                                              // | || [PIN] Z0_U8     ||
/** @brief Named 1-flag constant avoiding bare numeric literals in Block 3. */                                       // | || [O.3.2] DOC_O1  ||
#define OMNI_CAP_ENV_ONE_U8 ((uint8_t)OMNI_U_CONST(1))                                                               // | || [PIN] O1_U8     ||
/** @brief Named 16-bit zero reserve constant avoiding bare numeric literals in Block 3. */                          // | || [O.3.2] DOC_Z16 ||
#define OMNI_CAP_ENV_ZERO_U16 ((uint16_t)OMNI_U_CONST(0))                                                            // | || [PIN] Z0_U16    ||
/** @brief Named 32-bit zero budget/Hz constant avoiding bare numeric literals in Block 3. */                        // | || [O.3.2] DOC_Z32 ||
#define OMNI_CAP_ENV_ZERO_U32 ((uint32_t)OMNI_U_CONST(0))                                                            // | || [PIN] Z0_U32    ||
/** @brief Named 64-bit zero mask constant avoiding bare numeric literals in Block 3. */                             // | || [O.3.2] DOC_Z64 ||
#define OMNI_CAP_ENV_ZERO_U64 ((uint64_t)0U)                                                                         // | || [PIN] Z0_U64    ||
/** @brief Void 16-bit poison revision sentinel (0xFFFF) forcing immediate NULL:HALT (-2). */                        // | || [O.3.2] DOC_V16 ||
#define OMNI_CAP_ENVELOPE_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                  // | || [PIN] VOID_U16  ||
/** @brief Stale Rev 4 probe token triggering -1:ROLLBACK in Block 4 fault inversion. */                             // | || [O.3.2] DOC_RV4 ||
#define OMNI_CAP_ENVELOPE_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                     // | || [PIN] STALE_RV4 ||
/** @brief Disarmed mode probe (0x07: missing mandatory 0x08 THERMAL_LOCK -> -2:HALT). */                            // | || [O.3.2] DOC_NTL ||
#define OMNI_CAP_ENVELOPE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                               // | || [PIN] NO_LOCK   ||
/** @brief Narrowed valid mode probe (0x0B: TIERS|RESERVES|THERMAL_LOCK -> 0:AWAIT). */                              // | || [O.3.2] DOC_NRW ||
#define OMNI_CAP_ENVELOPE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                // | || [PIN] NARROW_0B ||
/** @brief Out-of-corridor mode probe (0x1F > 0x0F -> -1:ROLLBACK). */                                               // | || [O.3.2] DOC_HMD ||
#define OMNI_CAP_ENVELOPE_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                             // | || [PIN] HIGH_MODE ||
/** @brief Invalid boolean flag probe (2 > 1 -> -1:ROLLBACK). */                                                     // | || [O.3.2] DOC_BBL ||
#define OMNI_CAP_ENVELOPE_BAD_BOOL ((uint8_t)OMNI_U_CONST(2))                                                        // | || [PIN] BAD_BOOL  ||
/** @brief Invalid active tier probe (3 outside {0,1,2,255} -> -1:ROLLBACK). */                                      // | || [O.3.2] DOC_BTR ||
#define OMNI_CAP_ENVELOPE_BAD_TIER ((uint8_t)OMNI_U_CONST(3))                                                        // | || [PIN] BAD_TIER  ||
/** @brief Out-of-corridor low thermal floor probe (4 < 5 -> -1:ROLLBACK). */                                        // | || [O.3.2] DOC_BFL ||
#define OMNI_CAP_ENVELOPE_BAD_FLOOR_LO ((uint8_t)OMNI_U_CONST(4))                                                    // | || [PIN] BAD_FLO   ||
/** @brief Out-of-corridor high thermal floor probe (81 > 80 -> -1:ROLLBACK). */                                     // | || [O.3.2] DOC_BFH ||
#define OMNI_CAP_ENVELOPE_BAD_FLOOR_HI ((uint8_t)OMNI_U_CONST(81))                                                   // | || [PIN] BAD_FHI   ||
/** @brief Out-of-corridor low RAM reserve probe (32 < 64 MiB -> -1:ROLLBACK). */                                    // | || [O.3.2] DOC_BRL ||
#define OMNI_CAP_ENVELOPE_BAD_RAM_LO ((uint16_t)OMNI_U_CONST(32))                                                    // | || [PIN] BAD_RLO   ||
/** @brief Out-of-corridor high VRAM reserve probe (5000 > 4096 MiB -> -1:ROLLBACK). */                              // | || [O.3.2] DOC_BVH ||
#define OMNI_CAP_ENVELOPE_BAD_VRAM_HI ((uint16_t)OMNI_U_CONST(5000))                                                 // | || [PIN] BAD_VHI   ||
/** @brief Poison headroom percentage (>100%: 105% -> -2:HALT sensor fault). */                                      // | || [O.3.2] DOC_HPS ||
#define OMNI_CAP_ENVELOPE_PROBE_POISON_PCT ((uint8_t)OMNI_U_CONST(105))                                              // | || [PIN] PCT_105   ||
/** @brief Breach headroom percentage (<5%: 3% -> -2:HALT thermal fault). */                                         // | || [O.3.2] DOC_HBR ||
#define OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT ((uint8_t)OMNI_U_CONST(3))                                                // | || [PIN] PCT_3     ||
/** @brief Survival-band headroom percentage (10% in [5..14]: strict HALT vs relaxed AWAIT). */                      // | || [O.3.2] DOC_HSV ||
#define OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT ((uint8_t)OMNI_U_CONST(10))                                             // | || [PIN] PCT_10    ||
/** @brief Balanced-band headroom percentage (20% in [15..29]: BALANCED_IDEAL +1:PROCEED). */                        // | || [O.3.2] DOC_HBL ||
#define OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT ((uint8_t)OMNI_U_CONST(20))                                             // | || [PIN] PCT_20    ||
/** @brief Workstation-band headroom percentage (45% >= 30%: WORKSTATION_MAX +1:PROCEED). */                         // | || [O.3.2] DOC_HWK ||
#define OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT ((uint8_t)OMNI_U_CONST(45))                                          // | || [PIN] PCT_45    ||
/** @brief Reference host Inspiron 16 total RAM sample (15672 MiB -> 12600 MiB usable). */                           // | || [O.3.2] DOC_R15 ||
#define OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB ((uint32_t)OMNI_U_CONST(15672))                                         // | || [PIN] RAM_15672 ||
/** @brief Expected Inspiron 16 desktop usable RAM ceiling (15672 - 3072 = 12600 MiB). */                            // | || [O.3.2] DOC_U12 ||
#define OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM ((uint32_t)OMNI_U_CONST(12600))                                      // | || [PIN] RAM_12600 ||
/** @brief Under-reserve desktop RAM sample (2048 < 3072 MiB -> 0 MiB fail-closed). */                               // | || [O.3.2] DOC_R2K ||
#define OMNI_CAP_ENVELOPE_PROBE_LOW_RAM_MIB ((uint32_t)OMNI_U_CONST(2048))                                           // | || [PIN] RAM_2048  ||
/** @brief Reference host Inspiron 16 addressable VRAM sample (1737 MiB -> 1387 MiB usable). */                      // | || [O.3.2] DOC_V17 ||
#define OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB ((uint32_t)OMNI_U_CONST(1737))                                         // | || [PIN] VRAM_1737 ||
/** @brief Expected Inspiron 16 usable compute VRAM ceiling (1737 - 350 = 1387 MiB). */                              // | || [O.3.2] DOC_V13 ||
#define OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM ((uint32_t)OMNI_U_CONST(1387))                                      // | || [PIN] VRAM_1387 ||
/** @brief Rich clean 48b mask with SIMD512/256/128/OS_SAVE + ALU + VAES_WIDE + AES + WX. */                         // | || [O.3.2] DOC_PMK ||
#define OMNI_CAP_ENVELOPE_PROBE_FULL48 ((uint64_t)0x000000010012017FULL)                                             // | || [PIN] PRB_F48   ||
/** @brief Expected mask after 32B shedding (strips bits 4|5|20 -> 0x000000010002014FULL). */                        // | || [O.3.2] DOC_P32 ||
#define OMNI_CAP_ENVELOPE_PROBE_SHED32 ((uint64_t)0x000000010002014FULL)                                             // | || [PIN] PRB_S32   ||
/** @brief Expected mask after 16B shedding (strips bits 2|4|5|20 -> 0x000000010002014BULL). */                      // | || [O.3.2] DOC_P16 ||
#define OMNI_CAP_ENVELOPE_PROBE_SHED16 ((uint64_t)0x000000010002014BULL)                                             // | || [PIN] PRB_S16   ||
/** @brief Expected mask after 8B scalar shed (strips Dom 0 + bit 20 -> 0x0000000100020100ULL). */                   // | || [O.3.2] DOC_P08 ||
#define OMNI_CAP_ENVELOPE_PROBE_SHED8 ((uint64_t)0x0000000100020100ULL)                                              // | || [PIN] PRB_S08   ||
/** @brief Pre-seeded 16-bit canary revision token verifying atomic non-mutation on fault. */                        // | || [O.3.2] DOC_CNY ||
#define OMNI_CAP_ENVELOPE_CANARY_REV ((uint16_t)OMNI_U_CONST(0xBEEF))                                                // | || [PIN] CANARY_16 ||
/** @brief Pre-seeded 8-bit canary tier token verifying atomic non-mutation on fault. */                             // | || [O.3.2] DOC_CN8 ||
#define OMNI_CAP_ENVELOPE_CANARY_U8 ((uint8_t)OMNI_U_CONST(0x5A))                                                    // | || [PIN] CANARY_8  ||
/** @brief Invalid non-rung SIMD byte probe (24 B) proving shed_mask48 fails closed to 0. */                         // | || [O.3.2] DOC_S24 ||
#define OMNI_CAP_ENVELOPE_BAD_SIMD24 ((uint8_t)OMNI_U_CONST(24))                                                     // | || [PIN] BAD_S24   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, 8 Clamped Policy Valves, 8B Env, 12B Cfg & 20B Flight Card | Z=0 FALLBACK ]---------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 8 envelope valves & defines 8B/12B/20B zero-padding PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps host reserves & thermal strictness tunable inside O.3 rails while locking 8B/12B/20B layouts. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 8 Floor 4A valves; O.4.3 defines statuses & 8B/12B/20B PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CAP_ENVELOPE_HAS_GEN_CONFIG 1                                                                           // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CAP_ENVELOPE_HAS_GEN_CONFIG                                                                             // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CAP_ENVELOPE_HAS_GEN_CONFIG 0                                                                           // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 4A Leaf 1 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CAP_ENVELOPE_HAS_GEN_CONFIG                                                 // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_CAP_ENVELOPE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                      // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CAP_ENVELOPE_DEF_MODE_MASK) || defined(OMNI_CAP_ENVELOPE_DEFAULT_TIER)                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or DEFAULT_TIER was set. */                              // | || [O.4.1] DOC_IN2 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT) || defined(OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP)                 // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D THERMAL_FLOOR_PCT or STRICT_THERMAL_TRAP was set. */                   // | || [O.4.1] DOC_IN3 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_CAP_ENVELOPE_HEADLESS_BOOT) || defined(OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD)                      // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D HEADLESS_BOOT or DISPLAY_VRAM_GUARD was set. */                        // | || [O.4.1] DOC_IN4 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON4 ||
#elif defined(OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB) || defined(OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB)                      // | || [O.4.1] CHK_IN5 ||
/** @brief Compile-time provenance: 1 when -D RAM_RESERVE_MIB or VRAM_RESERVE_MIB was set. */                        // | || [O.4.1] DOC_IN5 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON5 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 envelope fallback applies. */                          // | || [O.4.1] DOC_IN0 ||
#define OMNI_CAP_ENVELOPE_CFG_INJECTED 0                                                                             // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Envelope Policy Valves (8) & Immutable O.3 Axiom Clamps ]-----------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CAP_ENVELOPE_DEF_MODE_MASK                                                                              // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 1 mode mask (default 0x0F; bit 3 THERMAL_LOCK mandatory). */                     // | || [O.4.2] DOC_MOD ||
#define OMNI_CAP_ENVELOPE_DEF_MODE_MASK OMNI_CAP_ENVELOPE_MODE_ALL                                                   // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_CAP_ENVELOPE_DEF_MODE_MASK */                                                                         // | || [O.4.2] END_MOD ||
#ifndef OMNI_CAP_ENVELOPE_DEFAULT_TIER                                                                               // | || [O.4.2] IF_TIR  ||
/** @brief Quarantined default target operating envelope tier (default 1 = BALANCED_IDEAL). */                       // | || [O.4.2] DOC_TIR ||
#define OMNI_CAP_ENVELOPE_DEFAULT_TIER OMNI_CAP_ENV_BALANCED_IDEAL                                                   // | || [DFLT] TIER=1   ||
#endif /* OMNI_CAP_ENVELOPE_DEFAULT_TIER */                                                                          // | || [O.4.2] END_TIR ||
#ifndef OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT                                                                          // | || [O.4.2] IF_FLR  ||
/** @brief Quarantined minimum healthy thermal headroom percentage (default 15, [5..80]). */                         // | || [O.4.2] DOC_FLR ||
#define OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT                                     // | || [DFLT] FLR=15   ||
#endif /* OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT */                                                                     // | || [O.4.2] END_FLR ||
#ifndef OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP                                                                        // | || [O.4.2] IF_STR  ||
/** @brief Trap with -2:HALT (0xFD) when headroom < thermal_floor_pct (default 1, [0..1]). */                        // | || [O.4.2] DOC_STR ||
#define OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP OMNI_U_CONST(1)                                                        // | || [DFLT] STR=1    ||
#endif /* OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP */                                                                   // | || [O.4.2] END_STR ||
#ifndef OMNI_CAP_ENVELOPE_HEADLESS_BOOT                                                                              // | || [O.4.2] IF_HDL  ||
/** @brief Default host mode: 0 = desktop reserve, 1 = 64 MiB headless survival (default 0). */                      // | || [O.4.2] DOC_HDL ||
#define OMNI_CAP_ENVELOPE_HEADLESS_BOOT OMNI_U_CONST(0)                                                              // | || [DFLT] HDL=0    ||
#endif /* OMNI_CAP_ENVELOPE_HEADLESS_BOOT */                                                                         // | || [O.4.2] END_HDL ||
#ifndef OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD                                                                         // | || [O.4.2] IF_DVR  ||
/** @brief Reserve display compositor VRAM floor on active graphics host (default 1, [0..1]). */                     // | || [O.4.2] DOC_DVR ||
#define OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD OMNI_U_CONST(1)                                                         // | || [DFLT] DVR=1    ||
#endif /* OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD */                                                                    // | || [O.4.2] END_DVR ||
#ifndef OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB                                                                            // | || [O.4.2] IF_RAM  ||
/** @brief Tunable desktop Zero-Brick RAM reserve in MiB (default 3072, [64..16384]). */                             // | || [O.4.2] DOC_RAM ||
#define OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB                                       // | || [DFLT] RAM=3072 ||
#endif /* OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB */                                                                       // | || [O.4.2] END_RAM ||
#ifndef OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB                                                                           // | || [O.4.2] IF_VRM  ||
/** @brief Tunable display compositor VRAM reserve in MiB (default 350, [0..4096]). */                               // | || [O.4.2] DOC_VRM ||
#define OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB                                       // | || [DFLT] VRM=350  ||
#endif /* OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB */                                                                      // | || [O.4.2] END_VRM ||
#if (((OMNI_CAP_ENVELOPE_DEF_MODE_MASK) & OMNI_CAP_ENVELOPE_MODE_THERMAL_LOCK) == OMNI_U_CONST(0))                   // | || [O.4.2] CLM_TLK ||
#error "O.4 OMNI_CAP_ENVELOPE_DEF_MODE_MASK must keep bit 3 (0x08 THERMAL_LOCK) armed"                               // | || [O.4.2] ERR_TLK ||
#endif                                                                                                               // | || [O.4.2] END_CTL ||
#if ((OMNI_CAP_ENVELOPE_DEF_MODE_MASK) > OMNI_CAP_ENVELOPE_MODE_ALL)                                                 // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_CAP_ENVELOPE_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                       // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_CAP_ENVELOPE_DEFAULT_TIER) > OMNI_CAP_ENV_TIER_MAX)                                                       // | || [O.4.2] CLM_TIR ||
#error "O.4 OMNI_CAP_ENVELOPE_DEFAULT_TIER must lie in [0..2]"                                                       // | || [O.4.2] ERR_TIR ||
#endif                                                                                                               // | || [O.4.2] END_CTR ||
#if ((OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT) < OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                     // | || [O.4.2] CLM_TFL ||
#error "O.4 OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT fell below O.3 survival floor (5%)"                                  // | || [O.4.2] ERR_TFL ||
#endif                                                                                                               // | || [O.4.2] END_CFL ||
#if ((OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT) > OMNI_CAP_ENV_THERMAL_FLOOR_CLAMP_HI_PCT)                                // | || [O.4.2] CLM_TFH ||
#error "O.4 OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT exceeded O.3 clamp ceiling (80%)"                                    // | || [O.4.2] ERR_TFH ||
#endif                                                                                                               // | || [O.4.2] END_CFH ||
#if ((OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP) > OMNI_U_CONST(1))                                                      // | || [O.4.2] CLM_STR ||
#error "O.4 OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP must lie in [0..1]"                                                // | || [O.4.2] ERR_STR ||
#endif                                                                                                               // | || [O.4.2] END_CST ||
#if ((OMNI_CAP_ENVELOPE_HEADLESS_BOOT) > OMNI_U_CONST(1))                                                            // | || [O.4.2] CLM_HDL ||
#error "O.4 OMNI_CAP_ENVELOPE_HEADLESS_BOOT must lie in [0..1]"                                                      // | || [O.4.2] ERR_HDL ||
#endif                                                                                                               // | || [O.4.2] END_CHD ||
#if ((OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD) > OMNI_U_CONST(1))                                                       // | || [O.4.2] CLM_DVR ||
#error "O.4 OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD must lie in [0..1]"                                                 // | || [O.4.2] ERR_DVR ||
#endif                                                                                                               // | || [O.4.2] END_CDV ||
#if ((OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB) < OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB)                                      // | || [O.4.2] CLM_RML ||
#error "O.4 OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB fell below O.3 survival floor (64 MiB)"                                // | || [O.4.2] ERR_RML ||
#endif                                                                                                               // | || [O.4.2] END_CRL ||
#if ((OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB) > OMNI_CAP_ENV_RAM_RESERVE_MAX_MIB)                                         // | || [O.4.2] CLM_RMH ||
#error "O.4 OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB exceeded O.3 clamp ceiling (16384 MiB)"                                // | || [O.4.2] ERR_RMH ||
#endif                                                                                                               // | || [O.4.2] END_CRH ||
#if ((OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB) > OMNI_CAP_ENV_VRAM_RESERVE_MAX_MIB)                                       // | || [O.4.2] CLM_VMH ||
#error "O.4 OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB exceeded O.3 clamp ceiling (4096 MiB)"                                // | || [O.4.2] ERR_VMH ||
#endif                                                                                                               // | || [O.4.2] END_CVH ||
// || | ---[ O.4.3: Quad-State Enums, 8B Envelope POD, 12B Policy Card & 20B Flight Card (!__ASSEMBLER__) ]-----------  | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Two-bit orthogonal provenance mask (0=FALLBACK, 1=CONFIG, 2=DATA, 3=CONFIG|DATA). */                      // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_cap_envelope_source {                                                                          // | || [O.4.3] SRC_ENM ||
  OMNI_CAP_ENVELOPE_SRC_FALLBACK = 0,   /**< 0b00: Pure Block 2 O.4.2 fallback (0:AWAIT). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_CAP_ENVELOPE_SRC_CONFIG = 1,     /**< 0b01: Compile-time config via O.4.1 or -D. */                           // | || [O.4.3] SRC_CFG ||
  OMNI_CAP_ENVELOPE_SRC_DATA = 2,       /**< 0b10: Verified data/ or caller Leaf 1 policy. */                        // | || [O.4.3] SRC_DAT ||
  OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA = 3 /**< 0b11: Combined config (1) | data (2) mask. */                           // | || [O.4.3] SRC_CDT ||
} omnicode_cap_envelope_source_t;                                                                                    // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 1 Envelope resolution & gates (+1..-2). */                         // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_cap_envelope_status {                                                                          // | || [O.4.3] ST_ENUM ||
  OMNI_CAP_ENVELOPE_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, headroom & reserves ok. */                    // | || [+1] PROCEED    ||
  OMNI_CAP_ENVELOPE_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrow or down-tier shed. */                     // | || [0] AWAIT       ||
  OMNI_CAP_ENVELOPE_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, OOB reserve or bad arg. */                    // | || [-1] ROLLBACK   ||
  OMNI_CAP_ENVELOPE_HALT = -2      /**< Fail-closed NULL:HALT (-2): THERMAL_LOCK off or breach. */                   // | || [NULL] HALT     ||
} omnicode_cap_envelope_status_t;                                                                                    // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_cap_envelope_cpi_signal {                                                                      // | || [O.4.3] CPI_ENM ||
  OMNI_CAP_ENVELOPE_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 0 (0x01) & thermal rails. */                    // | || [+1] CPI_CLEAR  ||
  OMNI_CAP_ENVELOPE_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or shed. */                    // | || [0] CPI_CATCH   ||
  OMNI_CAP_ENVELOPE_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on reserve/tier skew. */                  // | || [-1] CPI_THROW  ||
  OMNI_CAP_ENVELOPE_CPI_TRIP = -2   /**< NULL:TRIP (-2): Breaker on void/thermal breach. */                          // | || [NULL] CPI_TRIP ||
} omnicode_cap_envelope_cpi_signal_t;                                                                                // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD describing an active operating envelope (2B align, #[repr(C)]). */                      // | || [O.4.3] DOC_ENV ||
typedef struct omnicode_cap_envelope {                                                                               // | || [O.4.3] ENV_STR ||
  uint8_t tier_code;            /**< Active tier 0/1/2 or 255 ENV_THERMAL_FAULT_NULL (byte 0). */                    // | || [POD] TIER_CD   ||
  uint8_t thermal_headroom_pct; /**< Observed thermal headroom percentage [0..100] (byte 1). */                      // | || [POD] THRM_HD   ||
  uint8_t thermal_floor_pct;    /**< Active floor percentage [5/15/30/cfg or 0 fault] (byte 2). */                   // | || [POD] THRM_FL   ||
  uint8_t simd_max_bytes;       /**< Max permitted vector width 8/32/64B or 0 on fault (byte 3). */                  // | || [POD] SIMD_MX   ||
  uint16_t ram_reserve_mib;     /**< Host RAM reserve MiB (64/3072/cfg or 0, bytes 4..5). */                         // | || [POD] RAM_RSV   ||
  uint16_t vram_reserve_mib;    /**< Protected display VRAM reserve MiB (0/350/cfg, bytes 6..7). */                  // | || [POD] VRM_RSV   ||
} omnicode_cap_envelope_t;                                                                                         // ==| || [POD] END_ENV   ||
/** @brief Stack-only 24B POD describing one operating envelope row for Floor 5 reader hydration. */                 // | || [O.4.3] DOC_ERW ||
typedef struct omnicode_cap_envelope_row {                                                                           // | || [O.4.3] ERW_STR ||
  uint64_t shed_mask64;      /**< 48-bit shedding mask stripped for this tier (bytes 0..7). */                       // | || [POD] RW_SHED   ||
  uint32_t audio_hz;         /**< PCM audio sample rate 9600/48000/192000/0 (bytes 8..11). */                        // | || [POD] RW_AUD    ||
  uint16_t clock_hz;         /**< Tick cadence 1/60/240/0 Hz (bytes 12..13). */                                      // | || [POD] RW_CLK    ||
  uint8_t tier_code;         /**< Tier code 0, 1, 2 or 255 THERMAL_FAULT_NULL (byte 14). */                          // | || [POD] RW_TIER   ||
  uint8_t thermal_floor_pct; /**< Headroom floor 5/15/30/0% (byte 15). */                                            // | || [POD] RW_FLR    ||
  uint8_t simd_max_bytes;    /**< Max SIMD width 8/32/64/0 B (byte 16). */                                           // | || [POD] RW_SIMD   ||
  uint8_t cacheline_bytes;   /**< SRAM cacheline 32/64/128/0 B (byte 17). */                                         // | || [POD] RW_CLB    ||
  uint8_t reserved_pad[6];   /**< Mandatory explicit zero pad locked == 0 (bytes 18..23). */                         // | || [POD] RW_PAD    ||
} omnicode_cap_envelope_row_t;                                                                                     // ==| || [POD] END_ERW   ||
/** @brief Stack-only 104B POD holding all 4 hydrated operating envelopes (zero heap). */                            // | || [O.4.3] DOC_ETB ||
typedef struct omnicode_cap_envelope_table {                                                                         // | || [O.4.3] ETB_STR ||
  uint32_t interface_rev;                                /**< Rev 5 ABI pin (bytes 0..3). */                         // | || [POD] ET_REV    ||
  uint8_t row_count;                                     /**< Row count == 4 (byte 4). */                            // | || [POD] ET_CNT    ||
  uint8_t source;                                        /**< 2-bit provenance 0..3 (byte 5). */                     // | || [POD] ET_SRC    ||
  uint8_t reserved_pad[2];                               /**< Explicit zero pad (bytes 6..7). */                     // | || [POD] ET_PAD    ||
  omnicode_cap_envelope_row_t rows[OMNI_CAP_ENVELOPE_COUNT]; /**< 4x24B rows (bytes 8..103). */                      // | || [POD] ET_ARR    ||
} omnicode_cap_envelope_table_t;                                                                                   // ==| || [POD] END_ETB   ||
/** @brief Stack-only 12B POD Leaf 1 policy card carrying 8 clamped valves (#[repr(C)]). */                          // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_cap_envelope_cfg {                                                                           // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;       /**< Interface rev matching OMNI_CAP_ENVELOPE_INTERFACE_REV. */                      // | || [POD] REV       ||
  uint8_t mode_mask;            /**< Active Leaf 1 mode mask in [0x08..0x0F] (byte 2). */                            // | || [POD] MODE_MSK  ||
  uint8_t default_tier;         /**< Target default tier in [0..2] (byte 3). */                                      // | || [POD] DEF_TIER  ||
  uint8_t thermal_floor_pct;    /**< Minimum healthy thermal headroom % in [5..80] (byte 4). */                      // | || [POD] THRM_FLR  ||
  uint8_t strict_thermal_trap;  /**< Halt (-2) vs step-down (0) below floor [0..1] (byte 5). */                      // | || [POD] STR_TRAP  ||
  uint8_t headless_boot;        /**< 1=64 MiB headless floor, 0=ram_reserve_mib [0..1] (byte 6). */                  // | || [POD] HEADLESS  ||
  uint8_t display_vram_guard;   /**< 1=vram_reserve_mib, 0=0 MiB headless GPU [0..1] (byte 7). */                    // | || [POD] VRAM_GRD  ||
  uint16_t ram_reserve_mib;     /**< Desktop Zero-Brick RAM reserve in [64..16384] (bytes 8..9). */                  // | || [POD] RAM_MIB   ||
  uint16_t vram_reserve_mib;    /**< Display Zero-Brick VRAM reserve in [0..4096] (bytes 10..11). */                 // | || [POD] VRAM_MIB  ||
} omnicode_cap_envelope_cfg_t;                                                                                     // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying 4-envelope pins, T4 rails & 0x03 baton. */                        // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_cap_envelope_flight_card {                                                                   // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;          /**< Rev matching OMNI_CAP_ENVELOPE_INTERFACE_REV (0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t desktop_ram_reserve_mib;/**< Desktop Zero-Brick reserve == 3072 (bytes 4..5). */                          // | || [FC] RAM_3072   ||
  uint8_t envelope_count;          /**< Bounded operating envelope count == 4 (byte 6). */                           // | || [FC] ENVS_4     ||
  uint8_t envelope_bytes;          /**< Fixed omnicode_cap_envelope_t POD size == 8 (byte 7). */                     // | || [FC] ENV_8      ||
  uint8_t mode_mask;               /**< Resolved Leaf 1 mode mask in [0x08..0x0F] (byte 8). */                       // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;           /**< Active upstream Floor 4A Leaf 0 mask 0x01 (byte 9). */                       // | || [FC] UP_MASK    ||
  uint8_t source;                  /**< Provenance envelope_source_t (0..3, byte 10). */                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;               /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                 // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;              /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                    // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;            /**< Block 4 A.2 fault-inversion & shedding verdict (byte 13). */                 // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;               /**< Block 4 A.3 4-Signal Quad triad_gate (byte 14). */                           // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;              /**< Block 4 A.4 envelope/shed emergence (byte 15). */                            // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;                /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                          // | || [FC] MACRO_CPI  ||
  int8_t micro_si;                 /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                  // | || [FC] MICRO_SI   ||
  int8_t final_t4;                 /**< Composite meet(macro_cpi, micro_si) (byte 18). */                            // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;              /**< Floor 4A baton (0x03 on commit_ok=1, else 0, byte 19). */                    // | || [FC] BATON_MSK  ||
} omnicode_cap_envelope_flight_card_t;                                                                             // ==| || [FC] END_FC     ||
/** @brief Internal narrowing-safe aliases for single-line default 12B policy card initializer. */                   // | || [O.4.3] DOC_SH  ||
#define OMNI_CE_R ((uint16_t)OMNI_CAP_ENVELOPE_AXIOM_REV)                                                            // | || [O.4.3] SH_REV  ||
#define OMNI_CE_M ((uint8_t)OMNI_CAP_ENVELOPE_DEF_MODE_MASK)                                                         // | || [O.4.3] SH_MOD  ||
#define OMNI_CE_T ((uint8_t)OMNI_CAP_ENVELOPE_DEFAULT_TIER)                                                          // | || [O.4.3] SH_TIR  ||
#define OMNI_CE_F ((uint8_t)OMNI_CAP_ENVELOPE_THERMAL_FLOOR_PCT)                                                     // | || [O.4.3] SH_FLR  ||
#define OMNI_CE_S ((uint8_t)OMNI_CAP_ENVELOPE_STRICT_THERMAL_TRAP)                                                   // | || [O.4.3] SH_STR  ||
#define OMNI_CE_H ((uint8_t)OMNI_CAP_ENVELOPE_HEADLESS_BOOT)                                                         // | || [O.4.3] SH_HDL  ||
#define OMNI_CE_D ((uint8_t)OMNI_CAP_ENVELOPE_DISPLAY_VRAM_GUARD)                                                    // | || [O.4.3] SH_DVR  ||
#define OMNI_CE_RM ((uint16_t)OMNI_CAP_ENVELOPE_RAM_RESERVE_MIB)                                                     // | || [O.4.3] SH_RAM  ||
#define OMNI_CE_VM ((uint16_t)OMNI_CAP_ENVELOPE_VRAM_RESERVE_MIB)                                                    // | || [O.4.3] SH_VRM  ||
#define OMNI_CE_DHEAD OMNI_CE_R, OMNI_CE_M, OMNI_CE_T, OMNI_CE_F, OMNI_CE_S                                          // | || [O.4.3] SH_DHD  ||
#define OMNI_CE_DTAIL OMNI_CE_H, OMNI_CE_D, OMNI_CE_RM, OMNI_CE_VM                                                   // | || [O.4.3] SH_DTL  ||
/** @brief Compiled active 12B policy card built from O.3 rev & all 8 O.4.2 envelope valves. */                      // | || [O.4.3] DOC_INI ||
#define OMNI_CAP_ENVELOPE_DEFAULT_CFG {OMNI_CE_DHEAD, OMNI_CE_DTAIL}                                                 // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline aliases for un-overridden survival fallback 12B policy card. */                         // | || [O.4.3] DOC_FB  ||
#define OMNI_CE_FM ((uint8_t)OMNI_CAP_ENVELOPE_MODE_ALL)                                                             // | || [O.4.3] FB_MOD  ||
#define OMNI_CE_FT ((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                                            // | || [O.4.3] FB_TIR  ||
#define OMNI_CE_FF ((uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT)                                                   // | || [O.4.3] FB_FLR  ||
#define OMNI_CE_FS ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_STR  ||
#define OMNI_CE_FH ((uint8_t)OMNI_U_CONST(0))                                                                        // | || [O.4.3] FB_HDL  ||
#define OMNI_CE_FD ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_DVR  ||
#define OMNI_CE_FRM ((uint16_t)OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB)                                                 // | || [O.4.3] FB_RAM  ||
#define OMNI_CE_FVM ((uint16_t)OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB)                                                  // | || [O.4.3] FB_VRM  ||
#define OMNI_CE_FHEAD OMNI_CE_R, OMNI_CE_FM, OMNI_CE_FT, OMNI_CE_FF, OMNI_CE_FS                                      // | || [O.4.3] FB_FHD  ||
#define OMNI_CE_FTAIL OMNI_CE_FH, OMNI_CE_FD, OMNI_CE_FRM, OMNI_CE_FVM                                               // | || [O.4.3] FB_FTL  ||
/** @brief Pure baseline survival fallback 12B policy card pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_CAP_ENVELOPE_FALLBACK_CFG {OMNI_CE_FHEAD, OMNI_CE_FTAIL}                                                // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets four safe power/heat gears (survival, balanced, workstation, thermal fault),      : || [O.5] HUMAN     ||
// ||   :   holds back protected RAM and display VRAM cushions, and sheds wide vectors calmly before silicon overheats. : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 4A Leaf 1 (`0x02` -> `0x03`)    : || [O.5] ENGINE    ||
// ||   :   over prelude/cells/codes/types: 4 tiers, 8 clamped valves, shedding masks & zero-pad 8B/12B/20B PODs.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 4 operating envelopes, Zero-Brick reserve pins, shedding masks & 8 clamped valves locked; yielding -> BODY.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Envelopes, Reserves & SIMD Shedding       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Envelopes/Reserves | [B.2] Policy/DAR | [B.3] Synthesis/Shed | [B.4] WHY & Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 1 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Envelopes & Reserves   : 4-tier catalog, clock/audio/CL/shed tables & Zero-Brick RAM/VRAM.   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy, Meet & DAR     : t4_meet, default/fallback_cfg, validate/resolve & fault_sentinel.   | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Synthesis & Shedding   : clear, coherent, ct_eq, init_tier, eval_headroom & CapSet shed.     | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] O(1) 4-Envelope Profile Catalog & Zero-Brick RAM/VRAM Compute Budgets | Z=0 COGS ]------------+ || [B.1] CATALOG   ||
// || | DOC: WHAT - Classifies 4 operating envelopes (0/1/2/255), maps elasticity profiles & clamps RAM/VRAM reserves.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps host compute budgets safely above OS desktop RAM & display VRAM cushions with zero underflow. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 exposes tier predicates/lookups; B.1.2 computes policy-aware Zero-Brick reserves & budgets.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Four-Envelope Tier Predicates, Elasticity Lookups & Raw Thermal Classification ]------------------- | || [B.1.1] TIERS   ||
/** @brief Return true iff tier_code is one of the 3 active tiers (0/1/2). */                                        // | || [B.1.1] DOC_ACT ||
OMNI_NODISCARD static inline bool omni_cap_envelope_tier_is_active(                                                  // | || [B.1.1] FN_ACT1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_ACT2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_ACT3 ||
  return tier_code <= (uint8_t)OMNI_CAP_ENV_TIER_MAX;                                                              // ==| || [B.1.1] ACT_RET ||
}                                                                                                                    // | || [B.1.1] END_ACT ||
/** @brief Return true iff tier_code is valid (active 0/1/2 or 255 THERMAL_FAULT_NULL). */                           // | || [B.1.1] DOC_VLD ||
OMNI_NODISCARD static inline bool omni_cap_envelope_tier_is_valid(uint8_t tier_code) OMNI_NOEXCEPT {                 // | || [B.1.1] FN_VLD  ||
  return omni_cap_envelope_tier_is_active(tier_code)                                                                 // | || [B.1.1] VLD_1   ||
      || (tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL);                                                  // ==| || [B.1.1] VLD_RET ||
}                                                                                                                    // | || [B.1.1] END_VLD ||
/** @brief Return canonical thermal headroom floor percentage (5/15/30, or 0 on fault/OOB). */                       // | || [B.1.1] DOC_FLR ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_floor_pct_for_tier(                                           // | || [B.1.1] FN_FLR1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_FLR2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_FLR3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] FLR_0   ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT;                                                              // | || [B.1.1] FLR_R0  ||
  }                                                                                                                  // | || [B.1.1] FLR_E0  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] FLR_1   ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT;                                                            // | || [B.1.1] FLR_R1  ||
  }                                                                                                                  // | || [B.1.1] FLR_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] FLR_2   ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT;                                                              // | || [B.1.1] FLR_R2  ||
  }                                                                                                                  // | || [B.1.1] FLR_E2  ||
  return OMNI_CAP_ENV_ZERO_U8;                                                                                     // ==| || [B.1.1] FLR_RET ||
}                                                                                                                    // | || [B.1.1] END_FLR ||
/** @brief Return max permitted vector width in bytes for tier (8/32/64, or 0 on fault/OOB). */                      // | || [B.1.1] DOC_SMD ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_simd_max_for_tier(                                            // | || [B.1.1] FN_SMD1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_SMD2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_SMD3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] SMD_0   ||
    return (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES;                                                                      // | || [B.1.1] SMD_R0  ||
  }                                                                                                                  // | || [B.1.1] SMD_E0  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] SMD_1   ||
    return (uint8_t)OMNI_CAP_SIMD_256_BYTES;                                                                         // | || [B.1.1] SMD_R1  ||
  }                                                                                                                  // | || [B.1.1] SMD_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] SMD_2   ||
    return (uint8_t)OMNI_CAP_SIMD_512_BYTES;                                                                         // | || [B.1.1] SMD_R2  ||
  }                                                                                                                  // | || [B.1.1] SMD_E2  ||
  return OMNI_CAP_ENV_ZERO_U8;                                                                                     // ==| || [B.1.1] SMD_RET ||
}                                                                                                                    // | || [B.1.1] END_SMD ||
/** @brief Return vertical elasticity tick clock cadence in Hz (1/60/240, or 0 on fault/OOB). */                     // | || [B.1.1] DOC_CLK ||
OMNI_NODISCARD static inline uint16_t omni_cap_envelope_clock_hz_for_tier(                                           // | || [B.1.1] FN_CLK1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_CLK2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_CLK3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] CLK_0   ||
    return (uint16_t)OMNI_CAP_ENV_CLOCK_MIN_HZ;                                                                      // | || [B.1.1] CLK_R0  ||
  }                                                                                                                  // | || [B.1.1] CLK_E0  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] CLK_1   ||
    return (uint16_t)OMNI_CAP_ENV_CLOCK_IDEAL_HZ;                                                                    // | || [B.1.1] CLK_R1  ||
  }                                                                                                                  // | || [B.1.1] CLK_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] CLK_2   ||
    return (uint16_t)OMNI_CAP_ENV_CLOCK_MAX_HZ;                                                                      // | || [B.1.1] CLK_R2  ||
  }                                                                                                                  // | || [B.1.1] CLK_E2  ||
  return OMNI_CAP_ENV_ZERO_U16;                                                                                    // ==| || [B.1.1] CLK_RET ||
}                                                                                                                    // | || [B.1.1] END_CLK ||
/** @brief Return vertical elasticity PCM audio rate in Hz (9600/48000/192000, or 0 on fault). */                    // | || [B.1.1] DOC_AUD ||
OMNI_NODISCARD static inline uint32_t omni_cap_envelope_audio_hz_for_tier(                                           // | || [B.1.1] FN_AUD1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_AUD2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_AUD3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] AUD_0   ||
    return (uint32_t)OMNI_CAP_ENV_AUDIO_MIN_HZ;                                                                      // | || [B.1.1] AUD_R0  ||
  }                                                                                                                  // | || [B.1.1] AUD_E0  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] AUD_1   ||
    return (uint32_t)OMNI_CAP_ENV_AUDIO_IDEAL_HZ;                                                                    // | || [B.1.1] AUD_R1  ||
  }                                                                                                                  // | || [B.1.1] AUD_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] AUD_2   ||
    return (uint32_t)OMNI_CAP_ENV_AUDIO_MAX_HZ;                                                                      // | || [B.1.1] AUD_R2  ||
  }                                                                                                                  // | || [B.1.1] AUD_E2  ||
  return OMNI_CAP_ENV_ZERO_U32;                                                                                    // ==| || [B.1.1] AUD_RET ||
}                                                                                                                    // | || [B.1.1] END_AUD ||
/** @brief Return SRAM cacheline width in bytes for tier (32/64/128 via cells.h, or 0 on fault). */                  // | || [B.1.1] DOC_CLB ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_cacheline_for_tier(                                           // | || [B.1.1] FN_CLB1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_CLB2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_CLB3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] CLB_0   ||
    return (uint8_t)OMNI_CACHELINE_BYTES_MIN;                                                                        // | || [B.1.1] CLB_R0  ||
  }                                                                                                                  // | || [B.1.1] CLB_E0  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] CLB_1   ||
    return (uint8_t)OMNI_CACHELINE_BYTES;                                                                            // | || [B.1.1] CLB_R1  ||
  }                                                                                                                  // | || [B.1.1] CLB_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] CLB_2   ||
    return (uint8_t)OMNI_CACHELINE_BYTES_MAX;                                                                        // | || [B.1.1] CLB_R2  ||
  }                                                                                                                  // | || [B.1.1] CLB_E2  ||
  return OMNI_CAP_ENV_ZERO_U8;                                                                                     // ==| || [B.1.1] CLB_RET ||
}                                                                                                                    // | || [B.1.1] END_CLB ||
/** @brief Return canonical 48-bit shedding mask stripped for tier (fail-closed VALID_MASK48). */                    // | || [B.1.1] DOC_SHM ||
OMNI_NODISCARD static inline uint64_t omni_cap_envelope_shed_mask_for_tier(                                          // | || [B.1.1] FN_SHM1 ||
    uint8_t tier_code                                                                                                // | || [B.1.1] FN_SHM2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_SHM3 ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX) {                                                          // | || [B.1.1] SHM_2   ||
    return OMNI_CAP_ENV_ZERO_U64;                                                                                    // | || [B.1.1] SHM_R2  ||
  }                                                                                                                  // | || [B.1.1] SHM_E2  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL) {                                                           // | || [B.1.1] SHM_1   ||
    return OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64;                                                                       // | || [B.1.1] SHM_R1  ||
  }                                                                                                                  // | || [B.1.1] SHM_E1  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN) {                                                             // | || [B.1.1] SHM_0   ||
    return OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64;                                                                       // | || [B.1.1] SHM_R0  ||
  }                                                                                                                  // | || [B.1.1] SHM_E0  ||
  return OMNI_CAP_ENV_SHED_ALL_MASK64;                                                                             // ==| || [B.1.1] SHM_RET ||
}                                                                                                                    // | || [B.1.1] END_SHM ||
/** @brief Classify raw thermal headroom % into tier (0/1/2, or 0xFF if <5% or >100% poison). */                     // | || [B.1.1] DOC_RAW ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_raw_tier_for_headroom(                                        // | || [B.1.1] FN_RAW1 ||
    uint8_t headroom_pct                                                                                             // | || [B.1.1] FN_RAW2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_RAW3 ||
  if ((headroom_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING)                                                     // | || [B.1.1] RAW_BAD ||
      || (headroom_pct < (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)) {                                             // | || [B.1.1] RAW_LO  ||
    return (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL;                                                                 // | || [B.1.1] RAW_RFF ||
  }                                                                                                                  // | || [B.1.1] RAW_EB  ||
  if (headroom_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT) {                                                 // | || [B.1.1] RAW_T2  ||
    return (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX;                                                                    // | || [B.1.1] RAW_R2  ||
  }                                                                                                                  // | || [B.1.1] RAW_E2  ||
  if (headroom_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT) {                                               // | || [B.1.1] RAW_T1  ||
    return (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL;                                                                     // | || [B.1.1] RAW_R1  ||
  }                                                                                                                  // | || [B.1.1] RAW_E1  ||
  return (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN;                                                                       // ==| || [B.1.1] RAW_RET ||
}                                                                                                                    // | || [B.1.1] END_RAW ||
// || | ---[ B.1.2: Zero-Brick RAM & Display VRAM Reserve Clamps & Saturating Compute Budgets ]-----------------------  | || [B.1.2] RESERVE ||
/** @brief Return effective host RAM reserve in MiB for validated cfg (64 headless vs desktop). */                   // | || [B.1.2] DOC_RMC ||
OMNI_NODISCARD static inline uint16_t omni_cap_envelope_ram_reserve_for_cfg(                                         // | || [B.1.2] FN_RMC1 ||
    const omnicode_cap_envelope_cfg_t *cfg                                                                           // | || [B.1.2] FN_RMC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_RMC3 ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.2] RMC_NUL ||
    return (uint16_t)OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB;                                                           // | || [B.1.2] RMC_DEF ||
  }                                                                                                                  // | || [B.1.2] RMC_ENL ||
  if (cfg->headless_boot != OMNI_CAP_ENV_ZERO_U8) {                                                                  // | || [B.1.2] RMC_HDL ||
    return (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB;                                                            // | || [B.1.2] RMC_R64 ||
  }                                                                                                                  // | || [B.1.2] RMC_EHD ||
  return cfg->ram_reserve_mib;                                                                                     // ==| || [B.1.2] RMC_RET ||
}                                                                                                                    // | || [B.1.2] END_RMC ||
/** @brief Return effective display VRAM reserve MiB for validated cfg (0 off vs vram_reserve). */                   // | || [B.1.2] DOC_VMC ||
OMNI_NODISCARD static inline uint16_t omni_cap_envelope_vram_reserve_for_cfg(                                        // | || [B.1.2] FN_VMC1 ||
    const omnicode_cap_envelope_cfg_t *cfg                                                                           // | || [B.1.2] FN_VMC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_VMC3 ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.1.2] VMC_NUL ||
    return (uint16_t)OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB;                                                            // | || [B.1.2] VMC_DEF ||
  }                                                                                                                  // | || [B.1.2] VMC_ENL ||
  if (cfg->display_vram_guard == OMNI_CAP_ENV_ZERO_U8) {                                                             // | || [B.1.2] VMC_OFF ||
    return OMNI_CAP_ENV_ZERO_U16;                                                                                    // | || [B.1.2] VMC_R0  ||
  }                                                                                                                  // | || [B.1.2] VMC_EOF ||
  return cfg->vram_reserve_mib;                                                                                    // ==| || [B.1.2] VMC_RET ||
}                                                                                                                    // | || [B.1.2] END_VMC ||
/** @brief Return Zero-Brick saturating usable compute RAM MiB above reserve (0 on underflow). */                    // | || [B.1.2] DOC_URM ||
OMNI_NODISCARD static inline uint32_t omni_cap_envelope_usable_ram_mib(                                              // | || [B.1.2] FN_URM1 ||
    uint32_t total_ram_mib, uint16_t reserve_mib                                                                     // | || [B.1.2] FN_URM2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_URM3 ||
  const uint32_t res = (uint32_t)reserve_mib;                                                                        // | || [B.1.2] URM_RES ||
  if (total_ram_mib <= res) {                                                                                        // | || [B.1.2] URM_LOW ||
    return OMNI_CAP_ENV_ZERO_U32;                                                                                    // | || [B.1.2] URM_R0  ||
  }                                                                                                                  // | || [B.1.2] URM_ELW ||
  return total_ram_mib - res;                                                                                      // ==| || [B.1.2] URM_RET ||
}                                                                                                                    // | || [B.1.2] END_URM ||
/** @brief Return Zero-Brick saturating usable compute VRAM MiB above display floor (0 on under). */                 // | || [B.1.2] DOC_UVM ||
OMNI_NODISCARD static inline uint32_t omni_cap_envelope_usable_vram_mib(                                             // | || [B.1.2] FN_UVM1 ||
    uint32_t addressable_vram_mib, uint16_t reserve_mib                                                              // | || [B.1.2] FN_UVM2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_UVM3 ||
  const uint32_t res = (uint32_t)reserve_mib;                                                                        // | || [B.1.2] UVM_RES ||
  if (addressable_vram_mib <= res) {                                                                                 // | || [B.1.2] UVM_LOW ||
    return OMNI_CAP_ENV_ZERO_U32;                                                                                    // | || [B.1.2] UVM_R0  ||
  }                                                                                                                  // | || [B.1.2] UVM_ELW ||
  return addressable_vram_mib - res;                                                                               // ==| || [B.1.2] UVM_RET ||
}                                                                                                                    // | || [B.1.2] END_UVM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> T4 Meet Lattice, Policy Resolution & DAR Fault Sentinel Map | Z=0 POLICY ]------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Implements T4 meet lattice, default/fallback 12B cfg, Null-Sink-Dominant resolve & Tryte5 DAR map.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures poison THERMAL_LOCK/void cfg halts (-2) before null-sink checks and separates 0xF3 vs 0xFD. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 provides T4 meet & 12B policy validation/resolution; B.2.2 maps status & thermal sentinels.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Monotone T4 Meet Lattice, Default/Fallback Accessors & Null-Sink-Dominant Policy Resolution ]------ | || [B.2.1] GATE    ||
/** @brief Monotone T4 meet-lattice returning the more severe of two -SI envelope statuses. */                       // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_t4_meet(                            // | || [B.2.1] FN_MT1  ||
    enum omnicode_cap_envelope_status a, enum omnicode_cap_envelope_status b                                         // | || [B.2.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_MT3  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Return active compiled default 12B Leaf 1 policy card reflecting all 8 O.4.2 valves. */                   // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_cap_envelope_cfg_t                                                             // | || [B.2.1] RET_DCF ||
omni_cap_envelope_default_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [B.2.1] FN_DCF  ||
  const omnicode_cap_envelope_cfg_t cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                             // | || [B.2.1] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return pure un-overridden O.3 survival fallback 12B policy card (0x0F, tier 1, 15%). */                   // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_cap_envelope_cfg_t                                                             // | || [B.2.1] RET_FCF ||
omni_cap_envelope_fallback_cfg(void) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_FCF  ||
  const omnicode_cap_envelope_cfg_t cfg = OMNI_CAP_ENVELOPE_FALLBACK_CFG;                                            // | || [B.2.1] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Validate caller 12B Leaf 1 policy card (+1 nominal, 0 narrow/relax, -1 skew, -2 HALT). */                 // | || [B.2.1] DOC_VLC ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [B.2.1] RET_VLC ||
omni_cap_envelope_validate_cfg(const omnicode_cap_envelope_cfg_t *cfg) OMNI_NOEXCEPT {                               // | || [B.2.1] FN_VLC  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] VL_NUL  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.2.1] VL_RNUL ||
  }                                                                                                                  // | || [B.2.1] VL_ENUL ||
  if ((cfg->interface_rev == OMNI_CAP_ENVELOPE_VOID_U16)                                                             // | || [B.2.1] VL_PS1  ||
      || ((cfg->mode_mask & (uint8_t)OMNI_CAP_ENVELOPE_MODE_THERMAL_LOCK)                                            // | || [B.2.1] VL_PS2A ||
          == OMNI_CAP_ENV_ZERO_U8)) {                                                                                // | || [B.2.1] VL_PS2B ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.2.1] VL_RHLT ||
  }                                                                                                                  // | || [B.2.1] VL_EPS  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_CAP_ENVELOPE_INTERFACE_REV)                                              // | || [B.2.1] VL_SK1  ||
      || (cfg->mode_mask > (uint8_t)OMNI_CAP_ENVELOPE_MODE_ALL)                                                      // | || [B.2.1] VL_SK2  ||
      || !omni_cap_envelope_tier_is_active(cfg->default_tier)                                                        // | || [B.2.1] VL_SK3  ||
      || (cfg->thermal_floor_pct < (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                      // | || [B.2.1] VL_SK4A ||
      || (cfg->thermal_floor_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_CLAMP_HI_PCT)                                 // | || [B.2.1] VL_SK4B ||
      || (cfg->strict_thermal_trap > OMNI_CAP_ENV_ONE_U8)                                                            // | || [B.2.1] VL_SK5A ||
      || (cfg->headless_boot > OMNI_CAP_ENV_ONE_U8)                                                                  // | || [B.2.1] VL_SK5B ||
      || (cfg->display_vram_guard > OMNI_CAP_ENV_ONE_U8)                                                             // | || [B.2.1] VL_SK5C ||
      || (cfg->ram_reserve_mib < (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB)                                      // | || [B.2.1] VL_SK6A ||
      || (cfg->ram_reserve_mib > (uint16_t)OMNI_CAP_ENV_RAM_RESERVE_MAX_MIB)                                         // | || [B.2.1] VL_SK6B ||
      || (cfg->vram_reserve_mib > (uint16_t)OMNI_CAP_ENV_VRAM_RESERVE_MAX_MIB)) {                                    // | || [B.2.1] VL_SK6C ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.2.1] VL_RRBK ||
  }                                                                                                                  // | || [B.2.1] VL_ESK  ||
  if ((cfg->mode_mask != (uint8_t)OMNI_CAP_ENVELOPE_MODE_ALL)                                                        // | || [B.2.1] VL_AW1  ||
      || (cfg->strict_thermal_trap == OMNI_CAP_ENV_ZERO_U8)) {                                                       // | || [B.2.1] VL_AW2  ||
    return OMNI_CAP_ENVELOPE_AWAIT;                                                                                  // | || [B.2.1] VL_RAWT ||
  }                                                                                                                  // | || [B.2.1] VL_EAW  ||
  return OMNI_CAP_ENVELOPE_PROCEED;                                                                                // ==| || [B.2.1] VL_RPRD ||
}                                                                                                                    // | || [B.2.1] END_VLC ||
/** @brief Return true iff src lies inside the valid 2-bit provenance range [0..3]. */                               // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_cap_envelope_source_is_valid(                                                 // | || [B.2.1] FN_SV1  ||
    omnicode_cap_envelope_source_t src                                                                               // | || [B.2.1] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SV3  ||
  return ((int)src >= (int)OMNI_CAP_ENVELOPE_SRC_FALLBACK)                                                           // | || [B.2.1] SV_LO   ||
      && ((int)src <= (int)OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA);                                                     // ==| || [B.2.1] SV_HI   ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief Return true iff provenance tag represents pure survival fallback (0b00). */                               // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_cap_envelope_source_is_fallback(                                              // | || [B.2.1] FN_SF1  ||
    omnicode_cap_envelope_source_t src                                                                               // | || [B.2.1] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SF3  ||
  return src == OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                                                    // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Return true iff valid provenance carries the config bit (0b01 or 0b11). */                                // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_cap_envelope_source_has_config(                                               // | || [B.2.1] FN_SC1  ||
    omnicode_cap_envelope_source_t src                                                                               // | || [B.2.1] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SC3  ||
  return omni_cap_envelope_source_is_valid(src)                                                                      // | || [B.2.1] SC_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_ENVELOPE_SRC_CONFIG) != 0U);                                       // ==| || [B.2.1] SC_BIT  ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief Return true iff valid provenance carries the data bit (0b10 or 0b11). */                                  // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_cap_envelope_source_has_data(                                                 // | || [B.2.1] FN_SD1  ||
    omnicode_cap_envelope_source_t src                                                                               // | || [B.2.1] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SD3  ||
  return omni_cap_envelope_source_is_valid(src)                                                                      // | || [B.2.1] SD_VLD  ||
      && ((((unsigned)src) & (unsigned)OMNI_CAP_ENVELOPE_SRC_DATA) != 0U);                                         // ==| || [B.2.1] SD_BIT  ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Provenance-aware Null-Sink-Dominant resolver (HALT beats NULL sink or bad src). */                        // | || [B.2.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [B.2.1] RET_RF  ||
omni_cap_envelope_resolve_cfg_from(                                                                                  // | || [B.2.1] FN_RF1  ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.2.1] FN_RF2  ||
    omnicode_cap_envelope_source_t caller_src,                                                                       // | || [B.2.1] FN_RF3  ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [B.2.1] FN_RF4  ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src                                                            // | || [B.2.1] FN_RF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RF6  ||
  omnicode_cap_envelope_cfg_t chosen = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                                // | || [B.2.1] RS_DEF  ||
  omnicode_cap_envelope_source_t src = (OMNI_CAP_ENVELOPE_CFG_INJECTED > 0)                                          // | || [B.2.1] RS_SR1  ||
      ? OMNI_CAP_ENVELOPE_SRC_CONFIG : OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                               // | || [B.2.1] RS_SR2  ||
  enum omnicode_cap_envelope_status st;                                                                              // | || [B.2.1] RS_ST   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_HAS  ||
    chosen = *cfg;                                                                                                   // | || [B.2.1] RS_CPY  ||
  }                                                                                                                  // | || [B.2.1] RS_EHAS ||
  st = omni_cap_envelope_validate_cfg(&chosen);                                                                      // | || [B.2.1] RS_VAL  ||
  if (st == OMNI_CAP_ENVELOPE_HALT) {                                                                                // | || [B.2.1] RS_HLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.2.1] RS_RHL  ||
  }                                                                                                                  // | || [B.2.1] RS_EHL  ||
  if ((out_cfg == OMNI_NULL) || (st == OMNI_CAP_ENVELOPE_ROLLBACK)                                                   // | || [B.2.1] RS_RB1  ||
      || !omni_cap_envelope_source_is_valid(caller_src)) {                                                           // | || [B.2.1] RS_RB2  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.2.1] RS_RRB  ||
  }                                                                                                                  // | || [B.2.1] RS_ERB  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.1] RS_CS1  ||
    src = omni_cap_envelope_source_is_fallback(caller_src)                                                           // | || [B.2.1] RS_CS2  ||
        ? OMNI_CAP_ENVELOPE_SRC_DATA : caller_src;                                                                   // | || [B.2.1] RS_CS3  ||
  }                                                                                                                  // | || [B.2.1] RS_ECS  ||
  *out_cfg = chosen;                                                                                                 // | || [B.2.1] RS_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] RS_WS1  ||
    *out_src = src;                                                                                                  // | || [B.2.1] RS_WS2  ||
  }                                                                                                                  // | || [B.2.1] RS_WSE  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] RS_NUL  ||
    return OMNI_CAP_ENVELOPE_AWAIT;                                                                                  // | || [B.2.1] RS_RAW  ||
  }                                                                                                                  // | || [B.2.1] RS_ENL  ||
  if (omni_cap_envelope_source_has_config(src)) {                                                                    // | || [B.2.1] RS_CF1  ||
    return omni_cap_envelope_t4_meet(st, OMNI_CAP_ENVELOPE_AWAIT);                                                   // | || [B.2.1] RS_CF2  ||
  }                                                                                                                  // | || [B.2.1] RS_ECF  ||
  return st;                                                                                                       // ==| || [B.2.1] RS_RET  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Null-Sink-Dominant policy resolver delegating with SRC_DATA provenance cleanly. */                        // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_resolve_cfg(                        // | || [B.2.1] FN_RES1 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.2.1] FN_RES2 ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [B.2.1] FN_RES3 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src                                                            // | || [B.2.1] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RES5 ||
  return omni_cap_envelope_resolve_cfg_from(                                                                         // | || [B.2.1] RS_DL1  ||
      cfg, OMNI_CAP_ENVELOPE_SRC_DATA, out_cfg, out_src);                                                          // ==| || [B.2.1] RS_DL2  ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || | ---[ B.2.2: Tryte5 DAR Fault-Sentinel & Thermal-Sentinel Translators (0xF6/0xF5/0xF9/0xFD/0xF3) ]-------------- | || [B.2.2] DAR_MAP ||
/** @brief Map Leaf 1 -SI status onto Floor 2A Tryte5 sentinel code (0xF6/0xF5/0xF9/0xF3). */                        // | || [B.2.2] DOC_FSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_fault_sentinel(                                               // | || [B.2.2] FN_FSN1 ||
    enum omnicode_cap_envelope_status st                                                                             // | || [B.2.2] FN_FSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_FSN3 ||
  if (st == OMNI_CAP_ENVELOPE_PROCEED) {                                                                             // | || [B.2.2] FS_PRD  ||
    return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // | || [B.2.2] FS_RF6  ||
  }                                                                                                                  // | || [B.2.2] FS_EPR  ||
  if (st == OMNI_CAP_ENVELOPE_AWAIT) {                                                                               // | || [B.2.2] FS_AWT  ||
    return (uint8_t)OMNI_SENTINEL_AWAIT;                                                                             // | || [B.2.2] FS_RF5  ||
  }                                                                                                                  // | || [B.2.2] FS_EAW  ||
  if (st == OMNI_CAP_ENVELOPE_ROLLBACK) {                                                                            // | || [B.2.2] FS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.2.2] FS_RF9  ||
  }                                                                                                                  // | || [B.2.2] FS_ERB  ||
  return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // ==| || [B.2.2] FS_RF3  ||
}                                                                                                                    // | || [B.2.2] END_FSN ||
/** @brief Map headroom % + policy cfg onto exact Tryte5 sentinel (0xFF/0xF3/0xF9/0xFD/0xF6). */                     // | || [B.2.2] DOC_TSN ||
OMNI_NODISCARD static inline uint8_t omni_cap_envelope_thermal_sentinel(                                             // | || [B.2.2] FN_TSN1 ||
    uint8_t headroom_pct, const omnicode_cap_envelope_cfg_t *cfg                                                     // | || [B.2.2] FN_TSN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_TSN3 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [B.2.2] TS_CFG  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [B.2.2] TS_SRC  ||
  const enum omnicode_cap_envelope_status cfg_st =                                                                   // | || [B.2.2] TS_RS1  ||
      omni_cap_envelope_resolve_cfg(cfg, &res_cfg, &res_src);                                                        // | || [B.2.2] TS_RS2  ||
  if (cfg_st == OMNI_CAP_ENVELOPE_HALT) {                                                                            // | || [B.2.2] TS_HLT  ||
    return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // | || [B.2.2] TS_RF3  ||
  }                                                                                                                  // | || [B.2.2] TS_EHL  ||
  if ((headroom_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING)                                                     // | || [B.2.2] TS_OOB  ||
      || (cfg_st == OMNI_CAP_ENVELOPE_ROLLBACK)) {                                                                   // | || [B.2.2] TS_RBK  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.2.2] TS_RF9  ||
  }                                                                                                                  // | || [B.2.2] TS_EOB  ||
  if (headroom_pct < (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT) {                                                  // | || [B.2.2] TS_CRT  ||
    return (uint8_t)OMNI_SENTINEL_NULL;                                                                              // | || [B.2.2] TS_RFF  ||
  }                                                                                                                  // | || [B.2.2] TS_ECR  ||
  if ((headroom_pct < res_cfg.thermal_floor_pct)                                                                     // | || [B.2.2] TS_ST1  ||
      && (res_cfg.strict_thermal_trap != OMNI_CAP_ENV_ZERO_U8)) {                                                    // | || [B.2.2] TS_ST2  ||
    return (uint8_t)OMNI_SENTINEL_HALT;                                                                              // | || [B.2.2] TS_RS3  ||
  }                                                                                                                  // | || [B.2.2] TS_EST  ||
  if ((headroom_pct < (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT)                                                 // | || [B.2.2] TS_LO1  ||
      || (headroom_pct < res_cfg.thermal_floor_pct)) {                                                               // | || [B.2.2] TS_LO2  ||
    return (uint8_t)OMNI_TRAP_THERMAL_POWER;                                                                         // | || [B.2.2] TS_RFD  ||
  }                                                                                                                  // | || [B.2.2] TS_ELO  ||
  return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // ==| || [B.2.2] TS_RF6  ||
}                                                                                                                    // | || [B.2.2] END_TSN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} 8B Envelope Synthesis, Headroom Evaluation & CapSet SIMD Shedding | Z=0 SHED ]----------------+ || [B.3] SHEDDING  ||
// || | DOC: WHAT - Scrubs/checks 8B envelopes, evaluates thermal headroom & sheds 48b/24B CapSet SIMD lanes safely.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Validate-Before-Write & HALT-over-Null-Sink so thermal breaches never mutate live sinks.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs clear/coherent/ct_eq/init_tier/eval_headroom & B.3.2 runs shed_mask48/shed_cap_set.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Volatile 8B Envelope Scrub, Coherence, CT-Eq, Tier Materializer & Headroom Gate ]------------------ | || [B.3.1] ENV_OPS ||
/** @brief Volatile-scrub all 8 bytes of an operating envelope via Floor 0 bytes.h. */                               // | || [B.3.1] DOC_CLR ||
static inline void omni_cap_envelope_clear(omnicode_cap_envelope_t *env) OMNI_NOEXCEPT {                             // | || [B.3.1] FN_CLR  ||
  if (env == OMNI_NULL) {                                                                                            // | || [B.3.1] CL_NUL  ||
    return;                                                                                                          // | || [B.3.1] CL_RET  ||
  }                                                                                                                  // | || [B.3.1] CL_ENL  ||
  omni_memzero_fixed((void *)env, sizeof(omnicode_cap_envelope_t));                                                // ==| || [B.3.1] CL_ZRO  ||
}                                                                                                                    // | || [B.3.1] END_CLR ||
/** @brief Return true iff env is non-null and its tier, headroom, floor, SIMD & reserves cohere. */                 // | || [B.3.1] DOC_COH ||
OMNI_NODISCARD static inline bool omni_cap_envelope_is_coherent(                                                     // | || [B.3.1] FN_COH1 ||
    const omnicode_cap_envelope_t *env                                                                               // | || [B.3.1] FN_COH2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_COH3 ||
  if ((env == OMNI_NULL) || !omni_cap_envelope_tier_is_valid(env->tier_code)) {                                      // | || [B.3.1] CH_NUL  ||
    return false;                                                                                                    // | || [B.3.1] CH_RF1  ||
  }                                                                                                                  // | || [B.3.1] CH_ENL  ||
  if (env->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL) {                                                  // | || [B.3.1] CH_FLT  ||
    return (env->thermal_headroom_pct <= (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING)                                  // | || [B.3.1] CH_FL1  ||
        && (env->thermal_floor_pct == OMNI_CAP_ENV_ZERO_U8)                                                          // | || [B.3.1] CH_FL2  ||
        && (env->simd_max_bytes == OMNI_CAP_ENV_ZERO_U8);                                                            // | || [B.3.1] CH_FL3  ||
  }                                                                                                                  // | || [B.3.1] CH_EFL  ||
  return (env->thermal_headroom_pct <= (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING)                                    // | || [B.3.1] CH_OK1  ||
      && (env->thermal_headroom_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                  // | || [B.3.1] CH_OK2  ||
      && (env->thermal_floor_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                     // | || [B.3.1] CH_OK3  ||
      && (env->thermal_floor_pct <= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_CLAMP_HI_PCT)                                // | || [B.3.1] CH_OK4  ||
      && (env->simd_max_bytes == omni_cap_envelope_simd_max_for_tier(env->tier_code))                                // | || [B.3.1] CH_OK5  ||
      && (env->ram_reserve_mib >= (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB)                                     // | || [B.3.1] CH_OK6  ||
      && (env->ram_reserve_mib <= (uint16_t)OMNI_CAP_ENV_RAM_RESERVE_MAX_MIB)                                        // | || [B.3.1] CH_OK7  ||
      && (env->vram_reserve_mib <= (uint16_t)OMNI_CAP_ENV_VRAM_RESERVE_MAX_MIB);                                   // ==| || [B.3.1] CH_RET  ||
}                                                                                                                    // | || [B.3.1] END_COH ||
/** @brief Constant-time 8B envelope equality check dogfooding Floor 0 bytes.h omni_ct_bytes_eq. */                  // | || [B.3.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_cap_envelope_ct_equal(                                                        // | || [B.3.1] FN_CEQ1 ||
    const omnicode_cap_envelope_t *a, const omnicode_cap_envelope_t *b                                               // | || [B.3.1] FN_CEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_CEQ3 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.3.1] EQ_NUL  ||
    return false;                                                                                                    // | || [B.3.1] EQ_RF   ||
  }                                                                                                                  // | || [B.3.1] EQ_ENL  ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.3.1] EQ_CT1  ||
      (const uint8_t *)(const void *)a,                                                                              // | || [B.3.1] EQ_CT2A ||
      (const uint8_t *)(const void *)b, sizeof(omnicode_cap_envelope_t));                                          // ==| || [B.3.1] EQ_CT2B ||
}                                                                                                                    // | || [B.3.1] END_CEQ ||
/** @brief Materialize a canonical 8B envelope descriptor for tier 0/1/2/255 under policy cfg. */                    // | || [B.3.1] DOC_INT ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_init_tier(                          // | || [B.3.1] FN_INT1 ||
    uint8_t tier_code,                                                                                               // | || [B.3.1] FN_INT2 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.3.1] FN_INT3 ||
    omnicode_cap_envelope_t *OMNI_RESTRICT out_env                                                                   // | || [B.3.1] FN_INT4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_INT5 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [B.3.1] IN_CFG  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [B.3.1] IN_SRC  ||
  const enum omnicode_cap_envelope_status cfg_st =                                                                   // | || [B.3.1] IN_RS1  ||
      omni_cap_envelope_resolve_cfg(cfg, &res_cfg, &res_src);                                                        // | || [B.3.1] IN_RS2  ||
  if (cfg_st == OMNI_CAP_ENVELOPE_HALT) {                                                                            // | || [B.3.1] IN_HLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.1] IN_RHL  ||
  }                                                                                                                  // | || [B.3.1] IN_EHL  ||
  if ((cfg_st == OMNI_CAP_ENVELOPE_ROLLBACK) || (out_env == OMNI_NULL)                                               // | || [B.3.1] IN_RB1  ||
      || !omni_cap_envelope_tier_is_valid(tier_code)) {                                                              // | || [B.3.1] IN_RB2  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.1] IN_RRB  ||
  }                                                                                                                  // | || [B.3.1] IN_ERB  ||
  if (tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL) {                                                       // | || [B.3.1] IN_FL1  ||
    out_env->tier_code = (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL;                                                   // | || [B.3.1] IN_FL2  ||
    out_env->thermal_headroom_pct = OMNI_CAP_ENV_ZERO_U8;                                                            // | || [B.3.1] IN_FL3  ||
    out_env->thermal_floor_pct = OMNI_CAP_ENV_ZERO_U8;                                                               // | || [B.3.1] IN_FL4  ||
    out_env->simd_max_bytes = OMNI_CAP_ENV_ZERO_U8;                                                                  // | || [B.3.1] IN_FL5  ||
    out_env->ram_reserve_mib = omni_cap_envelope_ram_reserve_for_cfg(&res_cfg);                                      // | || [B.3.1] IN_FL6  ||
    out_env->vram_reserve_mib = omni_cap_envelope_vram_reserve_for_cfg(&res_cfg);                                    // | || [B.3.1] IN_FL7  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.1] IN_FLR  ||
  }                                                                                                                  // | || [B.3.1] IN_EFL  ||
  out_env->tier_code = tier_code;                                                                                    // | || [B.3.1] IN_W1   ||
  out_env->thermal_headroom_pct = omni_cap_envelope_floor_pct_for_tier(tier_code);                                   // | || [B.3.1] IN_W2   ||
  out_env->thermal_floor_pct = omni_cap_envelope_floor_pct_for_tier(tier_code);                                      // | || [B.3.1] IN_W3   ||
  out_env->simd_max_bytes = omni_cap_envelope_simd_max_for_tier(tier_code);                                          // | || [B.3.1] IN_W4   ||
  out_env->ram_reserve_mib = omni_cap_envelope_ram_reserve_for_cfg(&res_cfg);                                        // | || [B.3.1] IN_W5   ||
  out_env->vram_reserve_mib = omni_cap_envelope_vram_reserve_for_cfg(&res_cfg);                                      // | || [B.3.1] IN_W6   ||
  if (tier_code < res_cfg.default_tier) {                                                                            // | || [B.3.1] IN_DWN  ||
    return omni_cap_envelope_t4_meet(cfg_st, OMNI_CAP_ENVELOPE_AWAIT);                                               // | || [B.3.1] IN_RAW  ||
  }                                                                                                                  // | || [B.3.1] IN_EDW  ||
  return cfg_st;                                                                                                   // ==| || [B.3.1] IN_RET  ||
}                                                                                                                    // | || [B.3.1] END_INT ||
/** @brief Validate-Before-Write thermal headroom gate producing an 8B envelope or halting (-2). */                  // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_eval_headroom(                      // | || [B.3.1] FN_EVL1 ||
    uint8_t headroom_pct,                                                                                            // | || [B.3.1] FN_EVL2 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.3.1] FN_EVL3 ||
    omnicode_cap_envelope_t *OMNI_RESTRICT out_env                                                                   // | || [B.3.1] FN_EVL4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_EVL5 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [B.3.1] EV_CFG  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [B.3.1] EV_SRC  ||
  const enum omnicode_cap_envelope_status cfg_st =                                                                   // | || [B.3.1] EV_RS1  ||
      omni_cap_envelope_resolve_cfg(cfg, &res_cfg, &res_src);                                                        // | || [B.3.1] EV_RS2  ||
  uint8_t raw_tier;                                                                                                  // | || [B.3.1] EV_RT   ||
  uint8_t chosen_tier;                                                                                               // | || [B.3.1] EV_CT   ||
  enum omnicode_cap_envelope_status out_st;                                                                          // | || [B.3.1] EV_OS   ||
  if (cfg_st == OMNI_CAP_ENVELOPE_HALT) {                                                                            // | || [B.3.1] EV_HLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.1] EV_RHL  ||
  }                                                                                                                  // | || [B.3.1] EV_EHL  ||
  if (headroom_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING) {                                                    // | || [B.3.1] EV_OOB  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.1] EV_ROB  ||
  }                                                                                                                  // | || [B.3.1] EV_EOB  ||
  raw_tier = omni_cap_envelope_raw_tier_for_headroom(headroom_pct);                                                  // | || [B.3.1] EV_RAW  ||
  if (raw_tier == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL) {                                                        // | || [B.3.1] EV_FLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.1] EV_RFL  ||
  }                                                                                                                  // | || [B.3.1] EV_EFL  ||
  if ((headroom_pct < res_cfg.thermal_floor_pct)                                                                     // | || [B.3.1] EV_BR1  ||
      && (res_cfg.strict_thermal_trap != OMNI_CAP_ENV_ZERO_U8)) {                                                    // | || [B.3.1] EV_BR2  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.1] EV_RBR  ||
  }                                                                                                                  // | || [B.3.1] EV_EBR  ||
  if ((cfg_st == OMNI_CAP_ENVELOPE_ROLLBACK) || (out_env == OMNI_NULL)) {                                            // | || [B.3.1] EV_RBK  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.1] EV_RRB  ||
  }                                                                                                                  // | || [B.3.1] EV_ERB  ||
  chosen_tier = (headroom_pct < res_cfg.thermal_floor_pct)                                                           // | || [B.3.1] EV_CT1  ||
      ? (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN : raw_tier;                                                               // | || [B.3.1] EV_CT2  ||
  out_st = ((headroom_pct < res_cfg.thermal_floor_pct) || (chosen_tier < res_cfg.default_tier))                      // | || [B.3.1] EV_OS1  ||
      ? omni_cap_envelope_t4_meet(cfg_st, OMNI_CAP_ENVELOPE_AWAIT) : cfg_st;                                         // | || [B.3.1] EV_OS2  ||
  out_env->tier_code = chosen_tier;                                                                                  // | || [B.3.1] EV_W1   ||
  out_env->thermal_headroom_pct = headroom_pct;                                                                      // | || [B.3.1] EV_W2   ||
  out_env->thermal_floor_pct = res_cfg.thermal_floor_pct;                                                            // | || [B.3.1] EV_W3   ||
  out_env->simd_max_bytes = omni_cap_envelope_simd_max_for_tier(chosen_tier);                                        // | || [B.3.1] EV_W4   ||
  out_env->ram_reserve_mib = omni_cap_envelope_ram_reserve_for_cfg(&res_cfg);                                        // | || [B.3.1] EV_W5   ||
  out_env->vram_reserve_mib = omni_cap_envelope_vram_reserve_for_cfg(&res_cfg);                                      // | || [B.3.1] EV_W6   ||
  return out_st;                                                                                                   // ==| || [B.3.1] EV_RET  ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
// || | ---[ B.3.2: 48-Bit Mask SIMD Shedding, 24B CapSet Thermal Clamping & Protocol Status ]------------------------  | || [B.3.2] SHED_OP ||
/** @brief Shed 48-bit capability lanes above simd_max_bytes (64/32/16/8; 0 on fault/dirty/OOB). */                  // | || [B.3.2] DOC_SH4 ||
OMNI_NODISCARD static inline uint64_t omni_cap_envelope_shed_mask48(                                                 // | || [B.3.2] FN_SH41 ||
    uint64_t mask48, uint8_t simd_max_bytes                                                                          // | || [B.3.2] FN_SH42 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_SH43 ||
  if (!omni_cap_mask48_is_clean(mask48) || (simd_max_bytes == OMNI_CAP_ENV_ZERO_U8)) {                               // | || [B.3.2] SH4_ZRO ||
    return OMNI_CAP_ENV_ZERO_U64;                                                                                    // | || [B.3.2] SH4_R0  ||
  }                                                                                                                  // | || [B.3.2] SH4_EZR ||
  if (simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_512_BYTES) {                                                          // | || [B.3.2] SH4_64  ||
    return mask48;                                                                                                   // | || [B.3.2] SH4_R64 ||
  }                                                                                                                  // | || [B.3.2] SH4_E64 ||
  if (simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_256_BYTES) {                                                          // | || [B.3.2] SH4_32  ||
    return mask48 & (~OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64);                                                           // | || [B.3.2] SH4_R32 ||
  }                                                                                                                  // | || [B.3.2] SH4_E32 ||
  if (simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_128_BYTES) {                                                          // | || [B.3.2] SH4_16  ||
    return mask48 & (~OMNI_CAP_ENV_SHED_ABOVE_16B_MASK64);                                                           // | || [B.3.2] SH4_R16 ||
  }                                                                                                                  // | || [B.3.2] SH4_E16 ||
  if (simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES) {                                                       // | || [B.3.2] SH4_08  ||
    return mask48 & (~OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64);                                                           // | || [B.3.2] SH4_R08 ||
  }                                                                                                                  // | || [B.3.2] SH4_E08 ||
  return OMNI_CAP_ENV_ZERO_U64;                                                                                    // ==| || [B.3.2] SH4_RET ||
}                                                                                                                    // | || [B.3.2] END_SH4 ||
/** @brief Validate-Before-Write 24B CapSet thermal shedding preserving compiled/probed truth. */                    // | || [B.3.2] DOC_SHS ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_shed_cap_set(                       // | || [B.3.2] FN_SHS1 ||
    const omnicode_cap_set_t *in_set,                                                                                // | || [B.3.2] FN_SHS2 ||
    const omnicode_cap_envelope_t *env,                                                                              // | || [B.3.2] FN_SHS3 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.3.2] FN_SHS4 ||
    omnicode_cap_set_t *OMNI_RESTRICT out_set                                                                        // | || [B.3.2] FN_SHS5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_SHS6 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [B.3.2] SS_CFG  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [B.3.2] SS_SRC  ||
  const enum omnicode_cap_envelope_status cfg_st =                                                                   // | || [B.3.2] SS_RS1  ||
      omni_cap_envelope_resolve_cfg(cfg, &res_cfg, &res_src);                                                        // | || [B.3.2] SS_RS2  ||
  uint64_t shed_eff;                                                                                                 // | || [B.3.2] SS_EFF  ||
  if (cfg_st == OMNI_CAP_ENVELOPE_HALT) {                                                                            // | || [B.3.2] SS_HLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.2] SS_RHL  ||
  }                                                                                                                  // | || [B.3.2] SS_EHL  ||
  if ((env != OMNI_NULL) && (env->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                             // | || [B.3.2] SS_EF1  ||
      && omni_cap_envelope_is_coherent(env)) {                                                                       // | || [B.3.2] SS_EF2  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.2] SS_RFL  ||
  }                                                                                                                  // | || [B.3.2] SS_EEF  ||
  if ((cfg_st == OMNI_CAP_ENVELOPE_ROLLBACK) || (out_set == OMNI_NULL)                                               // | || [B.3.2] SS_RB1  ||
      || !omni_cap_set_is_coherent(in_set) || !omni_cap_envelope_is_coherent(env)) {                                 // | || [B.3.2] SS_RB2  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.2] SS_RRB  ||
  }                                                                                                                  // | || [B.3.2] SS_ERB  ||
  shed_eff = omni_cap_envelope_shed_mask48(in_set->effective_mask48, env->simd_max_bytes);                           // | || [B.3.2] SS_SHD  ||
  out_set->compiled_mask48 = in_set->compiled_mask48;                                                                // | || [B.3.2] SS_W1   ||
  out_set->probed_mask48 = in_set->probed_mask48;                                                                    // | || [B.3.2] SS_W2   ||
  out_set->effective_mask48 = shed_eff;                                                                              // | || [B.3.2] SS_W3   ||
  if (env->tier_code < res_cfg.default_tier) {                                                                       // | || [B.3.2] SS_DWN  ||
    return omni_cap_envelope_t4_meet(cfg_st, OMNI_CAP_ENVELOPE_AWAIT);                                               // | || [B.3.2] SS_RAW  ||
  }                                                                                                                  // | || [B.3.2] SS_EDW  ||
  return cfg_st;                                                                                                   // ==| || [B.3.2] SS_RET  ||
}                                                                                                                    // | || [B.3.2] END_SHS ||
/** @brief Populate stack 104B operating envelope table from O.3 fallback rails (0:AWAIT). */                        // | || [B.3.2] DOC_ETF ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [B.3.2] RET_ETF ||
omni_cap_envelope_table_fallback(                                                                                    // | || [B.3.2] FN_ETF1 ||
    omnicode_cap_envelope_table_t *OMNI_RESTRICT out_tbl,                                                            // | || [B.3.2] FN_ETF2 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src                                                            // | || [B.3.2] FN_ETF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_ETF4 ||
  const uint8_t tiers[OMNI_CAP_ENVELOPE_COUNT] = {                                                                   // | || [B.3.2] ETF_TA1 ||
      (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN,                                                                            // | || [B.3.2] ETF_TA2 ||
      (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL,                                                                          // | || [B.3.2] ETF_TA3 ||
      (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX,                                                                         // | || [B.3.2] ETF_TA4 ||
      (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL};                                                                     // | || [B.3.2] ETF_TA5 ||
  uint8_t idx;                                                                                                       // | || [B.3.2] ETF_IX  ||
  if (out_tbl == OMNI_NULL) {                                                                                        // | || [B.3.2] ETF_NUL ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.2] ETF_RRB ||
  }                                                                                                                  // | || [B.3.2] ETF_ENL ||
  omni_memzero_fixed((void *)out_tbl, sizeof(omnicode_cap_envelope_table_t));                                        // | || [B.3.2] ETF_ZRO ||
  out_tbl->interface_rev = (uint32_t)OMNI_CAP_ENVELOPE_INTERFACE_REV;                                                // | || [B.3.2] ETF_REV ||
  out_tbl->row_count = (uint8_t)OMNI_CAP_ENVELOPE_COUNT;                                                             // | || [B.3.2] ETF_CNT ||
  out_tbl->source = (uint8_t)OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                                         // | || [B.3.2] ETF_SRC ||
  for (idx = OMNI_CAP_ENV_ZERO_U8; idx < (uint8_t)OMNI_CAP_ENVELOPE_COUNT; ++idx) {                                  // | || [B.3.2] ETF_LP  ||
    const size_t ri = omni_index_nospec((size_t)idx, (size_t)OMNI_CAP_ENVELOPE_COUNT);                               // | || [B.3.2] ETF_RI  ||
    const uint8_t tc = tiers[ri];                                                                                    // | || [B.3.2] ETF_TC  ||
    out_tbl->rows[ri].shed_mask64 = omni_cap_envelope_shed_mask_for_tier(tc);                                        // | || [B.3.2] ETF_SH  ||
    out_tbl->rows[ri].audio_hz = omni_cap_envelope_audio_hz_for_tier(tc);                                            // | || [B.3.2] ETF_AD  ||
    out_tbl->rows[ri].clock_hz = omni_cap_envelope_clock_hz_for_tier(tc);                                            // | || [B.3.2] ETF_CK  ||
    out_tbl->rows[ri].tier_code = tc;                                                                                // | || [B.3.2] ETF_TD  ||
    out_tbl->rows[ri].thermal_floor_pct = omni_cap_envelope_floor_pct_for_tier(tc);                                  // | || [B.3.2] ETF_FL  ||
    out_tbl->rows[ri].simd_max_bytes = omni_cap_envelope_simd_max_for_tier(tc);                                      // | || [B.3.2] ETF_SM  ||
    out_tbl->rows[ri].cacheline_bytes = omni_cap_envelope_cacheline_for_tier(tc);                                    // | || [B.3.2] ETF_CL  ||
  }                                                                                                                  // | || [B.3.2] ETF_ELP ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.2] ETF_OS1 ||
    *out_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                                                       // | || [B.3.2] ETF_OS2 ||
  }                                                                                                                  // | || [B.3.2] ETF_OSE ||
  return OMNI_CAP_ENVELOPE_AWAIT;                                                                                  // ==| || [B.3.2] ETF_RET ||
}                                                                                                                    // | || [B.3.2] END_ETF ||
/** @brief Return true iff hydrated 104B operating envelope table matches O.3 4-tier invariants. */                  // | || [B.3.2] DOC_ETV ||
OMNI_NODISCARD static inline bool omni_cap_envelope_table_is_valid(                                                  // | || [B.3.2] FN_ETV1 ||
    const omnicode_cap_envelope_table_t *tbl                                                                         // | || [B.3.2] FN_ETV2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_ETV3 ||
  const uint8_t tiers[OMNI_CAP_ENVELOPE_COUNT] = {                                                                   // | || [B.3.2] ETV_TA1 ||
      (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN,                                                                            // | || [B.3.2] ETV_TA2 ||
      (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL,                                                                          // | || [B.3.2] ETV_TA3 ||
      (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX,                                                                         // | || [B.3.2] ETV_TA4 ||
      (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL};                                                                     // | || [B.3.2] ETV_TA5 ||
  uint8_t idx;                                                                                                       // | || [B.3.2] ETV_IX  ||
  if ((tbl == OMNI_NULL) || (tbl->interface_rev != (uint32_t)OMNI_CAP_ENVELOPE_INTERFACE_REV)                        // | || [B.3.2] ETV_H1  ||
      || (tbl->row_count != (uint8_t)OMNI_CAP_ENVELOPE_COUNT)                                                        // | || [B.3.2] ETV_H2  ||
      || !omni_cap_envelope_source_is_valid((omnicode_cap_envelope_source_t)tbl->source)                             // | || [B.3.2] ETV_H3  ||
      || !omni_ct_is_zero(tbl->reserved_pad, sizeof(tbl->reserved_pad))) {                                           // | || [B.3.2] ETV_H4A ||
    return false;                                                                                                    // | || [B.3.2] ETV_RF1 ||
  }                                                                                                                  // | || [B.3.2] ETV_EH  ||
  for (idx = OMNI_CAP_ENV_ZERO_U8; idx < (uint8_t)OMNI_CAP_ENVELOPE_COUNT; ++idx) {                                  // | || [B.3.2] ETV_LP  ||
    const size_t ri = omni_index_nospec((size_t)idx, (size_t)OMNI_CAP_ENVELOPE_COUNT);                               // | || [B.3.2] ETV_RI  ||
    const omnicode_cap_envelope_row_t *rw = &tbl->rows[ri];                                                          // | || [B.3.2] ETV_RW  ||
    const uint8_t tc = tiers[ri];                                                                                    // | || [B.3.2] ETV_TC  ||
    if ((rw->tier_code != tc)                                                                                        // | || [B.3.2] ETV_C1  ||
        || (rw->thermal_floor_pct != omni_cap_envelope_floor_pct_for_tier(tc))                                       // | || [B.3.2] ETV_C2  ||
        || (rw->simd_max_bytes != omni_cap_envelope_simd_max_for_tier(tc))                                           // | || [B.3.2] ETV_C3  ||
        || (rw->clock_hz != omni_cap_envelope_clock_hz_for_tier(tc))                                                 // | || [B.3.2] ETV_C4  ||
        || (rw->audio_hz != omni_cap_envelope_audio_hz_for_tier(tc))                                                 // | || [B.3.2] ETV_C5  ||
        || (rw->cacheline_bytes != omni_cap_envelope_cacheline_for_tier(tc))                                         // | || [B.3.2] ETV_C6  ||
        || (rw->shed_mask64 != omni_cap_envelope_shed_mask_for_tier(tc))                                             // | || [B.3.2] ETV_C7  ||
        || !omni_ct_is_zero(rw->reserved_pad, sizeof(rw->reserved_pad))) {                                           // | || [B.3.2] ETV_C8  ||
      return false;                                                                                                  // | || [B.3.2] ETV_RF2 ||
    }                                                                                                                // | || [B.3.2] ETV_EC  ||
  }                                                                                                                  // | || [B.3.2] ETV_ELP ||
  return true;                                                                                                     // ==| || [B.3.2] ETV_RET ||
}                                                                                                                    // | || [B.3.2] END_ETV ||
/** @brief Canonical LE FNV-1a-64 attestation over a validated 104B operating envelope table. */                     // | || [B.3.2] DOC_EFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_envelope_table_fnv1a64(                                               // | || [B.3.2] FN_EFN1 ||
    const omnicode_cap_envelope_table_t *tbl                                                                         // | || [B.3.2] FN_EFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_EFN3 ||
  uint64_t h;                                                                                                        // | || [B.3.2] EFN_H   ||
  uint8_t idx;                                                                                                       // | || [B.3.2] EFN_IX  ||
  if (!omni_cap_envelope_table_is_valid(tbl)) { return OMNI_CAP_ENV_ZERO_U64; }                                      // | || [B.3.2] EFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.3.2] EFN_INI ||
  h = omni_fnv1a64_u32_le(h, tbl->interface_rev);                                                                    // | || [B.3.2] EFN_RV  ||
  h = omni_fnv1a64_u8(h, tbl->row_count);                                                                            // | || [B.3.2] EFN_CNT ||
  h = omni_fnv1a64_u8(h, tbl->source);                                                                               // | || [B.3.2] EFN_SRC ||
  for (idx = OMNI_CAP_ENV_ZERO_U8; idx < (uint8_t)OMNI_CAP_ENVELOPE_COUNT; ++idx) {                                  // | || [B.3.2] EFN_LP  ||
    const size_t ri = omni_index_nospec((size_t)idx, (size_t)OMNI_CAP_ENVELOPE_COUNT);                               // | || [B.3.2] EFN_RI  ||
    const omnicode_cap_envelope_row_t *rw = &tbl->rows[ri];                                                          // | || [B.3.2] EFN_RW  ||
    h = omni_fnv1a64_u64_le(h, rw->shed_mask64);                                                                     // | || [B.3.2] EFN_SH  ||
    h = omni_fnv1a64_u32_le(h, rw->audio_hz);                                                                        // | || [B.3.2] EFN_AD  ||
    h = omni_fnv1a64_u16_le(h, rw->clock_hz);                                                                        // | || [B.3.2] EFN_CK  ||
    h = omni_fnv1a64_u8(h, rw->tier_code);                                                                           // | || [B.3.2] EFN_TD  ||
    h = omni_fnv1a64_u8(h, rw->thermal_floor_pct);                                                                   // | || [B.3.2] EFN_FL  ||
    h = omni_fnv1a64_u8(h, rw->simd_max_bytes);                                                                      // | || [B.3.2] EFN_SM  ||
    h = omni_fnv1a64_u8(h, rw->cacheline_bytes);                                                                     // | || [B.3.2] EFN_CL  ||
  }                                                                                                                  // | || [B.3.2] EFN_ELP ||
  return h;                                                                                                        // ==| || [B.3.2] EFN_RET ||
}                                                                                                                    // | || [B.3.2] END_EFN ||
/** @brief Compute canonical LE FNV-1a-64 attestation over a coherent 8B operating envelope POD. */                  // | || [B.3.2] DOC_OFN ||
OMNI_NODISCARD static inline uint64_t omni_cap_envelope_fnv1a64(                                                     // | || [B.3.2] FN_OFN1 ||
    const omnicode_cap_envelope_t *env                                                                               // | || [B.3.2] FN_OFN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_OFN3 ||
  uint64_t h;                                                                                                        // | || [B.3.2] OFN_H   ||
  if ((env == OMNI_NULL) || !omni_cap_envelope_is_coherent(env)) { return OMNI_CAP_ENV_ZERO_U64; }                   // | || [B.3.2] OFN_BAD ||
  h = omni_fnv1a64_init();                                                                                           // | || [B.3.2] OFN_INI ||
  h = omni_fnv1a64_u8(h, env->tier_code);                                                                            // | || [B.3.2] OFN_TR  ||
  h = omni_fnv1a64_u8(h, env->thermal_headroom_pct);                                                                 // | || [B.3.2] OFN_HR  ||
  h = omni_fnv1a64_u8(h, env->thermal_floor_pct);                                                                    // | || [B.3.2] OFN_FL  ||
  h = omni_fnv1a64_u8(h, env->simd_max_bytes);                                                                       // | || [B.3.2] OFN_SM  ||
  h = omni_fnv1a64_u16_le(h, env->ram_reserve_mib);                                                                  // | || [B.3.2] OFN_RM  ||
  h = omni_fnv1a64_u16_le(h, env->vram_reserve_mib);                                                                 // | || [B.3.2] OFN_VM  ||
  return h;                                                                                                        // ==| || [B.3.2] OFN_RET ||
}                                                                                                                    // | || [B.3.2] END_OFN ||
/** @brief Materialize 8B envelope from hydrated 104B table + cfg, joining 2-bit provenance. */                      // | || [B.3.2] DOC_IFT ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [B.3.2] RET_IFT ||
omni_cap_envelope_init_from_table(                                                                                   // | || [B.3.2] FN_IFT1 ||
    const omnicode_cap_envelope_table_t *tbl,                                                                        // | || [B.3.2] FN_IFT2 ||
    uint8_t tier_code,                                                                                               // | || [B.3.2] FN_IFT3 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [B.3.2] FN_IFT4 ||
    omnicode_cap_envelope_source_t cfg_src,                                                                          // | || [B.3.2] FN_IFT5 ||
    omnicode_cap_envelope_t *OMNI_RESTRICT out_env,                                                                  // | || [B.3.2] FN_IFT6 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_combined_src                                                   // | || [B.3.2] FN_IFT7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_IFT8 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [B.3.2] IF_CFG  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [B.3.2] IF_SRC  ||
  const enum omnicode_cap_envelope_status cfg_st =                                                                   // | || [B.3.2] IF_RS1  ||
      omni_cap_envelope_resolve_cfg_from(cfg, cfg_src, &res_cfg, &res_src);                                          // | || [B.3.2] IF_RS2  ||
  uint8_t row_idx;                                                                                                   // | || [B.3.2] IF_IDX  ||
  const omnicode_cap_envelope_row_t *rw;                                                                             // | || [B.3.2] IF_RW   ||
  omnicode_cap_envelope_source_t tbl_src;                                                                            // | || [B.3.2] IF_TSR  ||
  omnicode_cap_envelope_source_t comb_src;                                                                           // | || [B.3.2] IF_CSR  ||
  enum omnicode_cap_envelope_status out_st;                                                                          // | || [B.3.2] IF_OST  ||
  if (cfg_st == OMNI_CAP_ENVELOPE_HALT) {                                                                            // | || [B.3.2] IF_HLT  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.2] IF_RHL  ||
  }                                                                                                                  // | || [B.3.2] IF_EHL  ||
  if ((cfg_st == OMNI_CAP_ENVELOPE_ROLLBACK) || (out_env == OMNI_NULL)                                               // | || [B.3.2] IF_RB1  ||
      || !omni_cap_envelope_table_is_valid(tbl)                                                                      // | || [B.3.2] IF_RB2  ||
      || !omni_cap_envelope_tier_is_valid(tier_code)) {                                                              // | || [B.3.2] IF_RB3  ||
    return OMNI_CAP_ENVELOPE_ROLLBACK;                                                                               // | || [B.3.2] IF_RRB  ||
  }                                                                                                                  // | || [B.3.2] IF_ERB  ||
  row_idx = (tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                                  // | || [B.3.2] IF_IX1  ||
      ? (uint8_t)(OMNI_CAP_ENVELOPE_COUNT - OMNI_CAP_ENV_ONE_U8) : tier_code;                                        // | || [B.3.2] IF_IX2  ||
  rw = &tbl->rows[omni_index_nospec((size_t)row_idx, (size_t)OMNI_CAP_ENVELOPE_COUNT)];                              // | || [B.3.2] IF_GRW  ||
  tbl_src = (omnicode_cap_envelope_source_t)tbl->source;                                                             // | || [B.3.2] IF_GTS  ||
  comb_src = (omnicode_cap_envelope_source_t)((unsigned)tbl_src | (unsigned)res_src);                                // | || [B.3.2] IF_OR   ||
  out_env->tier_code = rw->tier_code;                                                                                // | || [B.3.2] IF_W1   ||
  out_env->thermal_headroom_pct =                                                                                    // | || [B.3.2] IF_W2A  ||
      (rw->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                                    // | || [B.3.2] IF_W2B  ||
          ? OMNI_CAP_ENV_ZERO_U8 : rw->thermal_floor_pct;                                                            // | || [B.3.2] IF_W2C  ||
  out_env->thermal_floor_pct = rw->thermal_floor_pct;                                                                // | || [B.3.2] IF_W3   ||
  out_env->simd_max_bytes = rw->simd_max_bytes;                                                                      // | || [B.3.2] IF_W4   ||
  out_env->ram_reserve_mib = omni_cap_envelope_ram_reserve_for_cfg(&res_cfg);                                        // | || [B.3.2] IF_W5   ||
  out_env->vram_reserve_mib = omni_cap_envelope_vram_reserve_for_cfg(&res_cfg);                                      // | || [B.3.2] IF_W6   ||
  if (out_combined_src != OMNI_NULL) {                                                                               // | || [B.3.2] IF_WS1  ||
    *out_combined_src = comb_src;                                                                                    // | || [B.3.2] IF_WS2  ||
  }                                                                                                                  // | || [B.3.2] IF_WSE  ||
  if (rw->tier_code == (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL) {                                                   // | || [B.3.2] IF_FL1  ||
    return OMNI_CAP_ENVELOPE_HALT;                                                                                   // | || [B.3.2] IF_FL2  ||
  }                                                                                                                  // | || [B.3.2] IF_EFL  ||
  out_st = cfg_st;                                                                                                   // | || [B.3.2] IF_ST0  ||
  if (omni_cap_envelope_source_is_fallback(tbl_src)                                                                  // | || [B.3.2] IF_AW1  ||
      || omni_cap_envelope_source_has_config(comb_src)                                                               // | || [B.3.2] IF_AW2  ||
      || (rw->tier_code < res_cfg.default_tier)) {                                                                   // | || [B.3.2] IF_AW3  ||
    out_st = omni_cap_envelope_t4_meet(out_st, OMNI_CAP_ENVELOPE_AWAIT);                                             // | || [B.3.2] IF_AWR  ||
  }                                                                                                                  // | || [B.3.2] IF_EAW  ||
  return out_st;                                                                                                   // ==| || [B.3.2] IF_RET  ||
}                                                                                                                    // | || [B.3.2] END_IFT ||
/** @brief Evaluate non-mutating Leaf 1 protocol status for caller or default 12B policy card. */                    // | || [B.3.2] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [B.3.2] RET_PST ||
omni_cap_envelope_protocol_status(const omnicode_cap_envelope_cfg_t *probe_cfg) OMNI_NOEXCEPT {                      // | || [B.3.2] FN_PST  ||
  omnicode_cap_envelope_cfg_t resolved = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                              // | || [B.3.2] PST_CFG ||
  omnicode_cap_envelope_source_t src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                               // | || [B.3.2] PST_SRC ||
  return omni_cap_envelope_resolve_cfg(probe_cfg, &resolved, &src);                                                // ==| || [B.3.2] PST_RET ||
}                                                                                                                    // | || [B.3.2] END_PST ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns heat headroom readings into safe speed gears, guards protected RAM and display   : || [B.4] HUMAN     ||
// ||   :   VRAM reserves against accidental underflow, and trims heavy SIMD bursts calmly before hardware overheats.   : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Operational Floor 4A Leaf 1 unifying 4-tier elasticity profiles,        : || [B.4] ENGINE    ||
// ||   :   Zero-Brick reserves, Null-Sink-Dominant 12B policy gating, 0xFD/0xF9 DAR mapping & 24B CapSet SIMD shedding.: || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Operating Envelope 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Floor 4A Leaf 1 freestanding 4x4 state-machine bench (4 tiers, reserves, SIMD shedding).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass() over Leaf 0 & 0/1/2A. | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Non-destructive fault inversion, reserves, thermal breach & CapSet shed.   | || [A.0] STEP_2    ||
// || | - [A.3]    [TRIAD]    Live Gate    : 1 OMNI_TRIPWIRE + 1x triad_gate_core_ + cfg & headroom_pct triad gates.    | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : edge_probe() over 4 tiers, clock/audio/CL/shed & DAR (0x0408..0x040E).     | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Pure macro_from_ground(), live O(frontier) macro_clarity & audit_verdict.  | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & 22-key @audit_contract (domain=capabilities, asserts=11).  | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & O(1) Upstream Gate) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, 0x02/0x03 baton, 4 tiers, reserves, elasticity, shedding masks & 8B/12B/20B POD sizes.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops tier drift, reserve skew, shedding overlap, POD padding, or upstream divergence at compile.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass(allow_injected_proceed).             | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 pins & Leaf 0 ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.          | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time ABI Calipers & O(1) Section 1 Always-Pass Evaluator ]----------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (OMNI_CAP_ENVELOPE_INTERFACE_REV == OMNI_U_CONST(5))                                                             // | || [A.1.1] SA1_C1  ||
        && (OMNI_CAPABILITIES_INTERFACE_REV == OMNI_U_CONST(5))                                                      // | || [A.1.1] SA1_C2  ||
        && (OMNI_CAP_ENVELOPE_BATON_BIT == OMNI_U_CONST(0x02))                                                       // | || [A.1.1] SA1_C3  ||
        && (OMNI_CAP_ENVELOPE_BATON_MASK == OMNI_U_CONST(0x03))                                                      // | || [A.1.1] SA1_C4  ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_CAP_ENVELOPE_UPSTREAM_PRELUDE_MASK)                                     // | || [A.1.1] SA1_C5  ||
        && (OMNI_CELLS_BATON_BIT == OMNI_CAP_ENVELOPE_UPSTREAM_CELLS_BIT)                                            // | || [A.1.1] SA1_C6  ||
        && (OMNI_CODES_BATON_BIT == OMNI_CAP_ENVELOPE_UPSTREAM_CODES_BIT)                                            // | || [A.1.1] SA1_C7  ||
        && (OMNI_CAP_TYPES_BATON_MASK == OMNI_CAP_ENVELOPE_UPSTREAM_TYPES_MASK),                                     // | || [A.1.1] SA1_C8  ||
    cap_envelope_rev5_baton_upstream_pin,                                                                            // | || [A.1.1] SA1_NM  ||
    "Leaf 1 locks Rev 5, baton 0x02->0x03, prelude 0xFF, cells 0x04, codes 0x01 and types 0x01");                    // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (OMNI_CAP_ENVELOPE_MODE_ALL == OMNI_U_CONST(0x0F))                                                               // | || [A.1.1] SA2_C1  ||
        && (OMNI_CAP_ENVELOPE_MODE_THERMAL_LOCK == OMNI_U_CONST(0x08))                                               // | || [A.1.1] SA2_C2  ||
        && ((OMNI_CAP_ENVELOPE_DEF_MODE_MASK & OMNI_CAP_ENVELOPE_MODE_THERMAL_LOCK)                                  // | || [A.1.1] SA2_C3A ||
            != OMNI_U_CONST(0))                                                                                      // | || [A.1.1] SA2_C3B ||
        && (OMNI_CAP_ENVELOPE_MODE_COUNT == OMNI_U_CONST(4))                                                         // | || [A.1.1] SA2_C4  ||
        && (OMNI_CAP_ENVELOPE_COUNT == OMNI_U_CONST(4))                                                              // | || [A.1.1] SA2_C5  ||
        && (OMNI_CAP_ENVELOPE_LEAF_BIT == OMNI_U_CONST(0x02))                                                        // | || [A.1.1] SA2_C6  ||
        && (OMNI_CAP_ENVELOPE_CUMULATIVE_MASK == OMNI_U_CONST(0x03)),                                                // | || [A.1.1] SA2_C7  ||
    cap_envelope_mode_thermal_lock_pin,                                                                              // | || [A.1.1] SA2_NM  ||
    "Leaf 1 mode mask must keep 4 lanes with mandatory 0x08 THERMAL_LOCK armed and 4 envelopes");                    // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    (OMNI_CAP_ENV_SURVIVAL_MIN == OMNI_TIER_MIN)                                                                     // | || [A.1.1] SA3_C1  ||
        && (OMNI_CAP_ENV_BALANCED_IDEAL == OMNI_TIER_IDEAL)                                                          // | || [A.1.1] SA3_C2  ||
        && (OMNI_CAP_ENV_WORKSTATION_MAX == OMNI_TIER_MAX)                                                           // | || [A.1.1] SA3_C3  ||
        && (OMNI_CAP_ENV_THERMAL_FAULT_NULL == OMNI_TIER_NULL)                                                       // | || [A.1.1] SA3_C4  ||
        && ((int)OMNI_CAP_TIER_SURVIVAL_MIN == 0)                                                                    // | || [A.1.1] SA3_C5  ||
        && ((int)OMNI_CAP_TIER_BALANCED_IDEAL == 1)                                                                  // | || [A.1.1] SA3_C6  ||
        && ((int)OMNI_CAP_TIER_WORKSTATION_MAX == 2)                                                                 // | || [A.1.1] SA3_C7  ||
        && ((int)OMNI_CAP_TIER_THERMAL_FAULT_NULL == 255),                                                           // | || [A.1.1] SA3_C8  ||
    cap_envelope_cells_tier_parity_pin,                                                                              // | || [A.1.1] SA3_NM  ||
    "All 4 operating envelope tier codes must stay locked 1:1 with chassis/cells.h OMNI_TIER_*");                    // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    (OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT == OMNI_U_CONST(5))                                                          // | || [A.1.1] SA4_C1  ||
        && (OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT == OMNI_U_CONST(15))                                                // | || [A.1.1] SA4_C2  ||
        && (OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT == OMNI_U_CONST(30))                                                  // | || [A.1.1] SA4_C3  ||
        && (OMNI_CAP_ENV_THERMAL_FLOOR_CLAMP_HI_PCT == OMNI_U_CONST(80))                                             // | || [A.1.1] SA4_C4  ||
        && (OMNI_CAP_ENV_THERMAL_PCT_CEILING == OMNI_U_CONST(100))                                                   // | || [A.1.1] SA4_C5  ||
        && (OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB == OMNI_U_CONST(64))                                                 // | || [A.1.1] SA4_C6  ||
        && (OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB == OMNI_U_CONST(3072))                                              // | || [A.1.1] SA4_C7  ||
        && (OMNI_CAP_ENV_RAM_RESERVE_MAX_MIB == OMNI_U_CONST(16384))                                                 // | || [A.1.1] SA4_C8  ||
        && (OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB == OMNI_U_CONST(350))                                                // | || [A.1.1] SA4_C9  ||
        && (OMNI_CAP_ENV_VRAM_RESERVE_MAX_MIB == OMNI_U_CONST(4096)),                                                // | || [A.1.1] SA4_CA  ||
    cap_envelope_thermal_reserve_bounds_pin,                                                                         // | || [A.1.1] SA4_NM  ||
    "Thermal floors (5/15/30/80/100) and Zero-Brick RAM/VRAM bounds must match capabilities.toml");                  // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    (OMNI_CAP_ENV_CLOCK_MIN_HZ == OMNI_U_CONST(1))                                                                   // | || [A.1.1] SA5_C1  ||
        && (OMNI_CAP_ENV_CLOCK_IDEAL_HZ == OMNI_U_CONST(60))                                                         // | || [A.1.1] SA5_C2  ||
        && (OMNI_CAP_ENV_CLOCK_MAX_HZ == OMNI_U_CONST(240))                                                          // | || [A.1.1] SA5_C3  ||
        && (OMNI_CAP_ENV_AUDIO_MIN_HZ == OMNI_U_CONST(9600))                                                         // | || [A.1.1] SA5_C4  ||
        && (OMNI_CAP_ENV_AUDIO_IDEAL_HZ == OMNI_U_CONST(48000))                                                      // | || [A.1.1] SA5_C5  ||
        && (OMNI_CAP_ENV_AUDIO_MAX_HZ == OMNI_U_CONST(192000))                                                       // | || [A.1.1] SA5_C6  ||
        && (OMNI_CACHELINE_BYTES_MIN == OMNI_U_CONST(32))                                                            // | || [A.1.1] SA5_C7  ||
        && (OMNI_CACHELINE_BYTES == OMNI_U_CONST(64))                                                                // | || [A.1.1] SA5_C8  ||
        && (OMNI_CACHELINE_BYTES_MAX == OMNI_U_CONST(128)),                                                          // | || [A.1.1] SA5_C9  ||
    cap_envelope_elasticity_profile_pin,                                                                             // | || [A.1.1] SA5_NM  ||
    "Elasticity clocks (1/60/240), audio (9600/48000/192000) and CL (32/64/128) must hold");                         // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    (OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64                                                                              // | || [A.1.1] SA6_C1A ||
     == (OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_512)                                                                 // | || [A.1.1] SA6_C1B ||
         | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_SCALABLE)                                                          // | || [A.1.1] SA6_C1C ||
         | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_VAES_WIDE)))                                                     // | || [A.1.1] SA6_C1D ||
        && (OMNI_CAP_ENV_SHED_ABOVE_16B_MASK64                                                                       // | || [A.1.1] SA6_C2A ||
            == (OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64 | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_256)))                   // | || [A.1.1] SA6_C2B ||
        && (OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64                                                                       // | || [A.1.1] SA6_C3A ||
            == (OMNI_CAP_DOM0_MASK64 | OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_VAES_WIDE)))                         // | || [A.1.1] SA6_C3B ||
        && ((OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64 & OMNI_CAP_RESERVED_MASK16) == (uint64_t)0U)                         // | || [A.1.1] SA6_C4  ||
        && ((OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64 & OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_CRYPTO_AES))                     // | || [A.1.1] SA6_C5A ||
            == (uint64_t)0U)                                                                                         // | || [A.1.1] SA6_C5B ||
        && ((OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64 & OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SEC_WX_NX_PAGE))                 // | || [A.1.1] SA6_C6A ||
            == (uint64_t)0U),                                                                                        // | || [A.1.1] SA6_C6B ||
    cap_envelope_shed_masks_subset_pin,                                                                              // | || [A.1.1] SA6_NM  ||
    "Shedding masks must stay clean subsets of VALID_MASK48 preserving scalar AES and W^X bits");                    // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    (sizeof(omnicode_cap_envelope_t) == (size_t)OMNI_CAP_ENVELOPE_BYTES)                                             // | || [A.1.1] SA7_C1  ||
        && (sizeof(omnicode_cap_envelope_row_t) == (size_t)OMNI_CAP_ENVELOPE_ROW_BYTES)                              // | || [A.1.1] SA7_C2  ||
        && (sizeof(omnicode_cap_envelope_table_t) == (size_t)OMNI_CAP_ENVELOPE_TABLE_BYTES),                         // | || [A.1.1] SA7_C3  ||
    cap_envelope_pod_size_8b_pin,                                                                                    // | || [A.1.1] SA7_NM  ||
    "Envelope (8B), row (24B) and table (104B) PODs must pack with zero implicit padding");                          // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    sizeof(omnicode_cap_envelope_cfg_t) == (size_t)OMNI_CAP_ENVELOPE_CFG_BYTES,                                      // | || [A.1.1] SA8_C1  ||
    cap_envelope_cfg_size_12b_pin,                                                                                   // | || [A.1.1] SA8_NM  ||
    "omnicode_cap_envelope_cfg_t must occupy exactly 12 bytes with zero padding");                                   // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    sizeof(omnicode_cap_envelope_flight_card_t) == (size_t)OMNI_CAP_ENVELOPE_FLIGHT_CARD_BYTES,                      // | || [A.1.1] SA9_C1  ||
    cap_envelope_flight_card_size_20b_pin,                                                                           // | || [A.1.1] SA9_NM  ||
    "omnicode_cap_envelope_flight_card_t must occupy exactly 20 bytes with zero padding");                           // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    ((int)OMNI_CAP_ENVELOPE_HALT < (int)OMNI_CAP_ENVELOPE_ROLLBACK)                                                  // | || [A.1.1] SA10_C1 ||
        && ((int)OMNI_CAP_ENVELOPE_ROLLBACK < (int)OMNI_CAP_ENVELOPE_AWAIT)                                          // | || [A.1.1] SA10_C2 ||
        && ((int)OMNI_CAP_ENVELOPE_AWAIT < (int)OMNI_CAP_ENVELOPE_PROCEED)                                           // | || [A.1.1] SA10_C3 ||
        && ((int)OMNI_CAP_ENVELOPE_CPI_TRIP < (int)OMNI_CAP_ENVELOPE_CPI_THROW)                                      // | || [A.1.1] SA10_C4 ||
        && ((int)OMNI_CAP_ENVELOPE_CPI_THROW < (int)OMNI_CAP_ENVELOPE_CPI_CATCH)                                     // | || [A.1.1] SA10_C5 ||
        && ((int)OMNI_CAP_ENVELOPE_CPI_CATCH < (int)OMNI_CAP_ENVELOPE_CPI_CLEAR)                                     // | || [A.1.1] SA10_C6 ||
        && ((int)OMNI_CAP_ENVELOPE_SRC_FALLBACK == 0)                                                                // | || [A.1.1] SA10_C7 ||
        && ((int)OMNI_CAP_ENVELOPE_SRC_CONFIG == 1)                                                                  // | || [A.1.1] SA10_C8 ||
        && ((int)OMNI_CAP_ENVELOPE_SRC_DATA == 2)                                                                    // | || [A.1.1] SA10_C9 ||
        && ((int)OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA == 3)                                                             // | || [A.1.1] SA10_C0 ||
        && ((((unsigned)OMNI_CAP_ENVELOPE_SRC_CONFIG | (unsigned)OMNI_CAP_ENVELOPE_SRC_DATA)                         // | || [A.1.1] SA10_M1 ||
             == (unsigned)OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA))                                                        // | || [A.1.1] SA10_M2 ||
        && (OMNI_TRAP_THERMAL_POWER == OMNI_U_CONST(0xFD))                                                           // | || [A.1.1] SA10_CA ||
        && (OMNI_TRAP_BOUNDS == OMNI_U_CONST(0xF9)),                                                                 // | || [A.1.1] SA10_CB ||
    cap_envelope_twin_rail_lattice_pin,                                                                              // | || [A.1.1] SA10_NM ||
    "Twin-Rail -SI/CPI- lattices, provenance tags and Tryte5 0xFD/0xF9 traps must stay monotone");                   // | || [A.1.1] SA10_MS ||
/** @brief O(1) Section 1 Always-Pass geometry, upstream seal & injected-config posture check. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.1.1] RET_S1  ||
omni_cap_envelope_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                      // | || [A.1.1] FN_S1   ||
  const omnicode_cap_envelope_cfg_t def_c = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                           // | || [A.1.1] S1_DEF  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_PRELUDE_MASK)                   // | || [A.1.1] S1_UP2  ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.1.1] S1_UP3  ||
      && ((uint32_t)OMNI_CELLS_BATON_BIT == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_CELLS_BIT)                          // | || [A.1.1] S1_UP4  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_UP5  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_CODES_BIT)                          // | || [A.1.1] S1_UP6  ||
      && ((uint32_t)OMNI_CAPABILITIES_TYPES_SEALED != 0U)                                                            // | || [A.1.1] S1_UP7  ||
      && ((uint32_t)OMNI_CAP_TYPES_BATON_MASK == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_TYPES_MASK)                    // | || [A.1.1] S1_UP8  ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U);                                                                    // | || [A.1.1] S1_UP9  ||
  const bool pod_ok = (sizeof(omnicode_cap_envelope_t) == (size_t)OMNI_CAP_ENVELOPE_BYTES)                           // | || [A.1.1] S1_PD1  ||
      && (sizeof(omnicode_cap_envelope_cfg_t) == (size_t)OMNI_CAP_ENVELOPE_CFG_BYTES)                                // | || [A.1.1] S1_PD2  ||
      && (sizeof(omnicode_cap_envelope_flight_card_t)                                                                // | || [A.1.1] S1_PD3A ||
          == (size_t)OMNI_CAP_ENVELOPE_FLIGHT_CARD_BYTES);                                                           // | || [A.1.1] S1_PD3B ||
  const enum omnicode_cap_envelope_status v_st = omni_cap_envelope_validate_cfg(&def_c);                             // | || [A.1.1] S1_DOK  ||
  OMNI_TRIPWIRE_GATE(up_ok && pod_ok && (v_st >= OMNI_CAP_ENVELOPE_AWAIT), OMNI_CAP_ENVELOPE_HALT);                  // | || [A.1.1] S1_TRP  ||
  if (!allow_injected_proceed && (OMNI_CAP_ENVELOPE_CFG_INJECTED > 0)) {                                             // | || [A.1.1] S1_INJ  ||
    return OMNI_CAP_ENVELOPE_AWAIT;                                                                                  // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return v_st;                                                                                                     // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Reserves & Shedding Audit) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Inverts void/disarmed THERMAL_LOCK (-2), stale/OOB (-1), narrow/relaxed (0) & checks shed/reserves. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Null-Sink Dominance, canary non-mutation, Zero-Brick budgets & 24B CapSet thermal shedding.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail() strictly 1x & exposes bool omni_cap_envelope_self_audit().             | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/relaxed | -1:ROLLBACK skew | NULL:HALT thermal breach.   | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Fault-Inversion Bench & Self-Audit Entrypoint ]------------------------------------ | || [A.2.1] FAULTS  ||
/** @brief Section 2 Never-Fail fault inversion, Zero-Brick reserve & CapSet shedding sweep. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.2.1] RET_S2  ||
omni_cap_envelope_sec2_never_fail(void) OMNI_NOEXCEPT {                                                              // | || [A.2.1] FN_S2   ||
  const omnicode_cap_envelope_cfg_t nom = OMNI_CAP_ENVELOPE_FALLBACK_CFG;                                            // | || [A.2.1] S2_NOM  ||
  const omnicode_cap_types_cfg_t nom_t = OMNI_CAP_TYPES_FALLBACK_CFG;                                                // | || [A.2.1] S2_NMT  ||
  omnicode_cap_envelope_cfg_t void_c = nom;                                                                          // | || [A.2.1] S2_VDC  ||
  omnicode_cap_envelope_cfg_t nolk_c = nom;                                                                          // | || [A.2.1] S2_NLK  ||
  omnicode_cap_envelope_cfg_t stl_c = nom;                                                                           // | || [A.2.1] S2_STL  ||
  omnicode_cap_envelope_cfg_t him_c = nom;                                                                           // | || [A.2.1] S2_HIM  ||
  omnicode_cap_envelope_cfg_t btir_c = nom;                                                                          // | || [A.2.1] S2_BTR  ||
  omnicode_cap_envelope_cfg_t bflo_c = nom;                                                                          // | || [A.2.1] S2_BFL  ||
  omnicode_cap_envelope_cfg_t bfhi_c = nom;                                                                          // | || [A.2.1] S2_BFH  ||
  omnicode_cap_envelope_cfg_t bbl_c = nom;                                                                           // | || [A.2.1] S2_BBL  ||
  omnicode_cap_envelope_cfg_t brm_c = nom;                                                                           // | || [A.2.1] S2_BRM  ||
  omnicode_cap_envelope_cfg_t bvm_c = nom;                                                                           // | || [A.2.1] S2_BVM  ||
  omnicode_cap_envelope_cfg_t nrw_c = nom;                                                                           // | || [A.2.1] S2_NRW  ||
  omnicode_cap_envelope_cfg_t rlx_c = nom;                                                                           // | || [A.2.1] S2_RLX  ||
  omnicode_cap_envelope_cfg_t hdl_c = nom;                                                                           // | || [A.2.1] S2_HDL  ||
  omnicode_cap_envelope_cfg_t sink = nom;                                                                            // | || [A.2.1] S2_SNK  ||
  omnicode_cap_envelope_source_t src = OMNI_CAP_ENVELOPE_SRC_DATA;                                                   // | || [A.2.1] S2_SRC  ||
  const omnicode_cap_envelope_source_t exp_src = (OMNI_CAP_ENVELOPE_CFG_INJECTED > 0)                                // | || [A.2.1] S2_ES1  ||
      ? OMNI_CAP_ENVELOPE_SRC_CONFIG : OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                               // | || [A.2.1] S2_ES2  ||
  omnicode_cap_envelope_t env_a;                                                                                     // | || [A.2.1] S2_EVA  ||
  omnicode_cap_envelope_t env_b;                                                                                     // | || [A.2.1] S2_EVB  ||
  omnicode_cap_envelope_t env_c;                                                                                     // | || [A.2.1] S2_EVC  ||
  omnicode_cap_envelope_t env_flt;                                                                                   // | || [A.2.1] S2_EVF  ||
  omnicode_cap_envelope_t env_cny;                                                                                   // | || [A.2.1] S2_EVK  ||
  omnicode_cap_set_t set_in;                                                                                         // | || [A.2.1] S2_SIN  ||
  omnicode_cap_set_t set_out;                                                                                        // | || [A.2.1] S2_SOT  ||
  omnicode_cap_set_t set_cny;                                                                                        // | || [A.2.1] S2_SCN  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_CFOK ||
  bool snk_ok;                                                                                                       // | || [A.2.1] S2_SKOK ||
  bool env_ok;                                                                                                       // | || [A.2.1] S2_EVOK ||
  bool shd_ok;                                                                                                       // | || [A.2.1] S2_SHOK ||
  void_c.interface_rev = OMNI_CAP_ENVELOPE_VOID_U16;                                                                 // | || [A.2.1] MK_VDC  ||
  nolk_c.mode_mask = OMNI_CAP_ENVELOPE_POISON_NO_LOCK;                                                               // | || [A.2.1] MK_NLK  ||
  stl_c.interface_rev = OMNI_CAP_ENVELOPE_STALE_REV4;                                                                // | || [A.2.1] MK_STL  ||
  him_c.mode_mask = OMNI_CAP_ENVELOPE_POISON_HIGH_MODE;                                                              // | || [A.2.1] MK_HIM  ||
  btir_c.default_tier = OMNI_CAP_ENVELOPE_BAD_TIER;                                                                  // | || [A.2.1] MK_BTR  ||
  bflo_c.thermal_floor_pct = OMNI_CAP_ENVELOPE_BAD_FLOOR_LO;                                                         // | || [A.2.1] MK_BFL  ||
  bfhi_c.thermal_floor_pct = OMNI_CAP_ENVELOPE_BAD_FLOOR_HI;                                                         // | || [A.2.1] MK_BFH  ||
  bbl_c.strict_thermal_trap = OMNI_CAP_ENVELOPE_BAD_BOOL;                                                            // | || [A.2.1] MK_BBL  ||
  brm_c.ram_reserve_mib = OMNI_CAP_ENVELOPE_BAD_RAM_LO;                                                              // | || [A.2.1] MK_BRM  ||
  bvm_c.vram_reserve_mib = OMNI_CAP_ENVELOPE_BAD_VRAM_HI;                                                            // | || [A.2.1] MK_BVM  ||
  nrw_c.mode_mask = OMNI_CAP_ENVELOPE_NARROWED_MODE;                                                                 // | || [A.2.1] MK_NRW  ||
  rlx_c.strict_thermal_trap = OMNI_CAP_ENV_ZERO_U8;                                                                  // | || [A.2.1] MK_RLX  ||
  hdl_c.headless_boot = OMNI_CAP_ENV_ONE_U8;                                                                         // | || [A.2.1] MK_HD1  ||
  hdl_c.display_vram_guard = OMNI_CAP_ENV_ZERO_U8;                                                                   // | || [A.2.1] MK_HD2  ||
  cfg_ok = (omni_cap_envelope_validate_cfg((const omnicode_cap_envelope_cfg_t *)OMNI_NULL)                           // | || [A.2.1] C_NP1   ||
            == OMNI_CAP_ENVELOPE_ROLLBACK)                                                                           // | || [A.2.1] C_NP2   ||
      && (omni_cap_envelope_validate_cfg(&nom) == OMNI_CAP_ENVELOPE_PROCEED)                                         // | || [A.2.1] C_NOM   ||
      && (omni_cap_envelope_validate_cfg(&void_c) == OMNI_CAP_ENVELOPE_HALT)                                         // | || [A.2.1] C_VDC   ||
      && (omni_cap_envelope_validate_cfg(&nolk_c) == OMNI_CAP_ENVELOPE_HALT)                                         // | || [A.2.1] C_NLK   ||
      && (omni_cap_envelope_validate_cfg(&stl_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                      // | || [A.2.1] C_STL   ||
      && (omni_cap_envelope_validate_cfg(&him_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                      // | || [A.2.1] C_HIM   ||
      && (omni_cap_envelope_validate_cfg(&btir_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [A.2.1] C_BTR   ||
      && (omni_cap_envelope_validate_cfg(&bflo_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [A.2.1] C_BFL   ||
      && (omni_cap_envelope_validate_cfg(&bfhi_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [A.2.1] C_BFH   ||
      && (omni_cap_envelope_validate_cfg(&bbl_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                      // | || [A.2.1] C_BBL   ||
      && (omni_cap_envelope_validate_cfg(&brm_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                      // | || [A.2.1] C_BRM   ||
      && (omni_cap_envelope_validate_cfg(&bvm_c) == OMNI_CAP_ENVELOPE_ROLLBACK)                                      // | || [A.2.1] C_BVM   ||
      && (omni_cap_envelope_validate_cfg(&nrw_c) == OMNI_CAP_ENVELOPE_AWAIT)                                         // | || [A.2.1] C_NRW   ||
      && (omni_cap_envelope_validate_cfg(&rlx_c) == OMNI_CAP_ENVELOPE_AWAIT)                                         // | || [A.2.1] C_RLX   ||
      && (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_PROCEED)                                                // | || [A.2.1] C_SF6A  ||
          == (uint8_t)OMNI_SENTINEL_PROCEED)                                                                         // | || [A.2.1] C_SF6B  ||
      && (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_AWAIT) == (uint8_t)OMNI_SENTINEL_AWAIT)                 // | || [A.2.1] C_SF5   ||
      && (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_ROLLBACK) == (uint8_t)OMNI_TRAP_BOUNDS)                 // | || [A.2.1] C_SF9   ||
      && (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_HALT) == (uint8_t)OMNI_SENTINEL_HALT)                   // | || [A.2.1] C_SF3   ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &void_c)                          // | || [A.2.1] C_TS3A  ||
          == (uint8_t)OMNI_SENTINEL_HALT)                                                                            // | || [A.2.1] C_TS3B  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_POISON_PCT, &nom)                               // | || [A.2.1] C_TS9A  ||
          == (uint8_t)OMNI_TRAP_BOUNDS)                                                                              // | || [A.2.1] C_TS9B  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &stl_c)                           // | || [A.2.1] C_TS9C  ||
          == (uint8_t)OMNI_TRAP_BOUNDS)                                                                              // | || [A.2.1] C_TS9D  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT, &nom)                               // | || [A.2.1] C_TSFA  ||
          == (uint8_t)OMNI_SENTINEL_NULL)                                                                            // | || [A.2.1] C_TSFB  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &nom)                             // | || [A.2.1] C_TSSA  ||
          == (uint8_t)OMNI_SENTINEL_HALT)                                                                            // | || [A.2.1] C_TSSB  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &rlx_c)                           // | || [A.2.1] C_TSDA  ||
          == (uint8_t)OMNI_TRAP_THERMAL_POWER)                                                                       // | || [A.2.1] C_TSDB  ||
      && (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &nom)                             // | || [A.2.1] C_TS6A  ||
          == (uint8_t)OMNI_SENTINEL_PROCEED);                                                                        // | || [A.2.1] C_TS6B  ||
  sink.interface_rev = OMNI_CAP_ENVELOPE_CANARY_REV;                                                                 // | || [A.2.1] MK_CNY  ||
  snk_ok = (omni_cap_envelope_resolve_cfg(                                                                           // | || [A.2.1] S_DM1   ||
                &nolk_c, (omnicode_cap_envelope_cfg_t *)OMNI_NULL, &src) == OMNI_CAP_ENVELOPE_HALT)                  // | || [A.2.1] S_DM2   ||
      && (src == OMNI_CAP_ENVELOPE_SRC_DATA)                                                                         // | || [A.2.1] S_DM3   ||
      && (omni_cap_envelope_resolve_cfg(                                                                             // | || [A.2.1] S_NR1   ||
              &nom, (omnicode_cap_envelope_cfg_t *)OMNI_NULL, &src) == OMNI_CAP_ENVELOPE_ROLLBACK)                   // | || [A.2.1] S_NR2   ||
      && (omni_cap_envelope_resolve_cfg(&stl_c, &sink, &src) == OMNI_CAP_ENVELOPE_ROLLBACK)                          // | || [A.2.1] S_RBK   ||
      && (sink.interface_rev == OMNI_CAP_ENVELOPE_CANARY_REV)                                                        // | || [A.2.1] S_CNY   ||
      && (omni_cap_envelope_resolve_cfg(                                                                             // | || [A.2.1] S_FB1   ||
              (const omnicode_cap_envelope_cfg_t *)OMNI_NULL, &sink, &src)                                           // | || [A.2.1] S_FB2A  ||
          == OMNI_CAP_ENVELOPE_AWAIT)                                                                                // | || [A.2.1] S_FB2B  ||
      && (src == exp_src);                                                                                           // | || [A.2.1] S_FB3   ||
  omni_cap_envelope_clear(&env_a);                                                                                   // | || [A.2.1] CL_EA   ||
  omni_cap_envelope_clear(&env_b);                                                                                   // | || [A.2.1] CL_EB   ||
  omni_cap_envelope_clear(&env_c);                                                                                   // | || [A.2.1] CL_EC   ||
  omni_cap_envelope_clear(&env_flt);                                                                                 // | || [A.2.1] CL_EF   ||
  omni_cap_set_clear(&set_in);                                                                                       // | || [A.2.1] CL_SI   ||
  omni_cap_set_clear(&set_out);                                                                                      // | || [A.2.1] CL_SO   ||
  env_cny.tier_code = OMNI_CAP_ENVELOPE_CANARY_U8;                                                                   // | || [A.2.1] EC_CN1  ||
  env_cny.thermal_headroom_pct = OMNI_CAP_ENVELOPE_CANARY_U8;                                                        // | || [A.2.1] EC_CN2  ||
  env_cny.thermal_floor_pct = OMNI_CAP_ENVELOPE_CANARY_U8;                                                           // | || [A.2.1] EC_CN3  ||
  env_cny.simd_max_bytes = OMNI_CAP_ENVELOPE_CANARY_U8;                                                              // | || [A.2.1] EC_CN4  ||
  env_cny.ram_reserve_mib = OMNI_CAP_ENVELOPE_CANARY_REV;                                                            // | || [A.2.1] EC_CN5  ||
  env_cny.vram_reserve_mib = OMNI_CAP_ENVELOPE_CANARY_REV;                                                           // | || [A.2.1] EC_CN6  ||
  env_ok = (omni_cap_envelope_eval_headroom(                                                                         // | || [A.2.1] E_PS1   ||
                OMNI_CAP_ENVELOPE_PROBE_POISON_PCT, &nom, &env_cny) == OMNI_CAP_ENVELOPE_ROLLBACK)                   // | || [A.2.1] E_PS2   ||
      && (env_cny.tier_code == OMNI_CAP_ENVELOPE_CANARY_U8)                                                          // | || [A.2.1] E_PCN   ||
      && (omni_cap_envelope_eval_headroom(                                                                           // | || [A.2.1] E_BR1   ||
              OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT, &nom, (omnicode_cap_envelope_t *)OMNI_NULL)                        // | || [A.2.1] E_BR2   ||
          == OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [A.2.1] E_BR3   ||
      && (omni_cap_envelope_eval_headroom(                                                                           // | || [A.2.1] E_ST1   ||
              OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &nom, &env_cny) == OMNI_CAP_ENVELOPE_HALT)                       // | || [A.2.1] E_ST2   ||
      && (env_cny.ram_reserve_mib == OMNI_CAP_ENVELOPE_CANARY_REV)                                                   // | || [A.2.1] E_SCN   ||
      && (omni_cap_envelope_eval_headroom(                                                                           // | || [A.2.1] E_RL1   ||
              OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &rlx_c, &env_a) == OMNI_CAP_ENVELOPE_AWAIT)                      // | || [A.2.1] E_RL2   ||
      && (env_a.tier_code == (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                                     // | || [A.2.1] E_RL3   ||
      && (env_a.simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                               // | || [A.2.1] E_RL4   ||
      && omni_cap_envelope_is_coherent(&env_a)                                                                       // | || [A.2.1] E_RL5   ||
      && (omni_cap_envelope_eval_headroom(                                                                           // | || [A.2.1] E_BL1   ||
              OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &nom, &env_b) == OMNI_CAP_ENVELOPE_PROCEED)                      // | || [A.2.1] E_BL2   ||
      && (env_b.tier_code == (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                                   // | || [A.2.1] E_BL3   ||
      && (env_b.simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                  // | || [A.2.1] E_BL4   ||
      && (omni_cap_envelope_eval_headroom(                                                                           // | || [A.2.1] E_WK1   ||
              OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT, &nom, &env_c) == OMNI_CAP_ENVELOPE_PROCEED)                   // | || [A.2.1] E_WK2   ||
      && (env_c.tier_code == (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                                  // | || [A.2.1] E_WK3   ||
      && (env_c.simd_max_bytes == (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                                  // | || [A.2.1] E_WK4   ||
      && (omni_cap_envelope_usable_ram_mib(                                                                          // | || [A.2.1] E_RM1   ||
              OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, env_b.ram_reserve_mib)                                           // | || [A.2.1] E_RM2   ||
          == OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM)                                                                // | || [A.2.1] E_RM3   ||
      && (omni_cap_envelope_usable_ram_mib(                                                                          // | || [A.2.1] E_RLW1  ||
              OMNI_CAP_ENVELOPE_PROBE_LOW_RAM_MIB, env_b.ram_reserve_mib) == OMNI_CAP_ENV_ZERO_U32)                  // | || [A.2.1] E_RLW2  ||
      && (omni_cap_envelope_usable_vram_mib(                                                                         // | || [A.2.1] E_VM1   ||
              OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB, env_b.vram_reserve_mib)                                         // | || [A.2.1] E_VM2   ||
          == OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM)                                                               // | || [A.2.1] E_VM3   ||
      && (omni_cap_envelope_ram_reserve_for_cfg(&hdl_c)                                                              // | || [A.2.1] E_HD1   ||
          == (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB)                                                          // | || [A.2.1] E_HD2   ||
      && (omni_cap_envelope_vram_reserve_for_cfg(&hdl_c) == OMNI_CAP_ENV_ZERO_U16)                                   // | || [A.2.1] E_HD3   ||
      && (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL, &nom, &env_flt)                      // | || [A.2.1] E_IF1   ||
          == OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [A.2.1] E_IF2   ||
      && omni_cap_envelope_is_coherent(&env_flt)                                                                     // | || [A.2.1] E_IF3   ||
      && omni_cap_envelope_ct_equal(&env_a, &env_a) && !omni_cap_envelope_ct_equal(&env_a, &env_b)                   // | || [A.2.1] E_CEQ   ||
      && (omni_cap_envelope_fnv1a64(&env_b) != OMNI_CAP_ENV_ZERO_U64)                                                // | || [A.2.1] E_FN1   ||
      && (omni_cap_envelope_fnv1a64(&env_b) != omni_cap_envelope_fnv1a64(&env_c))                                    // | || [A.2.1] E_FN2   ||
      && (omni_cap_envelope_fnv1a64((const omnicode_cap_envelope_t *)OMNI_NULL)                                      // | || [A.2.1] E_FNL1  ||
          == OMNI_CAP_ENV_ZERO_U64)                                                                                  // | || [A.2.1] E_FNL2  ||
      && !omni_cap_envelope_is_coherent((const omnicode_cap_envelope_t *)OMNI_NULL);                                 // | || [A.2.1] E_CNL   ||
  omni_cap_envelope_clear(&env_a);                                                                                   // | || [A.2.1] E_CLR   ||
  set_cny.compiled_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                               // | || [A.2.1] SC_CN1  ||
  set_cny.probed_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                                 // | || [A.2.1] SC_CN2  ||
  set_cny.effective_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                              // | || [A.2.1] SC_CN3  ||
  shd_ok = (env_a.tier_code == OMNI_CAP_ENV_ZERO_U8)                                                                 // | || [A.2.1] SH_CLZ1 ||
      && (env_a.ram_reserve_mib == OMNI_CAP_ENV_ZERO_U16)                                                            // | || [A.2.1] SH_CLZ2 ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_64A  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                      // | || [A.2.1] SH_64B  ||
          == OMNI_CAP_ENVELOPE_PROBE_FULL48)                                                                         // | || [A.2.1] SH_64C  ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_32A  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                      // | || [A.2.1] SH_32B  ||
          == OMNI_CAP_ENVELOPE_PROBE_SHED32)                                                                         // | || [A.2.1] SH_32C  ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_16A  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, (uint8_t)OMNI_CAP_SIMD_128_BYTES)                                      // | || [A.2.1] SH_16B  ||
          == OMNI_CAP_ENVELOPE_PROBE_SHED16)                                                                         // | || [A.2.1] SH_16C  ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_08A  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                   // | || [A.2.1] SH_08B  ||
          == OMNI_CAP_ENVELOPE_PROBE_SHED8)                                                                          // | || [A.2.1] SH_08C  ||
      && (omni_cap_envelope_shed_mask48(OMNI_CAP_ENVELOPE_PROBE_FULL48, OMNI_CAP_ENV_ZERO_U8)                        // | || [A.2.1] SH_00A  ||
          == OMNI_CAP_ENV_ZERO_U64)                                                                                  // | || [A.2.1] SH_00B  ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_24A  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, OMNI_CAP_ENVELOPE_BAD_SIMD24)                                          // | || [A.2.1] SH_24B  ||
          == OMNI_CAP_ENV_ZERO_U64)                                                                                  // | || [A.2.1] SH_24C  ||
      && (omni_cap_envelope_shed_mask48(                                                                             // | || [A.2.1] SH_DR1  ||
              OMNI_CAP_TYPES_PROBE_RSV_DIRTY, (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                      // | || [A.2.1] SH_DR2  ||
          == OMNI_CAP_ENV_ZERO_U64)                                                                                  // | || [A.2.1] SH_DR3  ||
      && (omni_cap_set_build(                                                                                        // | || [A.2.1] SH_BL1  ||
              OMNI_CAP_ENVELOPE_PROBE_FULL48, OMNI_CAP_ENVELOPE_PROBE_FULL48, &nom_t, &set_in)                       // | || [A.2.1] SH_BL2  ||
          == OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [A.2.1] SH_BL3  ||
      && (omni_cap_envelope_shed_cap_set(&set_in, &env_b, &nom, &set_out)                                            // | || [A.2.1] SH_CS1A ||
          == OMNI_CAP_ENVELOPE_PROCEED)                                                                              // | || [A.2.1] SH_CS1B ||
      && (set_out.effective_mask48 == OMNI_CAP_ENVELOPE_PROBE_SHED32)                                                // | || [A.2.1] SH_CS2  ||
      && (set_out.compiled_mask48 == OMNI_CAP_ENVELOPE_PROBE_FULL48)                                                 // | || [A.2.1] SH_CS3A ||
      && omni_cap_set_is_coherent(&set_out)                                                                          // | || [A.2.1] SH_CS3B ||
      && (omni_cap_envelope_shed_cap_set(&set_in, &env_flt, &nom, &set_cny)                                          // | || [A.2.1] SH_FL1A ||
          == OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [A.2.1] SH_FL1B ||
      && (set_cny.effective_mask48 == OMNI_CAP_TYPES_CANARY_U64)                                                     // | || [A.2.1] SH_FL2  ||
      && (omni_cap_envelope_shed_cap_set(&set_in, &env_flt, &nom, (omnicode_cap_set_t *)OMNI_NULL)                   // | || [A.2.1] SH_HN1  ||
          == OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [A.2.1] SH_HN2  ||
      && (omni_cap_envelope_shed_cap_set(&set_in, &env_b, &nom, (omnicode_cap_set_t *)OMNI_NULL)                     // | || [A.2.1] SH_RN1  ||
          == OMNI_CAP_ENVELOPE_ROLLBACK);                                                                            // | || [A.2.1] SH_RN2  ||
  OMNI_TRIPWIRE_GATE(cfg_ok && snk_ok && env_ok && shd_ok, OMNI_CAP_ENVELOPE_HALT);                                  // | || [A.2.1] S2_TRP  ||
  return OMNI_CAP_ENVELOPE_PROCEED;                                                                                // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Leaf 1 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                            // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_cap_envelope_self_audit(void) OMNI_NOEXCEPT {                                 // | || [A.2.1] FN_SA   ||
  return omni_cap_envelope_sec2_never_fail() == OMNI_CAP_ENVELOPE_PROCEED;                                         // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad & Tripwire Interlock | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Binds compile-time OMNI_TRIPWIRE, 1x triad_gate_core_, cfg_triad_gate & headroom triad_gate.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Release-safe 4-Signal Quad checks active while avoiding redundant 2x Section 2 self-audits.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE + internal 1x core + public policy and thermal headroom triad gates.       | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/survival | -1:ROLLBACK skew/OOB | NULL:HALT thermal breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate Core & Thermal Headroom Triad Gate ]---------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CAP_ENVELOPE_INTERFACE_REV == OMNI_U_CONST(5))                                                             // | || [A.3.1] WIRE_2  ||
        && (OMNI_CAP_ENVELOPE_COUNT == OMNI_U_CONST(4))                                                              // | || [A.3.1] WIRE_3  ||
        && (OMNI_CAP_ENVELOPE_BATON_MASK == OMNI_U_CONST(0x03)),                                                     // | || [A.3.1] WIRE_4  ||
    cap_envelope_rev5_wire,                                                                                          // | || [A.3.1] WIRE_5  ||
    "Tripwire: capabilities/envelope.h must lock Rev 5, 4 envelopes and cumulative baton 0x03");                   // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal Section 3 Triad Gate reusing pre-computed sec2_ok cleanly. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_triad_gate_core_(                   // | || [A.3.1] FN_TGC1 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [A.3.1] FN_TGC2 ||
    omnicode_cap_envelope_source_t caller_src,                                                                       // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_res,                                                              // | || [A.3.1] FN_TGC4 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src                                                            // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_cap_envelope_cfg_t local_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                             // | || [A.3.1] TGC_CF  ||
  omnicode_cap_envelope_source_t local_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                         // | || [A.3.1] TGC_SR  ||
  enum omnicode_cap_envelope_status st;                                                                              // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_CAP_ENVELOPE_HALT);                                                               // | || [A.3.1] TGC_WIR ||
  st = omni_cap_envelope_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                  // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_CAP_ENVELOPE_HALT, OMNI_CAP_ENVELOPE_HALT);                                          // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_CAP_ENVELOPE_ROLLBACK, OMNI_CAP_ENVELOPE_ROLLBACK);                                       // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_W1  ||
    *out_res = local_cfg;                                                                                            // | || [A.3.1] TGC_W2  ||
  }                                                                                                                  // | || [A.3.1] TGC_WE  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_S1  ||
    *out_src = local_src;                                                                                            // | || [A.3.1] TGC_S2  ||
  }                                                                                                                  // | || [A.3.1] TGC_SE  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_ENVELOPE_PROCEED, OMNI_CAP_ENVELOPE_PROCEED);                                         // | || [A.3.1] TGC_CLR ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] TGC_RT1 ||
      st == OMNI_CAP_ENVELOPE_AWAIT, OMNI_CAP_ENVELOPE_AWAIT, OMNI_CAP_ENVELOPE_HALT);                             // ==| || [A.3.1] TGC_RT2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 policy Triad Gate routing caller card through live 4-Signal Quad. */                     // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.3.1] RET_CTG ||
omni_cap_envelope_cfg_triad_gate(const omnicode_cap_envelope_cfg_t *cfg) OMNI_NOEXCEPT {                             // | || [A.3.1] FN_CTG  ||
  return omni_cap_envelope_triad_gate_core_(                                                                         // | || [A.3.1] CTG_1   ||
      cfg, OMNI_CAP_ENVELOPE_SRC_DATA,                                                                               // | || [A.3.1] CTG_2A  ||
      omni_cap_envelope_sec2_never_fail() == OMNI_CAP_ENVELOPE_PROCEED,                                              // | || [A.3.1] CTG_2B  ||
      (omnicode_cap_envelope_cfg_t *)OMNI_NULL, (omnicode_cap_envelope_source_t *)OMNI_NULL);                      // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Thermal headroom Triad Gate (+1 >=15%, 0 5..14%, -1 >100% OOB reading, -2 <5% breach). */                 // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_cap_envelope_triad_gate(uint8_t headroom_pct) OMNI_NOEXCEPT {                  // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(omni_cap_envelope_self_audit(), -2);                                                            // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(headroom_pct > (uint8_t)OMNI_CAP_ENV_THERMAL_PCT_CEILING, -1);                                       // | || [A.3.1] TG_OOB  ||
  OMNI_TRIPWIRE_GATE(headroom_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT, -2);                               // | || [A.3.1] TG_BRCH ||
  return OMNI_CATCH_OR(headroom_pct >= (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT, 1, 0);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence Sweep & DAR Map | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps all 4 envelopes (0/1/2/255), clock/audio/CL/shed tables, init_tier, t4_meet & DAR cards.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 feeds bus/probe/capabilities cleanly without redundant 2x self-audit overhead.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe() on stack; A.4.2 maps every section to error_codes/capabilities 0x0408..0E.  | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 4 tiers & gates ok | 0:AWAIT down-tier/narrow | -1:ROLLBACK skew | NULL:HALT drift.         | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 4-Envelope Profile Sweep, Tier Materializer & Core Gate Probe ]----------------------- | || [A.4.1] PROBE   ||
/** @brief Section 4 1-layer-up emergence sweep across all 4 envelopes, elasticity & core gates. */                  // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.4.1] RET_EP  ||
omni_cap_envelope_edge_probe(void) OMNI_NOEXCEPT {                                                                   // | || [A.4.1] FN_EP   ||
  const omnicode_cap_envelope_cfg_t def_c = omni_cap_envelope_default_cfg();                                         // | || [A.4.1] EP_DEF  ||
  const omnicode_cap_envelope_cfg_t flb_c = omni_cap_envelope_fallback_cfg();                                        // | || [A.4.1] EP_FLB  ||
  omnicode_cap_envelope_cfg_t nrw_c = flb_c;                                                                         // | || [A.4.1] EP_NRW  ||
  omnicode_cap_envelope_cfg_t bad_c = flb_c;                                                                         // | || [A.4.1] EP_BAD  ||
  omnicode_cap_envelope_cfg_t psn_c = flb_c;                                                                         // | || [A.4.1] EP_PSN  ||
  omnicode_cap_envelope_t e0;                                                                                        // | || [A.4.1] EP_E0   ||
  omnicode_cap_envelope_t e1;                                                                                        // | || [A.4.1] EP_E1   ||
  omnicode_cap_envelope_t e2;                                                                                        // | || [A.4.1] EP_E2   ||
  bool tbl_ok;                                                                                                       // | || [A.4.1] EP_TBOK ||
  bool alg_ok;                                                                                                       // | || [A.4.1] EP_ALOK ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GTOK ||
  nrw_c.mode_mask = OMNI_CAP_ENVELOPE_NARROWED_MODE;                                                                 // | || [A.4.1] MK_NRW  ||
  bad_c.ram_reserve_mib = OMNI_CAP_ENVELOPE_BAD_RAM_LO;                                                              // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_CAP_ENVELOPE_POISON_NO_LOCK;                                                                // | || [A.4.1] MK_PSN  ||
  omni_cap_envelope_clear(&e0);                                                                                      // | || [A.4.1] CL_E0   ||
  omni_cap_envelope_clear(&e1);                                                                                      // | || [A.4.1] CL_E1   ||
  omni_cap_envelope_clear(&e2);                                                                                      // | || [A.4.1] CL_E2   ||
  tbl_ok = omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                      // | || [A.4.1] T_A0    ||
      && omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                      // | || [A.4.1] T_A1    ||
      && omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                     // | || [A.4.1] T_A2    ||
      && !omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                 // | || [A.4.1] T_AFF   ||
      && omni_cap_envelope_tier_is_valid((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                   // | || [A.4.1] T_VFF   ||
      && !omni_cap_envelope_tier_is_valid(OMNI_CAP_ENVELOPE_BAD_TIER)                                                // | || [A.4.1] T_VB3   ||
      && (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                   // | || [A.4.1] T_F0A   ||
          == (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                                            // | || [A.4.1] T_F0B   ||
      && (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                 // | || [A.4.1] T_F1A   ||
          == (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT)                                                          // | || [A.4.1] T_F1B   ||
      && (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                // | || [A.4.1] T_F2A   ||
          == (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT)                                                            // | || [A.4.1] T_F2B   ||
      && (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                             // | || [A.4.1] T_FFA   ||
          == OMNI_CAP_ENV_ZERO_U8)                                                                                   // | || [A.4.1] T_FFB   ||
      && (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                    // | || [A.4.1] T_C0A   ||
          == (uint16_t)OMNI_CAP_ENV_CLOCK_MIN_HZ)                                                                    // | || [A.4.1] T_C0B   ||
      && (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                  // | || [A.4.1] T_C1A   ||
          == (uint16_t)OMNI_CAP_ENV_CLOCK_IDEAL_HZ)                                                                  // | || [A.4.1] T_C1B   ||
      && (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                 // | || [A.4.1] T_C2A   ||
          == (uint16_t)OMNI_CAP_ENV_CLOCK_MAX_HZ)                                                                    // | || [A.4.1] T_C2B   ||
      && (omni_cap_envelope_clock_hz_for_tier(OMNI_CAP_ENVELOPE_BAD_TIER) == OMNI_CAP_ENV_ZERO_U16)                  // | || [A.4.1] T_CB3   ||
      && (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                    // | || [A.4.1] T_D0A   ||
          == (uint32_t)OMNI_CAP_ENV_AUDIO_MIN_HZ)                                                                    // | || [A.4.1] T_D0B   ||
      && (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                  // | || [A.4.1] T_D1A   ||
          == (uint32_t)OMNI_CAP_ENV_AUDIO_IDEAL_HZ)                                                                  // | || [A.4.1] T_D1B   ||
      && (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                 // | || [A.4.1] T_D2A   ||
          == (uint32_t)OMNI_CAP_ENV_AUDIO_MAX_HZ)                                                                    // | || [A.4.1] T_D2B   ||
      && (omni_cap_envelope_audio_hz_for_tier(OMNI_CAP_ENVELOPE_BAD_TIER) == OMNI_CAP_ENV_ZERO_U32)                  // | || [A.4.1] T_DB3   ||
      && (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                   // | || [A.4.1] T_L0A   ||
          == (uint8_t)OMNI_CACHELINE_BYTES_MIN)                                                                      // | || [A.4.1] T_L0B   ||
      && (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                 // | || [A.4.1] T_L1A   ||
          == (uint8_t)OMNI_CACHELINE_BYTES)                                                                          // | || [A.4.1] T_L1B   ||
      && (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                // | || [A.4.1] T_L2A   ||
          == (uint8_t)OMNI_CACHELINE_BYTES_MAX)                                                                      // | || [A.4.1] T_L2B   ||
      && (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                // | || [A.4.1] T_S2A   ||
          == OMNI_CAP_ENV_ZERO_U64)                                                                                  // | || [A.4.1] T_S2B   ||
      && (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                 // | || [A.4.1] T_S1A   ||
          == OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64)                                                                     // | || [A.4.1] T_S1B   ||
      && (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                   // | || [A.4.1] T_S0A   ||
          == OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64)                                                                     // | || [A.4.1] T_S0B   ||
      && (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                             // | || [A.4.1] T_SFA   ||
          == OMNI_CAP_ENV_SHED_ALL_MASK64);                                                                          // | || [A.4.1] T_SFB   ||
  alg_ok = (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, &flb_c, &e0)                             // | || [A.4.1] AL_I0A  ||
            == OMNI_CAP_ENVELOPE_AWAIT)                                                                              // | || [A.4.1] AL_I0B  ||
      && (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &flb_c, &e1)                             // | || [A.4.1] AL_I1A  ||
          == OMNI_CAP_ENVELOPE_PROCEED)                                                                              // | || [A.4.1] AL_I1B  ||
      && (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX, &flb_c, &e2)                            // | || [A.4.1] AL_I2A  ||
          == OMNI_CAP_ENVELOPE_PROCEED)                                                                              // | || [A.4.1] AL_I2B  ||
      && omni_cap_envelope_is_coherent(&e0) && omni_cap_envelope_is_coherent(&e1)                                    // | || [A.4.1] AL_CH1  ||
      && omni_cap_envelope_is_coherent(&e2)                                                                          // | || [A.4.1] AL_CH2  ||
      && (omni_cap_envelope_t4_meet(OMNI_CAP_ENVELOPE_PROCEED, OMNI_CAP_ENVELOPE_HALT)                               // | || [A.4.1] AL_M1A  ||
          == OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [A.4.1] AL_M1B  ||
      && (omni_cap_envelope_t4_meet(OMNI_CAP_ENVELOPE_AWAIT, OMNI_CAP_ENVELOPE_ROLLBACK)                             // | || [A.4.1] AL_M2A  ||
          == OMNI_CAP_ENVELOPE_ROLLBACK)                                                                             // | || [A.4.1] AL_M2B  ||
      && (omni_cap_envelope_protocol_status(&def_c) >= OMNI_CAP_ENVELOPE_AWAIT)                                      // | || [A.4.1] AL_P1   ||
      && (omni_cap_envelope_protocol_status((const omnicode_cap_envelope_cfg_t *)OMNI_NULL)                          // | || [A.4.1] AL_P2A  ||
          == OMNI_CAP_ENVELOPE_AWAIT);                                                                               // | || [A.4.1] AL_P2B  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_cap_envelope_cfg_t *const n_cfg = (omnicode_cap_envelope_cfg_t *)OMNI_NULL;                             // | || [A.4.1] N_CFG   ||
    omnicode_cap_envelope_source_t *const n_src = (omnicode_cap_envelope_source_t *)OMNI_NULL;                       // | || [A.4.1] N_SRC   ||
    omnicode_cap_envelope_table_t e_tbl;                                                                             // | || [A.4.1] E_TBL   ||
    omnicode_cap_envelope_t e_hyd;                                                                                   // | || [A.4.1] E_HYD   ||
    omnicode_cap_envelope_source_t t_src = OMNI_CAP_ENVELOPE_SRC_DATA;                                               // | || [A.4.1] T_SRC   ||
    omnicode_cap_envelope_source_t c_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [A.4.1] C_SRC   ||
    const enum omnicode_cap_envelope_status s_nom =                                                                  // | || [A.4.1] RUN_NM1 ||
        omni_cap_envelope_triad_gate_core_(                                                                          // | || [A.4.1] RUN_NM2 ||
            &flb_c, OMNI_CAP_ENVELOPE_SRC_DATA, true, n_cfg, n_src);                                                 // | || [A.4.1] RUN_NM3 ||
    const enum omnicode_cap_envelope_status s_nrw =                                                                  // | || [A.4.1] RUN_NW1 ||
        omni_cap_envelope_triad_gate_core_(                                                                          // | || [A.4.1] RUN_NW2 ||
            &nrw_c, OMNI_CAP_ENVELOPE_SRC_DATA, true, n_cfg, n_src);                                                 // | || [A.4.1] RUN_NW3 ||
    const enum omnicode_cap_envelope_status s_bad =                                                                  // | || [A.4.1] RUN_BD1 ||
        omni_cap_envelope_triad_gate_core_(                                                                          // | || [A.4.1] RUN_BD2 ||
            &bad_c, OMNI_CAP_ENVELOPE_SRC_DATA, true, n_cfg, n_src);                                                 // | || [A.4.1] RUN_BD3 ||
    const enum omnicode_cap_envelope_status s_psn =                                                                  // | || [A.4.1] RUN_PS1 ||
        omni_cap_envelope_triad_gate_core_(                                                                          // | || [A.4.1] RUN_PS2 ||
            &psn_c, OMNI_CAP_ENVELOPE_SRC_DATA, true, n_cfg, n_src);                                                 // | || [A.4.1] RUN_PS3 ||
    enum omnicode_cap_envelope_status s_etf;                                                                         // | || [A.4.1] RUN_ET0 ||
    enum omnicode_cap_envelope_status s_ift;                                                                         // | || [A.4.1] RUN_IF0 ||
    omni_zero_bytes(&e_tbl, sizeof(e_tbl));                                                                          // | || [A.4.1] CL_ETB  ||
    omni_cap_envelope_clear(&e_hyd);                                                                                 // | || [A.4.1] CL_EHY  ||
    s_etf = omni_cap_envelope_table_fallback(&e_tbl, &t_src);                                                        // | || [A.4.1] RUN_ET2 ||
    s_ift = omni_cap_envelope_init_from_table(                                                                       // | || [A.4.1] RUN_IF1 ||
        &e_tbl, (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &flb_c,                                                        // | || [A.4.1] RUN_IF2 ||
        OMNI_CAP_ENVELOPE_SRC_DATA, &e_hyd, &c_src);                                                                 // | || [A.4.1] RUN_IF3 ||
    gate_ok = (s_nom == OMNI_CAP_ENVELOPE_PROCEED) && (s_nrw == OMNI_CAP_ENVELOPE_AWAIT)                             // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_CAP_ENVELOPE_ROLLBACK) && (s_psn == OMNI_CAP_ENVELOPE_HALT)                                // | || [A.4.1] GT_OK2  ||
        && (s_etf == OMNI_CAP_ENVELOPE_AWAIT)                                                                        // | || [A.4.1] GT_OK3  ||
        && omni_cap_envelope_source_is_fallback(t_src)                                                               // | || [A.4.1] GT_OK4  ||
        && omni_cap_envelope_table_is_valid(&e_tbl)                                                                  // | || [A.4.1] GT_OK5  ||
        && (s_ift == OMNI_CAP_ENVELOPE_AWAIT)                                                                        // | || [A.4.1] GT_OK6  ||
        && (c_src == OMNI_CAP_ENVELOPE_SRC_DATA)                                                                     // | || [A.4.1] GT_OK7  ||
        && (omni_cap_envelope_table_fnv1a64(&e_tbl) != OMNI_CAP_ENV_ZERO_U64)                                        // | || [A.4.1] GT_FN1  ||
        && (omni_cap_envelope_table_fnv1a64((const omnicode_cap_envelope_table_t *)OMNI_NULL)                        // | || [A.4.1] GT_FNL1 ||
            == OMNI_CAP_ENV_ZERO_U64)                                                                                // | || [A.4.1] GT_FNL2 ||
        && omni_cap_envelope_ct_equal(&e_hyd, &e1);                                                                  // | || [A.4.1] GT_OK8  ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(tbl_ok && alg_ok && gate_ok, OMNI_CAP_ENVELOPE_HALT);                                           // | || [A.4.1] EP_TRP  ||
  return OMNI_CAP_ENVELOPE_PROCEED;                                                                                // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/capabilities.toml 0x0408..0x040E) ]--------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=envelope.h:O.3..4 | res=R20 | code=T0.F4A.ENVELOPE.ERR_LOCK_OR_STRICT_TRAP  | 0xF3  | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=envelope.h:B.1..3 | res=R10 | code=T0.F4A.ENVELOPE.ERR_VOID_OR_THERM_NULL   | 0xFF  | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=envelope:resolve  | res=R15 | code=T0.F4A.ENVELOPE.ERR_SENSOR_OR_RESERVE    | 0xF9  | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=bus+probe+cap_hub | res=R5  | code=T0.F4A.ENVELOPE.ERR_NULL_ENV_OR_SINK     | 0xF4  | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), O(frontier) Leaf 0 CPI- clarity & live VALID/SOUND sheet.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI capability envelope status into its corresponding CPI- clarity signal. */                 // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_cpi_signal                                                   // | || [A.5.1] RET_S2C ||
omni_cap_envelope_si_to_cpi(enum omnicode_cap_envelope_status st) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CAP_ENVELOPE_PROCEED, OMNI_CAP_ENVELOPE_CPI_CLEAR);                                       // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CAP_ENVELOPE_AWAIT) {                                                                               // | || [A.5.1] S2C_A   ||
    return OMNI_CAP_ENVELOPE_CPI_CATCH;                                                                              // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CAP_ENVELOPE_ROLLBACK, OMNI_CAP_ENVELOPE_CPI_THROW);                                      // | || [A.5.1] S2C_THW ||
  return OMNI_CAP_ENVELOPE_CPI_TRIP;                                                                               // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI envelope control value. */                          // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.5.1] RET_C2S ||
omni_cap_envelope_cpi_to_si(enum omnicode_cap_envelope_cpi_signal sig) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_CAP_ENVELOPE_CPI_CLEAR, OMNI_CAP_ENVELOPE_PROCEED);                                      // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_CAP_ENVELOPE_CPI_CATCH) {                                                                          // | || [A.5.1] C2S_K   ||
    return OMNI_CAP_ENVELOPE_AWAIT;                                                                                  // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_CAP_ENVELOPE_CPI_THROW, OMNI_CAP_ENVELOPE_ROLLBACK);                                     // | || [A.5.1] C2S_RBK ||
  return OMNI_CAP_ENVELOPE_HALT;                                                                                   // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_cpi_signal                                                   // | || [A.5.1] RET_MFG ||
omni_cap_envelope_macro_from_ground(enum omnicode_cap_envelope_status s_ground) OMNI_NOEXCEPT {                      // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_CAP_ENVELOPE_CFG_INJECTED > 0);                                                        // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CAP_ENVELOPE_PROCEED) && injected) {                                                         // | || [A.5.1] MFG_IF  ||
    return OMNI_CAP_ENVELOPE_CPI_CATCH;                                                                              // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_cap_envelope_si_to_cpi(s_ground);                                                                    // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief O(frontier) upstream gate verifying static latches & Leaf 0 types_is_ready 1x. */                         // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_cap_envelope_upstreams_ready_(void) OMNI_NOEXCEPT {                           // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_PRELUDE_MASK)                   // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U)                                                                 // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CELLS_BATON_BIT == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_CELLS_BIT)                          // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_CODES_BIT)                          // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_CAPABILITIES_TYPES_SEALED != 0U)                                                            // | || [A.5.1] UPR_7   ||
      && ((uint32_t)OMNI_CAP_TYPES_BATON_MASK == (uint32_t)OMNI_CAP_ENVELOPE_UPSTREAM_TYPES_MASK)                    // | || [A.5.1] UPR_8   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_8B  ||
      && omni_cap_types_is_ready();                                                                                // ==| || [A.5.1] UPR_9   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & frontier Leaf 0 live readiness. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_cpi_signal                                                   // | || [A.5.1] RET_MAC ||
omni_cap_envelope_macro_clarity(void) OMNI_NOEXCEPT {                                                                // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_cap_envelope_upstreams_ready_();                                                           // | || [A.5.1] MAC_UP  ||
  enum omnicode_cap_envelope_status s24;                                                                             // | || [A.5.1] MAC_24  ||
  enum omnicode_cap_envelope_status s_ground;                                                                        // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CAP_ENVELOPE_CPI_TRIP);                                                             // | || [A.5.1] MAC_TRP ||
  s24 = omni_cap_envelope_t4_meet(                                                                                   // | || [A.5.1] MAC_C1A ||
      omni_cap_envelope_sec2_never_fail(), omni_cap_envelope_edge_probe());                                          // | || [A.5.1] MAC_C1B ||
  s_ground = omni_cap_envelope_t4_meet(omni_cap_envelope_sec1_always_pass(true), s24);                               // | || [A.5.1] MAC_CGN ||
  return omni_cap_envelope_macro_from_ground(s_ground);                                                            // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 operating envelope proof sections & ground via T4 meet-lattice. */                          // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [A.5.1] RET_VRD ||
omni_cap_envelope_audit_verdict(const omnicode_cap_envelope_cfg_t *cfg) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_cap_envelope_upstreams_ready_();                                                           // | || [A.5.1] VRD_UP  ||
  const enum omnicode_cap_envelope_status s1 = OMNI_CATCH_OR(                                                        // | || [A.5.1] RUN_S1A ||
      up_ok, omni_cap_envelope_sec1_always_pass(true), OMNI_CAP_ENVELOPE_HALT);                                      // | || [A.5.1] RUN_S1B ||
  const enum omnicode_cap_envelope_status s2 = omni_cap_envelope_sec2_never_fail();                                  // | || [A.5.1] RUN_S2  ||
  const enum omnicode_cap_envelope_status s3 = omni_cap_envelope_triad_gate_core_(                                   // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_CAP_ENVELOPE_SRC_DATA, s2 == OMNI_CAP_ENVELOPE_PROCEED,                                              // | || [A.5.1] RUN_S3B ||
      (omnicode_cap_envelope_cfg_t *)OMNI_NULL, (omnicode_cap_envelope_source_t *)OMNI_NULL);                        // | || [A.5.1] RUN_S3C ||
  const enum omnicode_cap_envelope_status s4 = omni_cap_envelope_edge_probe();                                       // | || [A.5.1] RUN_S4  ||
  const enum omnicode_cap_envelope_cpi_signal macro_cpi = OMNI_CATCH_OR(                                             // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_cap_envelope_macro_from_ground(                                                                           // | || [A.5.1] VRD_M3  ||
          omni_cap_envelope_t4_meet(s1, omni_cap_envelope_t4_meet(s2, s4))),                                         // | || [A.5.1] VRD_M4  ||
      OMNI_CAP_ENVELOPE_CPI_TRIP);                                                                                   // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_cap_envelope_t4_meet(omni_cap_envelope_cpi_to_si(macro_cpi), s3),                                  // | || [A.5.1] MEET_2  ||
      OMNI_CAP_ENVELOPE_HALT);                                                                                     // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies every thermal gear, RAM/VRAM reserve cushion, and vector shedding mask on the : || [A.6] HUMAN     ||
// ||   :   stack so overheating or memory pressure trims workload bursts cleanly instead of locking up the computer.   : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 [CAPABILITIES] 4x4 state-machine bench pinning 10 static    : || [A.6] ENGINE    ||
// ||   :   asserts, 1 OMNI_TRIPWIRE, 1x sec2 core, O(frontier) Leaf 0 check & DAR_MAP pointers (0x0408..0x040E).       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=capabilities | subsystems=3 | archetype=c_header_abi                  : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 1 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (baton 0x03 -> bus.h).        | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Operating Envelope Execution & 20B Flight Card | Z=0 EXECUTION ]---------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes only after 4 envelopes, reserves, shedding & Leaf 0 (0x01) clear cleanly. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 0 frontier 1x, runs sec1..sec4 strictly 1x & projects Macro CPI- onto final_t4.   | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [C.1.1] FN_FCR0 ||
omni_cap_envelope_flight_card_resolved_(                                                                             // | || [C.1.1] FN_FCR1 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [C.1.1] FN_FCR2 ||
    omnicode_cap_envelope_source_t caller_src,                                                                       // | || [C.1.1] FN_FCRS ||
    omnicode_cap_envelope_flight_card_t *OMNI_RESTRICT out_card,                                                     // | || [C.1.1] FN_FCR3 ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_res,                                                              // | || [C.1.1] FN_FCR4 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src                                                            // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [C.1.1] RES_CF  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_cap_envelope_upstreams_ready_();                                                           // | || [C.1.1] UP_OK   ||
  enum omnicode_cap_envelope_status s1;                                                                              // | || [C.1.1] VAR_S1  ||
  enum omnicode_cap_envelope_status s2;                                                                              // | || [C.1.1] VAR_S2  ||
  enum omnicode_cap_envelope_status s3;                                                                              // | || [C.1.1] VAR_S3  ||
  enum omnicode_cap_envelope_status s4;                                                                              // | || [C.1.1] VAR_S4  ||
  enum omnicode_cap_envelope_cpi_signal macro_cpi;                                                                   // | || [C.1.1] VAR_MC  ||
  enum omnicode_cap_envelope_status macro_st;                                                                        // | || [C.1.1] VAR_MS  ||
  enum omnicode_cap_envelope_status final_st;                                                                        // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_cap_envelope_sec1_always_pass(true), OMNI_CAP_ENVELOPE_HALT);                       // | || [C.1.1] RUN_S1  ||
  s2 = omni_cap_envelope_sec2_never_fail();                                                                          // | || [C.1.1] RUN_S2  ||
  s3 = omni_cap_envelope_triad_gate_core_(                                                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_CAP_ENVELOPE_PROCEED, &res_cfg, &res_src);                                         // | || [C.1.1] RUN_S3B ||
  s4 = omni_cap_envelope_edge_probe();                                                                               // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_cap_envelope_macro_from_ground(                                                                           // | || [C.1.1] RUN_MC3 ||
          omni_cap_envelope_t4_meet(s1, omni_cap_envelope_t4_meet(s2, s4))),                                         // | || [C.1.1] RUN_MC4 ||
      OMNI_CAP_ENVELOPE_CPI_TRIP);                                                                                   // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_cap_envelope_cpi_to_si(macro_cpi);                                                                 // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_cap_envelope_t4_meet(macro_st, s3), OMNI_CAP_ENVELOPE_HALT);                                       // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_cap_envelope_t4_meet(final_st, OMNI_CAP_ENVELOPE_ROLLBACK);                                          // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CAP_ENVELOPE_AWAIT)) {                                                              // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK;                                                              // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CAP_ENVELOPE_INTERFACE_REV;                                               // | || [C.1.1] ST_REV  ||
  out_card->desktop_ram_reserve_mib = (uint16_t)OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB;                                // | || [C.1.1] ST_RAM  ||
  out_card->envelope_count = (uint8_t)OMNI_CAP_ENVELOPE_COUNT;                                                       // | || [C.1.1] ST_CNT  ||
  out_card->envelope_bytes = (uint8_t)OMNI_CAP_ENVELOPE_BYTES;                                                       // | || [C.1.1] ST_BYT  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_CAP_TYPES_BATON_MASK;                                                      // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate provenance-aware Leaf 1 20B Flight Card joining Macro CPI-, Micro -SI & 0x03. */                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status                                                       // | || [C.1.1] RET_FCF ||
omni_cap_envelope_flight_card_from(                                                                                  // | || [C.1.1] FN_FCF1 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [C.1.1] FN_FCF2 ||
    omnicode_cap_envelope_source_t caller_src,                                                                       // | || [C.1.1] FN_FCF3 ||
    omnicode_cap_envelope_flight_card_t *OMNI_RESTRICT out_card                                                      // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_cap_envelope_flight_card_resolved_(                                                                    // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card, (omnicode_cap_envelope_cfg_t *)OMNI_NULL,                                           // | || [C.1.1] FCF_DL2 ||
      (omnicode_cap_envelope_source_t *)OMNI_NULL);                                                                // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 1 20B Flight Card delegating with SRC_DATA provenance cleanly. */                           // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_flight_card(                        // | || [C.1.1] FN_FC1  ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [C.1.1] FN_FC2  ||
    omnicode_cap_envelope_flight_card_t *OMNI_RESTRICT out_card                                                      // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_cap_envelope_flight_card_from(cfg, OMNI_CAP_ENVELOPE_SRC_DATA, out_card);                            // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Provenance-aware Sandwich-Effect closing gate routing through Block 4 Flight Card. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_execute_from(                       // | || [C.1.1] FN_EXF1 ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [C.1.1] FN_EXF2 ||
    omnicode_cap_envelope_source_t caller_src,                                                                       // | || [C.1.1] FN_EXFS ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [C.1.1] FN_EXF3 ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src,                                                           // | || [C.1.1] FN_EXF4 ||
    omnicode_cap_envelope_flight_card_t *OMNI_RESTRICT out_card                                                      // | || [C.1.1] FN_EXF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF6 ||
  omnicode_cap_envelope_flight_card_t card;                                                                          // | || [C.1.1] EX_CRD  ||
  omnicode_cap_envelope_cfg_t res_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                               // | || [C.1.1] EX_RCF  ||
  omnicode_cap_envelope_source_t res_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                           // | || [C.1.1] EX_RSR  ||
  const enum omnicode_cap_envelope_status card_st =                                                                  // | || [C.1.1] EX_BL1  ||
      omni_cap_envelope_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                           // | || [C.1.1] EX_BL2  ||
  enum omnicode_cap_envelope_status final_st;                                                                        // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CAP_ENVELOPE_HALT);                                         // | || [C.1.1] EX_WHL  ||
    final_st = omni_cap_envelope_t4_meet(card_st, OMNI_CAP_ENVELOPE_ROLLBACK);                                       // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_CAP_ENVELOPE_HALT, OMNI_CAP_ENVELOPE_ROLLBACK);                                               // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_NW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_NW2  ||
    }                                                                                                                // | || [C.1.1] EX_NWE  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_RW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_RW2  ||
    }                                                                                                                // | || [C.1.1] EX_RWE  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [C.1.1] EX_WS1  ||
    *out_src = res_src;                                                                                              // | || [C.1.1] EX_WS2  ||
  }                                                                                                                  // | || [C.1.1] EX_WSE  ||
  if (out_card != OMNI_NULL) {                                                                                       // | || [C.1.1] EX_WC1  ||
    *out_card = card;                                                                                                // | || [C.1.1] EX_WC2  ||
  }                                                                                                                  // | || [C.1.1] EX_WCE  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate delegating with SRC_DATA provenance cleanly. */                              // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_cap_envelope_status omni_cap_envelope_execute(                            // | || [C.1.1] FN_EX1  ||
    const omnicode_cap_envelope_cfg_t *cfg,                                                                          // | || [C.1.1] FN_EX2  ||
    omnicode_cap_envelope_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [C.1.1] FN_EX3  ||
    omnicode_cap_envelope_source_t *OMNI_RESTRICT out_src,                                                           // | || [C.1.1] FN_EX4  ||
    omnicode_cap_envelope_flight_card_t *OMNI_RESTRICT out_card                                                      // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_cap_envelope_execute_from(                                                                             // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_CAP_ENVELOPE_SRC_DATA, out_cfg, out_src, out_card);                                                // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_cap_envelope_is_ready(void) OMNI_NOEXCEPT {                                   // | || [C.1.1] FN_RDY  ||
  const omnicode_cap_envelope_cfg_t act_cfg = OMNI_CAP_ENVELOPE_DEFAULT_CFG;                                         // | || [C.1.1] RDY_CF  ||
  omnicode_cap_envelope_flight_card_t card;                                                                          // | || [C.1.1] RDY_CD  ||
  const enum omnicode_cap_envelope_status st = omni_cap_envelope_flight_card(&act_cfg, &card);                       // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CAP_ENVELOPE_AWAIT)                                                                             // | || [C.1.1] RDY_OK1 ||
      && (card.desktop_ram_reserve_mib == (uint16_t)OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB)                            // | || [C.1.1] RDY_OK2 ||
      && (card.envelope_count == (uint8_t)OMNI_CAP_ENVELOPE_COUNT)                                                   // | || [C.1.1] RDY_OK3 ||
      && (card.envelope_bytes == (uint8_t)OMNI_CAP_ENVELOPE_BYTES)                                                   // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK);                                               // ==| || [C.1.1] RDY_OK6 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 4A capabilities readiness alias delegating to omni_cap_envelope_is_ready(). */                      // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_capabilities_envelope_is_ready(void) OMNI_NOEXCEPT {                          // | || [C.1.1] FN_CRD  ||
  return omni_cap_envelope_is_ready();                                                                             // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 1 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 4 tiers, reserves & Leaf 0 ok; b=0x03 )     | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrow, relaxed or down-tier; b=0x03 )| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, OOB reserve or bad arg; b=0 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> THERMAL_LOCK off, 0xFD breach or Leaf 0 upstream fault )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives bus.h, probe.h, capabilities.h & ASM TUs verifiable identity and clean C++ extern "C" exit.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[bus.h, probe.h, capabilities.h]                     | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4A Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_CAP_ENVELOPE_HEADER_ID "omnicode.track0.bedrock.capabilities.envelope.h"                                // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4A Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_CAPABILITIES_ENVELOPE_SEALED OMNI_U_CONST(1)                                                          // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all four heat gears, RAM and VRAM reserves, and    : || [C.5] HUMAN     ||
// ||   :   SIMD shedding rules hold true before passing cumulative baton 0x03 forward to the bus discovery leaf.       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   O(frontier) Leaf 0 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at EOF.             : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 4 tiers, reserves & Leaf 0 ok, baton 0x03 out.    : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrow, relaxed or down-tier rests.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, OOB reserve or null sink refused cleanly.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; THERMAL_LOCK off, 0xFD breach or Leaf 0 upstream fault locked.   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Deuteronomy 17:3 (open:WEB) [C22.22[--+00]]                                              : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CAPABILITIES_ENVELOPE_H */
