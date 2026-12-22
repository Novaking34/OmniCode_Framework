// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4A Capabilities Probe     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 48 flags, 4 envs, 64B bus & 128B body.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 4A probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file     <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/capabilities/c_capabilities_test.c   | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_capabilities                                                | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 4A Verification - Standalone C/C++ Capabilities Hub & Leaves 0..3 (0x00..0x0F)     | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor4a_capabilities_verification                                | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 4A Standalone Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-12                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (Floor 4A Hardware Capabilities & 48-Bit Rights Probe)              | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 4A Hub + Leaves 0..3: 0x00..0x0F DAG, 48b, 4 envs, 64B bus, 128B body & 8B/20B Hub  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 48 flags, 4 envs, 64B bus, 128B body, 7 ISAs, 5 CSRs & 8B handoff  | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | standalone_floor4a_probe | 4x4_dar_audit                                               | || [EXT] FORMAT    ||
// || | @width_ladder  8B env | 12B cfgs | 24B CapSet | 64B Bus | 120B Tbls | 128B Body | 20B Cards | 8B Handoff        | || [EXT] LADDER    ||
// || | @envelope      TRIP=0xFF/0xF3 | THROW=0xF8/0xF9/0xF4 | CATCH=0xFD/0xF5 | 48b | 4 env | 7 surfs | 7 ISAs | 0x0F  | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, capabilities/capabilities.h (0x00..0x0F) | out: CTest floor4_capabilities         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 4A Boundary: NEVER includes bedrock.h, scan.h, or readers/ headers.          | || [M.6] INVAR 2   ||
// || |                3. Stages capabilities.h 0x00->0x01->0x03->0x07->0x0F & verifies Leaves 0..3 + Hub 8B/20B Cards. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 8:7                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "For my mouth shall speak truth; and wickedness is an abomination to my lips."                              : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 2 Timothy 1:6                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "For this cause, I remind you that you should stir up the gift of God which is in you through the laying"   : || [Z:-1] LIGHT+   ||
// ||   :   "on of my hands."                                                                                           : || [Z:-1] LIGHT++  ||
// ||   : @principle     Verify all 48 hardware capability bits, OS vector-save gating and 24B CapSet coherence cleanly : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:32df4246363b1355028f2c14:7ea687c9435f1d2f1bf1bb44ff386fd646a5c74c7d2232a9      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Tests all 48 capability switches, four thermal gears, 64-byte HAL bus, 128-byte body : || [M.8] HUMAN     ||
// ||   :     snapshot, 7 CPU profiles, 5 supervisor register slots, and 8-byte boot handoff across six compilers.      : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness verifying capabilities/{types,envelope,bus,    : || [M.8] ENGINE    ||
// ||   :     probe}.h, 128B BodyCapabilities, 7 ISA LUTs, atomic 5-CSR bind, 8B handoff, 20B Cards & 0x0F baton commit.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=25 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 4A probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Floor 4A Leaves 0..3 Intake       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Leaf Intake | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6]        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4A Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 4A probe (prelude + types + envelope + bus + probe + stdio).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    Idempotent Leaf Intake  : Mounts prelude, types, envelope, bus & probe twice for once-guard parity.  | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/scan.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all expected ABI sizes, bit counts, masks & fault vectors into O.3. | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_cap_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged Monotonic Floor 4A Hub Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 -> 0x0F) | Z=0 STAGING ]---------+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps capabilities.h through all 5 coherent masks & records MASK, TIP, SEALED & AUDIT per stage.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves Stage-0 NEED_NONE firewall holds 0x00 (unsealed) and advances single frontier tip to 0x0F.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h, steps NEED_NONE..NEED_BUS, then bare capabilities.h twice for 0x0F idempotency.   | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_CAPABILITIES_NEED_NONE 1                                                                                // | || [O.1] NEED_NONE ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_00   ||
enum { OMNI_CCAP_S0_MASK = (unsigned)OMNI_CAPABILITIES_ACTIVE_MASK };                                                // | || [O.1] CAPT_00   ||
enum { OMNI_CCAP_S0_TIP = (unsigned)OMNI_CAPABILITIES_TIP_MASK };                                                    // | || [O.1] TIP_00    ||
enum { OMNI_CCAP_S0_SEALED = (unsigned)OMNI_CAPABILITIES_SEALED };                                                   // | || [O.1] SEAL_00   ||
#ifdef OMNICODE_TRACK0_BEDROCK_CAPABILITIES_H                                                                        // | || [O.1] CHK_S0H   ||
enum { OMNI_CCAP_S0_NO_H = 0 };                                                                                      // | || [O.1] S0H_BAD   ||
#else                                                                                                                // | || [O.1] S0H_ELS   ||
enum { OMNI_CCAP_S0_NO_H = 1 };                                                                                      // | || [O.1] S0H_OK    ||
#endif                                                                                                               // | || [O.1] E_S0H     ||
/** @brief Capture live Stage 0 (0x00) frontier audit at NEED_NONE posture. */                                       // | || [O.1] DOC_A0    ||
OMNI_NODISCARD static inline bool c_cap_stage0_audit_ok(void) OMNI_NOEXCEPT {                                        // | || [O.1] FN_A0     ||
  return OMNI_CAPABILITIES_AUDIT_ACTIVE();                                                                         // ==| || [O.1] RET_A0    ||
}                                                                                                                    // | || [O.1] END_A0    ||
#define OMNI_CAPABILITIES_NEED_TYPES 1                                                                               // | || [O.1] NEED_TYP  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_01   ||
enum { OMNI_CCAP_S1_MASK = (unsigned)OMNI_CAPABILITIES_ACTIVE_MASK };                                                // | || [O.1] CAPT_01   ||
enum { OMNI_CCAP_S1_TIP = (unsigned)OMNI_CAPABILITIES_TIP_MASK };                                                    // | || [O.1] TIP_01    ||
enum { OMNI_CCAP_S1_SEALED = (unsigned)OMNI_CAPABILITIES_SEALED };                                                   // | || [O.1] SEAL_01   ||
/** @brief Capture live Stage 1 (0x01) frontier audit at types.h tip. */                                             // | || [O.1] DOC_A1    ||
OMNI_NODISCARD static inline bool c_cap_stage1_audit_ok(void) OMNI_NOEXCEPT {                                        // | || [O.1] FN_A1     ||
  return OMNI_CAPABILITIES_AUDIT_ACTIVE();                                                                         // ==| || [O.1] RET_A1    ||
}                                                                                                                    // | || [O.1] END_A1    ||
#define OMNI_CAPABILITIES_NEED_ENVELOPE 1                                                                            // | || [O.1] NEED_ENV  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_03   ||
enum { OMNI_CCAP_S2_MASK = (unsigned)OMNI_CAPABILITIES_ACTIVE_MASK };                                                // | || [O.1] CAPT_03   ||
enum { OMNI_CCAP_S2_TIP = (unsigned)OMNI_CAPABILITIES_TIP_MASK };                                                    // | || [O.1] TIP_03    ||
enum { OMNI_CCAP_S2_SEALED = (unsigned)OMNI_CAPABILITIES_SEALED };                                                   // | || [O.1] SEAL_03   ||
/** @brief Capture live Stage 2 (0x03) frontier audit at envelope.h tip. */                                          // | || [O.1] DOC_A2    ||
OMNI_NODISCARD static inline bool c_cap_stage2_audit_ok(void) OMNI_NOEXCEPT {                                        // | || [O.1] FN_A2     ||
  return OMNI_CAPABILITIES_AUDIT_ACTIVE();                                                                         // ==| || [O.1] RET_A2    ||
}                                                                                                                    // | || [O.1] END_A2    ||
#define OMNI_CAPABILITIES_NEED_BUS 1                                                                                 // | || [O.1] NEED_BUS  ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_07   ||
enum { OMNI_CCAP_S3_MASK = (unsigned)OMNI_CAPABILITIES_ACTIVE_MASK };                                                // | || [O.1] CAPT_07   ||
enum { OMNI_CCAP_S3_TIP = (unsigned)OMNI_CAPABILITIES_TIP_MASK };                                                    // | || [O.1] TIP_07    ||
enum { OMNI_CCAP_S3_SEALED = (unsigned)OMNI_CAPABILITIES_SEALED };                                                   // | || [O.1] SEAL_07   ||
/** @brief Capture live Stage 3 (0x07) frontier audit at bus.h tip. */                                               // | || [O.1] DOC_A3    ||
OMNI_NODISCARD static inline bool c_cap_stage3_audit_ok(void) OMNI_NOEXCEPT {                                        // | || [O.1] FN_A3     ||
  return OMNI_CAPABILITIES_AUDIT_ACTIVE();                                                                         // ==| || [O.1] RET_A3    ||
}                                                                                                                    // | || [O.1] END_A3    ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_0F   ||
#include "bedrock/capabilities/capabilities.h"                                                                       // | || [O.1] PASS_0F2  ||
enum { OMNI_CCAP_S4_MASK = (unsigned)OMNI_CAPABILITIES_ACTIVE_MASK };                                                // | || [O.1] CAPT_0F   ||
enum { OMNI_CCAP_S4_TIP = (unsigned)OMNI_CAPABILITIES_TIP_MASK };                                                    // | || [O.1] TIP_0F    ||
enum { OMNI_CCAP_S4_SEALED = (unsigned)OMNI_CAPABILITIES_SEALED };                                                   // | || [O.1] SEAL_0F   ||
/** @brief Capture live Stage 4 (0x0F) frontier audit at probe.h capstone tip. */                                    // | || [O.1] DOC_A4    ||
OMNI_NODISCARD static inline bool c_cap_stage4_audit_ok(void) OMNI_NOEXCEPT {                                        // | || [O.1] FN_A4     ||
  return OMNI_CAPABILITIES_AUDIT_ACTIVE();                                                                         // ==| || [O.1] RET_A4    ||
}                                                                                                                    // | || [O.1] END_A4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after freestanding Floor 4A headers finish mounting cleanly.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 4A headers 100% freestanding while letting CTest read TRACK0_C_CAPABILITIES_OK cleanly. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports <stdio.h> inside test driver only; never includes bedrock.h, scan.h, or readers/ headers.   | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO_H   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Rev 5 Bounds, 48-Bit Domain, CapSet & Fault Test Vectors | Z=0 PINS ]----------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Hoists all expected ABI revisions, sizes, bit masks, domain bytes & fault vectors cleanly into O.3. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero bare numeric literals reach Block 3; every verification caliper stays named and auditable.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines compile-time macros used across B.1..B.4 and Block 4 A.1 static asserts.                    | || [O.3] DOC_HOW   ||
/** @brief Expected Floor 4A capabilities ABI revision pinned to Rev 5. */                                           // | || [O.3] DOC_REV   ||
#define OMNI_C_CAP_TEST_REV OMNI_U_CONST(5)                                                                          // | || [O.3] REV_5     ||
/** @brief Expected hardware capability domain count (6). */                                                         // | || [O.3] DOC_DOM   ||
#define OMNI_C_CAP_EXP_DOMAINS OMNI_U_CONST(6)                                                                       // | || [O.3] DOMS_6    ||
/** @brief Expected active cross-ISA hardware capability bit count (48). */                                          // | || [O.3] DOC_BTS   ||
#define OMNI_C_CAP_EXP_BITS OMNI_U_CONST(48)                                                                         // | || [O.3] BITS_48   ||
/** @brief Expected reserved zero high bit count inside @-8 rights (16). */                                          // | || [O.3] DOC_RSV   ||
#define OMNI_C_CAP_EXP_RSV OMNI_U_CONST(16)                                                                          // | || [O.3] RSV_16    ||
/** @brief Expected packed omnicode_cap_set_t POD size in bytes (24). */                                             // | || [O.3] DOC_SET   ||
#define OMNI_C_CAP_EXP_SET_BYTES OMNI_U_CONST(24)                                                                    // | || [O.3] SET_24B   ||
/** @brief Expected packed omnicode_cap_types_cfg_t POD size in bytes (8). */                                        // | || [O.3] DOC_CFG   ||
#define OMNI_C_CAP_EXP_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [O.3] CFG_8B    ||
/** @brief Expected packed omnicode_cap_types_flight_card_t POD size in bytes (20). */                               // | || [O.3] DOC_FC    ||
#define OMNI_C_CAP_EXP_FC_BYTES OMNI_U_CONST(20)                                                                     // | || [O.3] FC_20B    ||
/** @brief Expected Floor 4A sub-hub leaf count (4). */                                                              // | || [O.3] DOC_LVS   ||
#define OMNI_C_CAP_EXP_LEAVES OMNI_U_CONST(4)                                                                        // | || [O.3] LEAVES_4  ||
/** @brief Expected coherent Floor 4A DAG activation state count (5). */                                             // | || [O.3] DOC_COH   ||
#define OMNI_C_CAP_EXP_COHERENT OMNI_U_CONST(5)                                                                      // | || [O.3] COHER_5   ||
/** @brief Named zero flag value for zero-magic Block 3 checks. */                                                   // | || [O.3] DOC_FL0   ||
#define OMNI_C_CAP_FLAG_ZERO ((uint8_t)OMNI_U_CONST(0))                                                              // | || [O.3] FLG_0     ||
/** @brief Named one flag value for zero-magic Block 3 checks. */                                                    // | || [O.3] DOC_FL1   ||
#define OMNI_C_CAP_FLAG_ONE ((uint8_t)OMNI_U_CONST(1))                                                               // | || [O.3] FLG_1     ||
/** @brief Named 64-bit zero value for zero-magic Block 3 mask checks. */                                            // | || [O.3] DOC_U60   ||
#define OMNI_C_CAP_ZERO64 ((uint64_t)0U)                                                                             // | || [O.3] ZERO_64   ||
/** @brief Named 64-bit bit-0 value for scrub verification. */                                                       // | || [O.3] DOC_U61   ||
#define OMNI_C_CAP_ONE64 ((uint64_t)1U)                                                                              // | || [O.3] ONE_64    ||
/** @brief Named signed positive triad return (+1) for zero-magic Block 3 checks. */                                 // | || [O.3] DOC_TP1   ||
#define OMNI_C_CAP_TRIAD_POS1 1                                                                                      // | || [O.3] TRD_P1    ||
/** @brief Named signed zero triad return (0) for zero-magic Block 3 checks. */                                      // | || [O.3] DOC_TZ0   ||
#define OMNI_C_CAP_TRIAD_ZERO 0                                                                                      // | || [O.3] TRD_Z0    ||
/** @brief Named signed negative triad return (-1) for zero-magic Block 3 checks. */                                 // | || [O.3] DOC_TN1   ||
#define OMNI_C_CAP_TRIAD_NEG1 (-1)                                                                                   // | || [O.3] TRD_N1    ||
/** @brief Sample domain byte pattern 0xA5 for replace/extract round-trips. */                                       // | || [O.3] DOC_BA5   ||
#define OMNI_C_CAP_BAND_A5 ((uint8_t)OMNI_U_CONST(0xA5))                                                             // | || [O.3] BAND_A5   ||
/** @brief Sample domain byte pattern 0x5A for multi-domain slice checks. */                                         // | || [O.3] DOC_B5A   ||
#define OMNI_C_CAP_BAND_5A ((uint8_t)OMNI_U_CONST(0x5A))                                                             // | || [O.3] BAND_5A   ||
/** @brief Compiled baseline mask with SIMD128+EXT+256+FMA+512+OS_SAVE + ALU + CRYPTO + WX. */                       // | || [O.3] DOC_CMP   ||
#define OMNI_C_CAP_PROBE_COMP48 ((uint64_t)0x000001010101037FULL)                                                    // | || [O.3] PRB_CMP   ||
/** @brief Probed silicon mask intersecting subset without SIMD512/SCALABLE and with OS_SAVE. */                     // | || [O.3] DOC_PRB   ||
#define OMNI_C_CAP_PROBE_PRB48 ((uint64_t)0x000001010100014FULL)                                                     // | || [O.3] PRB_SIL   ||
/** @brief Expected intersection mask compiled & probed (0x000001010100014FULL). */                                  // | || [O.3] DOC_EFF   ||
#define OMNI_C_CAP_PROBE_EXP_EFF48 ((uint64_t)0x000001010100014FULL)                                                 // | || [O.3] PRB_EFF   ||
/** @brief Mask holding SIMD128+EXT+256+FMA+512+SCALABLE WITHOUT bit 6 OS_SAVE_OK (0x3F). */                         // | || [O.3] DOC_WNO   ||
#define OMNI_C_CAP_PROBE_ALLSIMD_NO_OS ((uint64_t)0x000000000000003FULL)                                             // | || [O.3] PRB_WNO   ||
/** @brief Expected mask after OS_SAVE_OK gate strips wide bits 2|4|5 (0x0B = 128+EXT+FMA). */                       // | || [O.3] DOC_WST   ||
#define OMNI_C_CAP_PROBE_STRIPPED_SIMD ((uint64_t)0x000000000000000BULL)                                             // | || [O.3] PRB_WST   ||
/** @brief Mask holding only SIMD_SCALABLE (bit 5) to verify 64B scalable SIMD rung. */                              // | || [O.3] DOC_SCL   ||
#define OMNI_C_CAP_PROBE_SCALABLE ((uint64_t)0x0000000000000020ULL)                                                  // | || [O.3] PRB_SCL   ||
/** @brief Mask holding only SIMD_128_EXT (bit 1) to verify 16B SIMD rung. */                                        // | || [O.3] DOC_S1E   ||
#define OMNI_C_CAP_PROBE_SIMD128_EXT ((uint64_t)0x0000000000000002ULL)                                               // | || [O.3] PRB_S1E   ||
/** @brief Out-of-range bit index (48) proving OOB bit predicates fail closed. */                                    // | || [O.3] DOC_OBB   ||
#define OMNI_C_CAP_OOB_BIT48 ((uint8_t)OMNI_U_CONST(48))                                                             // | || [O.3] OOB_B48   ||
/** @brief Out-of-range domain index (6) proving OOB domain predicates fail closed. */                               // | || [O.3] DOC_OBD   ||
#define OMNI_C_CAP_OOB_DOM6 ((uint8_t)OMNI_U_CONST(6))                                                               // | || [O.3] OOB_DM6   ||
/** @brief Expected operating envelope tier count in capabilities/envelope.h (4). */                                 // | || [O.3] DOC_EVC   ||
#define OMNI_C_CAP_EXP_ENV_COUNT OMNI_U_CONST(4)                                                                     // | || [O.3] ENVS_4    ||
/** @brief Expected packed omnicode_cap_envelope_t POD size in bytes (8). */                                         // | || [O.3] DOC_EVB   ||
#define OMNI_C_CAP_EXP_ENV_BYTES OMNI_U_CONST(8)                                                                     // | || [O.3] ENV_8B    ||
/** @brief Expected packed omnicode_cap_envelope_cfg_t POD size in bytes (12). */                                    // | || [O.3] DOC_ECB   ||
#define OMNI_C_CAP_EXP_ENV_CFG_BYTES OMNI_U_CONST(12)                                                                // | || [O.3] ECFG_12B  ||
/** @brief Expected canonical Zero-Brick desktop RAM reserve floor in MiB (3072). */                                 // | || [O.3] DOC_ERM   ||
#define OMNI_C_CAP_EXP_DESKTOP_RAM OMNI_U_CONST(3072)                                                                // | || [O.3] DRAM_3072 ||
/** @brief Named signed negative-2 triad return (-2) for zero-magic Block 3 checks. */                               // | || [O.3] DOC_TN2   ||
#define OMNI_C_CAP_TRIAD_NEG2 (-2)                                                                                   // | || [O.3] TRD_N2    ||
/** @brief Custom desktop RAM reserve valve override (4096 MiB) for policy testing. */                               // | || [O.3] DOC_CRM   ||
#define OMNI_C_CAP_CUST_RAM_MIB ((uint16_t)OMNI_U_CONST(4096))                                                       // | || [O.3] CRAM_4096 ||
/** @brief Custom display VRAM reserve valve override (512 MiB) for policy testing. */                               // | || [O.3] DOC_CVM   ||
#define OMNI_C_CAP_CUST_VRAM_MIB ((uint16_t)OMNI_U_CONST(512))                                                       // | || [O.3] CVRM_512  ||
/** @brief Expected usable RAM for Inspiron 16 (15672 - 4096 = 11576 MiB). */                                        // | || [O.3] DOC_CUR   ||
#define OMNI_C_CAP_CUST_USABLE_RAM ((uint32_t)OMNI_U_CONST(11576))                                                   // | || [O.3] URAM_11K  ||
/** @brief Expected usable VRAM for Inspiron 16 (1737 - 512 = 1225 MiB). */                                          // | || [O.3] DOC_CUV   ||
#define OMNI_C_CAP_CUST_USABLE_VRAM ((uint32_t)OMNI_U_CONST(1225))                                                   // | || [O.3] UVRM_1225 ||
/** @brief Expected packed omnicode_hal_bus_descriptor_t POD size in bytes (64). */                                  // | || [O.3] DOC_BDB   ||
#define OMNI_C_CAP_EXP_BUS_DESC_BYTES OMNI_U_CONST(64)                                                               // | || [O.3] BDESC_64B ||
/** @brief Expected packed omnicode_cap_bus_cfg_t POD size in bytes (12). */                                         // | || [O.3] DOC_BCB   ||
#define OMNI_C_CAP_EXP_BUS_CFG_BYTES OMNI_U_CONST(12)                                                                // | || [O.3] BCFG_12B  ||
/** @brief Expected packed omnicode_hal_surface_row_t POD size in bytes (16). */                                     // | || [O.3] DOC_BRB   ||
#define OMNI_C_CAP_EXP_BUS_ROW_BYTES OMNI_U_CONST(16)                                                                // | || [O.3] BROW_16B  ||
/** @brief Expected packed omnicode_cap_bus_table_t POD size in bytes (120). */                                      // | || [O.3] DOC_BTB   ||
#define OMNI_C_CAP_EXP_BUS_TBL_BYTES OMNI_U_CONST(120)                                                               // | || [O.3] BTBL_120B ||
/** @brief Expected disjoint HAL peripheral surface count (7). */                                                    // | || [O.3] DOC_BSF   ||
#define OMNI_C_CAP_EXP_BUS_SURFS OMNI_U_CONST(7)                                                                     // | || [O.3] BSURF_7   ||
/** @brief Expected active low HAL readiness bit count (16). */                                                      // | || [O.3] DOC_BBT   ||
#define OMNI_C_CAP_EXP_BUS_BITS OMNI_U_CONST(16)                                                                     // | || [O.3] BBITS_16  ||
/** @brief Expected 7-surface ready summary mask (0x7F). */                                                          // | || [O.3] DOC_BSM   ||
#define OMNI_C_CAP_EXP_BUS_SMASK OMNI_U_CONST(0x7F)                                                                  // | || [O.3] BSMK_7F   ||
/** @brief Expected exhaustive 16-bit HAL capability union mask (0xFFFF). */                                         // | || [O.3] DOC_BM16  ||
#define OMNI_C_CAP_EXP_BUS_MASK16 OMNI_U_CONST(0xFFFF)                                                               // | || [O.3] BM16_FFFF ||
/** @brief Out-of-range HAL bit index (16) proving OOB surface lookup fails closed. */                               // | || [O.3] DOC_OB16  ||
#define OMNI_C_CAP_OOB_BIT16 ((uint8_t)OMNI_U_CONST(16))                                                             // | || [O.3] OOB_B16   ||
/** @brief Out-of-range FaithNet rung (5) proving OOB rung validation fails closed. */                               // | || [O.3] DOC_OR5   ||
#define OMNI_C_CAP_OOB_RUNG5 ((uint8_t)OMNI_U_CONST(5))                                                              // | || [O.3] OOB_R5    ||
/** @brief Out-of-range viewport columns (60) proving pacer/view clamp rejects narrow views. */                      // | || [O.3] DOC_VBC   ||
#define OMNI_C_CAP_VIEW_BAD_COLS ((uint16_t)OMNI_U_CONST(60))                                                        // | || [O.3] VBAD_60   ||
/** @brief Out-of-range viewport rows (12) proving pacer/view clamp rejects short views. */                          // | || [O.3] DOC_VBR   ||
#define OMNI_C_CAP_VIEW_BAD_ROWS ((uint16_t)OMNI_U_CONST(12))                                                        // | || [O.3] VBAD_12   ||
/** @brief Rung 1 FaithNet carrier mask holding UART_SLIP (0x0400). */                                               // | || [O.3] DOC_PR1   ||
#define OMNI_C_CAP_PROBE_RUNG1_MASK ((uint64_t)0x00000400ULL)                                                        // | || [O.3] PRB_RNG1  ||
/** @brief Rung 2 FaithNet carrier mask holding HOST_IN_WAITING | UART_SLIP (0x8400). */                             // | || [O.3] DOC_PR2   ||
#define OMNI_C_CAP_PROBE_RUNG2_MASK ((uint64_t)0x00008400ULL)                                                        // | || [O.3] PRB_RNG2  ||
/** @brief Rung 3 FaithNet carrier mask holding WIFI_ZEROBRICK | HOST | UART (0x8C00). */                            // | || [O.3] DOC_PR3   ||
#define OMNI_C_CAP_PROBE_RUNG3_MASK ((uint64_t)0x00008C00ULL)                                                        // | || [O.3] PRB_RNG3  ||
/** @brief Raw out-of-range provenance integer (99) for invalid 2-bit source traps. */                               // | || [O.3] DOC_BSR   ||
#define OMNI_C_CAP_BAD_SRC_RAW 99                                                                                    // | || [O.3] BAD_SRC99 ||
/** @brief Expected packed omnicode_body_capabilities_t POD size in bytes (128). */                                  // | || [O.3] DOC_PBB   ||
#define OMNI_C_CAP_EXP_BODY_BYTES OMNI_U_CONST(128)                                                                  // | || [O.3] BODY_128B ||
/** @brief Expected natural alignment of omnicode_body_capabilities_t in bytes (8). */                               // | || [O.3] DOC_PBA   ||
#define OMNI_C_CAP_EXP_BODY_ALIGN OMNI_U_CONST(8)                                                                    // | || [O.3] BALN_8B   ||
/** @brief Expected packed omnicode_cap_probe_cfg_t POD size in bytes (12). */                                       // | || [O.3] DOC_PCB   ||
#define OMNI_C_CAP_EXP_PROBE_CFG_BYTES OMNI_U_CONST(12)                                                              // | || [O.3] PCFG_12B  ||
/** @brief Expected packed omnicode_cap_isa_profile_row_t POD size in bytes (16). */                                 // | || [O.3] DOC_PRB   ||
#define OMNI_C_CAP_EXP_ISA_ROW_BYTES OMNI_U_CONST(16)                                                                // | || [O.3] IROW_16B  ||
/** @brief Expected packed omnicode_cap_probe_table_t POD size in bytes (120). */                                    // | || [O.3] DOC_PTB   ||
#define OMNI_C_CAP_EXP_PROBE_TBL_BYTES OMNI_U_CONST(120)                                                             // | || [O.3] PTBL_120B ||
/** @brief Expected bounded ISA baseline profile count in capabilities/probe.h (7). */                               // | || [O.3] DOC_PIS   ||
#define OMNI_C_CAP_EXP_ISA_COUNT OMNI_U_CONST(7)                                                                     // | || [O.3] ISAS_7    ||
/** @brief Expected Floor 4B OMNI05LM boot-handoff capability word export size (8 B). */                             // | || [O.3] DOC_PHB   ||
#define OMNI_C_CAP_EXP_HND_BYTES OMNI_U_CONST(8)                                                                     // | || [O.3] HND_8B    ||
/** @brief Expected Floor 4B OMNI05LM boot-handoff capability word offset (+24 B). */                                // | || [O.3] DOC_PHO   ||
#define OMNI_C_CAP_EXP_HND_OFFSET OMNI_U_CONST(24)                                                                   // | || [O.3] HND_OFF24 ||
/** @brief Expected Inspiron 16 Tier 1 Balanced effective mask48 (VAES_WIDE bit 20 shed). */                         // | || [O.3] DOC_IB1   ||
#define OMNI_C_CAP_INSP_BALANCED_MASK48 ((uint64_t)0x00005767F3A7FFCFULL)                                            // | || [O.3] INSP_T1M  ||
/** @brief Complementary keep-mask stripping all SIMD bits for Tier 0 Survival scalar checks. */                     // | || [O.3] DOC_IBK   ||
#define OMNI_C_CAP_SCALAR_KEEP_MASK (~OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64)                                            // | || [O.3] INSP_T0K  ||
/** @brief Expected Inspiron 16 Tier 0 Survival scalar mask48 (all SIMD bits shed). */                               // | || [O.3] DOC_IB0   ||
#define OMNI_C_CAP_INSP_SCALAR_MASK48 (OMNI_CAP_PROBE_INSPIRON_MASK48 & OMNI_C_CAP_SCALAR_KEEP_MASK)                 // | || [O.3] INSP_T0M  ||
/** @brief Expected pointer bit width for 32-bit x86/ARM/RV32 rejection check (32). */                               // | || [O.3] DOC_P32   ||
#define OMNI_C_CAP_PTR32_BITS ((uint8_t)OMNI_TARGET_PTR_ABS_MIN)                                                     // | || [O.3] PTR_32B   ||
/** @brief Expected pointer bit width for 64-bit x86_64/AArch64/RV64 checks (64). */                                 // | || [O.3] DOC_P64   ||
#define OMNI_C_CAP_PTR64_BITS ((uint8_t)OMNI_TARGET_PTR_ABS_MAX)                                                     // | || [O.3] PTR_64B   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 VERDICT ]---------------------------------------+ || [O.4] VERDICT   ||
// || | DOC: WHAT - Defines omnicode_c_cap_verdict (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT) for DAR suites.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns driver return codes 1:1 with Track 0 Twin-Rail -SI control states without magic integers.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Returned by B.1..B.4 suites and gated through Block 4 A.3 c_cap_triad_gate() ahead of main() exit.  | || [O.4] DOC_HOW   ||
/** @brief Quad-state -SI verdict enum for standalone Floor 4A C/C++ capabilities driver. */                         // | || [O.4] DOC_VRD   ||
enum omnicode_c_cap_verdict {                                                                                        // | || [O.4] EN_VRD    ||
  OMNI_CCAP_PROCEED = 1,   /**< +1:PROCEED: All 48b, 6-dom, CapSet & Flight Card checks clear. */                    // | || [+1] PROCEED    ||
  OMNI_CCAP_AWAIT = 0,     /**< 0:AWAIT: Fallback, narrow mode, or W^X hold rested cleanly. */                       // | || [0] AWAIT       ||
  OMNI_CCAP_ROLLBACK = -1, /**< -1:ROLLBACK: Mask, domain, CapSet, SIMD, or canary check failed. */                  // | || [-1] ROLLBACK   ||
  OMNI_CCAP_HALT = -2      /**< NULL:HALT (-2): Static ABI pin or self-audit tripwire failed. */                     // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sweeps all 48 capability flags, six 8-bit families, OS vector-save locks, and 24-byte  : || [O.5] HUMAN     ||
// ||   :   CapSet rules across six C and C++ standards before printing a single crisp PASS line for CTest.             : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Standalone hosted Floor 4A Leaf 0 witness verifying once-guard parity,  : || [O.5] ENGINE    ||
// ||   :   8B/20B/24B PODs, Null-Sink Dominance, canary non-mutation, OS_SAVE_OK stripping & 8..64B SIMD rungs.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | hosted_stdio=true | zero_heap=true | standalone_floor4=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true                                          : || [O.6] POSTURE+  ||
// ||   : Standalone Leaf 0 intake, O.3 vectors & T4 verdict enum locked; yielding cleanly across OPENING --> BODY.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4 Standalone Floor 4A DAR Test Suites     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Always Pass | [B.2] Never Fail | [B.3] Invariants | [B.4] Emergence | [B.5] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Standalone Floor 4A DAR Suites (B.0 -> B.1..B.5 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Section 1 Always Pass : Leaves 0..3 self_audit, is_ready, clarity & 20B Flight Cards (0x0F). | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Section 2 Never Fail  : Leaves 0..3 inversions, hi16/<5% heat, guest CSR, @-7 0xF8 & canary. | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Section 3 Invariants  : 48b/6-dom, 4 envs, 7 HAL surfs, 7 ISA LUTs & Inspiron 16 synthesis.  | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Section 4 Emergence   : 24B CapSet, 64B Bus, 128B Body, 5-CSR bind, 8B handoff & 120B tbls.  | || [B.0] COG_4     ||
// || | - [B.5] {Circle}   Dual WHY & Contract   : Z=-1 stewardship summary & 6-key @body_contract (subsystems=4).      | || [B.0] COG_5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Section 1 Always Pass - Leaf 0 Readiness, Clarity & 20B Flight Card | Z=0 ALWAYS_PASS ]-------+ || [B.1] ALWAYS    ||
// || | DOC: WHAT - Verifies Leaf 0 self_audit, is_ready aliases, macro_clarity, audit_verdict & 20B Flight Card fields.| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms nominal Floor 4A Leaf 0 baton 0x01 and Twin-Rail execution clear before fault tests run.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls execute(&nom, &out_cfg, &out_src, &card) and checks every emitted 20B Flight Card field.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Section 1 Always-Pass Nominal Floor 4A Leaf 0 Readiness & Flight Card Suite ]---------------------- | || [B.1.1] NOMINAL ||
/** @brief Section 1: Verify Leaves 0..3 self_audit, is_ready, clarity, status & 20B Cards. */                       // | || [B.1] DOC_S1    ||
OMNI_NODISCARD static inline enum omnicode_c_cap_verdict                                                             // | || [B.1] FN_S1_T   ||
c_cap_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                         // | || [B.1] FN_S1     ||
  const omnicode_cap_types_cfg_t nom = omni_cap_types_fallback_cfg();                                                // | || [B.1] S1_NOM    ||
  const omnicode_cap_envelope_cfg_t e_nom = omni_cap_envelope_fallback_cfg();                                        // | || [B.1] S1_ENOM   ||
  const omnicode_cap_bus_cfg_t b_nom = omni_cap_bus_fallback_cfg();                                                  // | || [B.1] S1_BNOM   ||
  const omnicode_cap_probe_cfg_t p_nom = omni_cap_probe_fallback_cfg();                                              // | || [B.1] S1_PNOM   ||
  omnicode_cap_types_cfg_t out_cfg = omni_cap_types_default_cfg();                                                   // | || [B.1] S1_OCF    ||
  omnicode_cap_types_source_t out_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [B.1] S1_OSR    ||
  omnicode_cap_types_flight_card_t card;                                                                             // | || [B.1] S1_CRD    ||
  omnicode_cap_envelope_cfg_t e_out_cfg = omni_cap_envelope_default_cfg();                                           // | || [B.1] S1_EOCF   ||
  omnicode_cap_envelope_source_t e_out_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                         // | || [B.1] S1_EOSR   ||
  omnicode_cap_envelope_flight_card_t e_card;                                                                        // | || [B.1] S1_ECRD   ||
  omnicode_cap_bus_cfg_t b_out_cfg = omni_cap_bus_default_cfg();                                                     // | || [B.1] S1_BOCF   ||
  omnicode_cap_bus_source_t b_out_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                   // | || [B.1] S1_BOSR   ||
  omnicode_cap_bus_flight_card_t b_card;                                                                             // | || [B.1] S1_BCRD   ||
  omnicode_cap_probe_cfg_t p_out_cfg = omni_cap_probe_default_cfg();                                                 // | || [B.1] S1_POCF   ||
  omnicode_cap_probe_source_t p_out_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                               // | || [B.1] S1_POSR   ||
  omnicode_cap_probe_flight_card_t p_card;                                                                           // | || [B.1] S1_PCRD   ||
  if (!omni_cap_types_self_audit() || !omni_cap_types_is_ready()                                                     // | || [B.1] S1_AUD1   ||
      || !omni_capabilities_types_is_ready() || !omni_cap_envelope_self_audit()                                      // | || [B.1] S1_AUD2   ||
      || !omni_cap_envelope_is_ready() || !omni_capabilities_envelope_is_ready()                                     // | || [B.1] S1_AUD3   ||
      || !omni_cap_bus_self_audit() || !omni_cap_bus_is_ready()                                                      // | || [B.1] S1_AUD4   ||
      || !omni_capabilities_bus_is_ready() || !omni_cap_probe_self_audit()                                           // | || [B.1] S1_AUD5   ||
      || !omni_cap_probe_is_ready() || !omni_capabilities_probe_is_ready()) {                                        // | || [B.1] S1_AUD6   ||
    return OMNI_CCAP_HALT;                                                                                           // | || [B.1] S1_RAU    ||
  }                                                                                                                  // | || [B.1] S1_EAU    ||
  if ((omni_cap_types_macro_clarity() != OMNI_CAP_TYPES_CPI_CLEAR)                                                   // | || [B.1] S1_FC1    ||
      || (omni_cap_types_audit_verdict(&nom) != OMNI_CAP_TYPES_PROCEED)                                              // | || [B.1] S1_FC2    ||
      || (omni_cap_types_execute(&nom, &out_cfg, &out_src, &card) != OMNI_CAP_TYPES_PROCEED)                         // | || [B.1] S1_FC3    ||
      || (out_src != OMNI_CAP_TYPES_SRC_DATA) || (card.commit_ok != OMNI_C_CAP_FLAG_ONE)                             // | || [B.1] S1_FC4    ||
      || (card.baton_mask != (uint8_t)OMNI_CAP_TYPES_BATON_BIT)                                                      // | || [B.1] S1_FC5    ||
      || (card.interface_rev != (uint32_t)OMNI_C_CAP_TEST_REV)                                                       // | || [B.1] S1_FC6    ||
      || (card.feature_bits != (uint16_t)OMNI_C_CAP_EXP_BITS)                                                        // | || [B.1] S1_FC7    ||
      || (card.domain_count != (uint8_t)OMNI_C_CAP_EXP_DOMAINS)                                                      // | || [B.1] S1_FC8    ||
      || (card.cap_set_bytes != (uint8_t)OMNI_C_CAP_EXP_SET_BYTES)                                                   // | || [B.1] S1_FC9    ||
      || (card.upstream_mask != (uint8_t)OMNI_PRELUDE_ACTIVE_MASK)                                                   // | || [B.1] S1_FCA    ||
      || (card.macro_cpi != (int8_t)OMNI_CAP_TYPES_CPI_CLEAR)                                                        // | || [B.1] S1_FCB    ||
      || (card.micro_si != (int8_t)OMNI_CAP_TYPES_PROCEED)                                                           // | || [B.1] S1_FCC    ||
      || (card.final_t4 != (int8_t)OMNI_CAP_TYPES_PROCEED)) {                                                        // | || [B.1] S1_FCD    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.1] S1_RFC    ||
  }                                                                                                                  // | || [B.1] S1_EFC    ||
  if ((omni_cap_envelope_macro_clarity() != OMNI_CAP_ENVELOPE_CPI_CLEAR)                                             // | || [B.1] S1_EF1    ||
      || (omni_cap_envelope_audit_verdict(&e_nom) != OMNI_CAP_ENVELOPE_PROCEED)                                      // | || [B.1] S1_EF2    ||
      || (omni_cap_envelope_execute(&e_nom, &e_out_cfg, &e_out_src, &e_card)                                         // | || [B.1] S1_EF3A   ||
          != OMNI_CAP_ENVELOPE_PROCEED)                                                                              // | || [B.1] S1_EF3B   ||
      || (e_out_src != OMNI_CAP_ENVELOPE_SRC_DATA)                                                                   // | || [B.1] S1_EF4A   ||
      || (e_card.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.1] S1_EF4B   ||
      || (e_card.baton_mask != (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK)                                                // | || [B.1] S1_EF5    ||
      || (e_card.interface_rev != (uint32_t)OMNI_C_CAP_TEST_REV)                                                     // | || [B.1] S1_EF6    ||
      || (e_card.desktop_ram_reserve_mib != (uint16_t)OMNI_C_CAP_EXP_DESKTOP_RAM)                                    // | || [B.1] S1_EF7    ||
      || (e_card.envelope_count != (uint8_t)OMNI_C_CAP_EXP_ENV_COUNT)                                                // | || [B.1] S1_EF8    ||
      || (e_card.envelope_bytes != (uint8_t)OMNI_C_CAP_EXP_ENV_BYTES)                                                // | || [B.1] S1_EF9    ||
      || (e_card.upstream_mask != (uint8_t)OMNI_CAP_TYPES_BATON_MASK)                                                // | || [B.1] S1_EFA    ||
      || (e_card.macro_cpi != (int8_t)OMNI_CAP_ENVELOPE_CPI_CLEAR)                                                   // | || [B.1] S1_EFB    ||
      || (e_card.micro_si != (int8_t)OMNI_CAP_ENVELOPE_PROCEED)                                                      // | || [B.1] S1_EFC2   ||
      || (e_card.final_t4 != (int8_t)OMNI_CAP_ENVELOPE_PROCEED)) {                                                   // | || [B.1] S1_EFD    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.1] S1_REFC   ||
  }                                                                                                                  // | || [B.1] S1_EEFC   ||
  if ((omni_cap_bus_macro_clarity() != OMNI_CAP_BUS_CPI_CLEAR)                                                       // | || [B.1] S1_BF1    ||
      || (omni_cap_bus_audit_verdict(&b_nom) != OMNI_CAP_BUS_PROCEED)                                                // | || [B.1] S1_BF2    ||
      || (omni_cap_bus_execute(&b_nom, &b_out_cfg, &b_out_src, &b_card)                                              // | || [B.1] S1_BF3A   ||
          != OMNI_CAP_BUS_PROCEED)                                                                                   // | || [B.1] S1_BF3B   ||
      || (b_out_src != OMNI_CAP_BUS_SRC_DATA)                                                                        // | || [B.1] S1_BF4A   ||
      || (b_card.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.1] S1_BF4B   ||
      || (b_card.baton_mask != (uint8_t)OMNI_CAP_BUS_BATON_MASK)                                                     // | || [B.1] S1_BF5    ||
      || (b_card.interface_rev != (uint32_t)OMNI_C_CAP_TEST_REV)                                                     // | || [B.1] S1_BF6    ||
      || (b_card.valid_cap_mask16 != (uint16_t)OMNI_C_CAP_EXP_BUS_MASK16)                                            // | || [B.1] S1_BF7    ||
      || (b_card.surface_count != (uint8_t)OMNI_C_CAP_EXP_BUS_SURFS)                                                 // | || [B.1] S1_BF8    ||
      || (b_card.desc_bytes != (uint8_t)OMNI_C_CAP_EXP_BUS_DESC_BYTES)                                               // | || [B.1] S1_BF9    ||
      || (b_card.upstream_mask != (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK)                                             // | || [B.1] S1_BFA    ||
      || (b_card.macro_cpi != (int8_t)OMNI_CAP_BUS_CPI_CLEAR)                                                        // | || [B.1] S1_BFB    ||
      || (b_card.micro_si != (int8_t)OMNI_CAP_BUS_PROCEED)                                                           // | || [B.1] S1_BFC    ||
      || (b_card.final_t4 != (int8_t)OMNI_CAP_BUS_PROCEED)                                                           // | || [B.1] S1_BFD    ||
      || (omni_cap_bus_protocol_status(&b_nom) != OMNI_CAP_BUS_PROCEED)                                              // | || [B.1] S1_BP1    ||
      || (omni_cap_bus_protocol_status((const omnicode_cap_bus_cfg_t *)OMNI_NULL)                                    // | || [B.1] S1_BP2A   ||
          != OMNI_CAP_BUS_AWAIT)) {                                                                                  // | || [B.1] S1_BP2B   ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.1] S1_RBFC   ||
  }                                                                                                                  // | || [B.1] S1_EBFC   ||
  if ((omni_cap_probe_macro_clarity() != OMNI_CAP_PROBE_CPI_CLEAR)                                                   // | || [B.1] S1_PF1    ||
      || (omni_cap_probe_audit_verdict(&p_nom) != OMNI_CAP_PROBE_PROCEED)                                            // | || [B.1] S1_PF2    ||
      || (omni_cap_probe_protocol_status(&p_nom) != OMNI_CAP_PROBE_PROCEED)                                          // | || [B.1] S1_PF2B   ||
      || (omni_cap_probe_protocol_status((const omnicode_cap_probe_cfg_t *)OMNI_NULL)                                // | || [B.1] S1_PF2C   ||
          != OMNI_CAP_PROBE_AWAIT)                                                                                   // | || [B.1] S1_PF2D   ||
      || (omni_cap_probe_execute(&p_nom, &p_out_cfg, &p_out_src, &p_card)                                            // | || [B.1] S1_PF3A   ||
          != OMNI_CAP_PROBE_PROCEED)                                                                                 // | || [B.1] S1_PF3B   ||
      || (p_out_src != OMNI_CAP_PROBE_SRC_DATA)                                                                      // | || [B.1] S1_PF4A   ||
      || (p_card.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.1] S1_PF4B   ||
      || (p_card.baton_mask != (uint8_t)OMNI_CAP_PROBE_BATON_MASK)                                                   // | || [B.1] S1_PF5    ||
      || (p_card.interface_rev != (uint32_t)OMNI_C_CAP_TEST_REV)                                                     // | || [B.1] S1_PF6    ||
      || (p_card.body_cap_bytes != (uint16_t)OMNI_C_CAP_EXP_BODY_BYTES)                                              // | || [B.1] S1_PF7    ||
      || (p_card.isa_profile_count != (uint8_t)OMNI_C_CAP_EXP_ISA_COUNT)                                             // | || [B.1] S1_PF8    ||
      || (p_card.handoff_cap_bytes != (uint8_t)OMNI_C_CAP_EXP_HND_BYTES)                                             // | || [B.1] S1_PF9    ||
      || (p_card.upstream_mask != (uint8_t)OMNI_CAP_BUS_BATON_MASK)                                                  // | || [B.1] S1_PFA    ||
      || (p_card.macro_cpi != (int8_t)OMNI_CAP_PROBE_CPI_CLEAR)                                                      // | || [B.1] S1_PFB    ||
      || (p_card.micro_si != (int8_t)OMNI_CAP_PROBE_PROCEED)                                                         // | || [B.1] S1_PFC    ||
      || (p_card.final_t4 != (int8_t)OMNI_CAP_PROBE_PROCEED)) {                                                      // | || [B.1] S1_PFD    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.1] S1_RPFC   ||
  }                                                                                                                  // | || [B.1] S1_EPFC   ||
  return OMNI_CCAP_PROCEED;                                                                                        // ==| || [B.1] S1_OK     ||
}                                                                                                                    // | || [B.1] END_S1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Section 2 Never Fail - Adversarial Inversions & Null-Sink Dominance | Z=0 NEVER_FAIL ]------+ || [B.2] NEVER     ||
// || | DOC: WHAT - Inverts void/no-RSV_LOCK (-2/0xF3), stale/corridor/pad (-1/0xF9), narrow/fallback (0/0xF5) & sinks. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Null-Sink Dominance (HALT beats NULL sink) and zero canary mutation on refused calls.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises validate_cfg, resolve_cfg, flight_card, execute, cap_set_build & fault_sentinel on stack. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Section 2 Adversarial Policy Faults, DAR Codes & Null-Sink Dominance Suite ]----------------------- | || [B.2.1] FAULTS  ||
/** @brief Section 2: Invert poison/corridor/narrow configs & verify Null-Sink HALT dominance. */                    // | || [B.2] DOC_S2    ||
OMNI_NODISCARD static inline enum omnicode_c_cap_verdict                                                             // | || [B.2] FN_S2_T   ||
c_cap_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                          // | || [B.2] FN_S2     ||
  const omnicode_cap_types_cfg_t nom = omni_cap_types_fallback_cfg();                                                // | || [B.2] S2_NOM    ||
  omnicode_cap_types_cfg_t v_void = nom;                                                                             // | || [B.2] S2_VVD    ||
  omnicode_cap_types_cfg_t v_norsv = nom;                                                                            // | || [B.2] S2_VNR    ||
  omnicode_cap_types_cfg_t v_stale = nom;                                                                            // | || [B.2] S2_VST    ||
  omnicode_cap_types_cfg_t v_himod = nom;                                                                            // | || [B.2] S2_VHM    ||
  omnicode_cap_types_cfg_t v_bbool = nom;                                                                            // | || [B.2] S2_VBB    ||
  omnicode_cap_types_cfg_t v_bdom = nom;                                                                             // | || [B.2] S2_VBD    ||
  omnicode_cap_types_cfg_t v_bpad = nom;                                                                             // | || [B.2] S2_VBP    ||
  omnicode_cap_types_cfg_t v_nrw = nom;                                                                              // | || [B.2] S2_VNW    ||
  omnicode_cap_types_cfg_t cny_cfg = nom;                                                                            // | || [B.2] S2_CNY    ||
  omnicode_cap_types_source_t src = OMNI_CAP_TYPES_SRC_DATA;                                                         // | || [B.2] S2_SRC    ||
  omnicode_cap_types_flight_card_t crd;                                                                              // | || [B.2] S2_CRD    ||
  omnicode_cap_set_t cny_set;                                                                                        // | || [B.2] S2_SET    ||
  v_void.interface_rev = OMNI_CAP_TYPES_VOID_U16;                                                                    // | || [B.2] MK_VD     ||
  v_norsv.mode_mask = OMNI_CAP_TYPES_POISON_NO_RSV_LOCK;                                                             // | || [B.2] MK_NR     ||
  v_stale.interface_rev = OMNI_CAP_TYPES_STALE_REV4;                                                                 // | || [B.2] MK_ST     ||
  v_himod.mode_mask = OMNI_CAP_TYPES_POISON_HIGH_MODE;                                                               // | || [B.2] MK_HM     ||
  v_bbool.require_wx_bit = OMNI_CAP_TYPES_BAD_BOOL_FLAG;                                                             // | || [B.2] MK_BB     ||
  v_bdom.domain_count = OMNI_CAP_TYPES_BAD_DOM_COUNT;                                                                // | || [B.2] MK_BD     ||
  v_bpad.reserved_pad = OMNI_CAP_TYPES_BAD_PAD_BYTE;                                                                 // | || [B.2] MK_BP     ||
  v_nrw.mode_mask = OMNI_CAP_TYPES_NARROWED_MODE;                                                                    // | || [B.2] MK_NW     ||
  cny_cfg.interface_rev = OMNI_CAP_TYPES_CANARY_REV;                                                                 // | || [B.2] MK_CN     ||
  cny_set.compiled_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                               // | || [B.2] MK_S1     ||
  cny_set.probed_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                                 // | || [B.2] MK_S2     ||
  cny_set.effective_mask48 = OMNI_CAP_TYPES_CANARY_U64;                                                              // | || [B.2] MK_S3     ||
  if ((omni_cap_types_validate_cfg(&v_void) != OMNI_CAP_TYPES_HALT)                                                  // | || [B.2] VL_1      ||
      || (omni_cap_types_validate_cfg(&v_norsv) != OMNI_CAP_TYPES_HALT)                                              // | || [B.2] VL_2      ||
      || (omni_cap_types_validate_cfg(&v_stale) != OMNI_CAP_TYPES_ROLLBACK)                                          // | || [B.2] VL_3      ||
      || (omni_cap_types_validate_cfg(&v_himod) != OMNI_CAP_TYPES_ROLLBACK)                                          // | || [B.2] VL_4      ||
      || (omni_cap_types_validate_cfg(&v_bbool) != OMNI_CAP_TYPES_ROLLBACK)                                          // | || [B.2] VL_5      ||
      || (omni_cap_types_validate_cfg(&v_bdom) != OMNI_CAP_TYPES_ROLLBACK)                                           // | || [B.2] VL_6      ||
      || (omni_cap_types_validate_cfg(&v_bpad) != OMNI_CAP_TYPES_ROLLBACK)                                           // | || [B.2] VL_7      ||
      || (omni_cap_types_validate_cfg(&v_nrw) != OMNI_CAP_TYPES_AWAIT)                                               // | || [B.2] VL_8      ||
      || (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_PROCEED) != (uint8_t)OMNI_SENTINEL_PROCEED)                   // | || [B.2] FS_1      ||
      || (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_AWAIT) != (uint8_t)OMNI_SENTINEL_AWAIT)                       // | || [B.2] FS_2      ||
      || (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_ROLLBACK) != (uint8_t)OMNI_TRAP_BOUNDS)                       // | || [B.2] FS_3      ||
      || (omni_cap_types_fault_sentinel(OMNI_CAP_TYPES_HALT) != (uint8_t)OMNI_SENTINEL_HALT)) {                      // | || [B.2] FS_4      ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.2] R_VL      ||
  }                                                                                                                  // | || [B.2] E_VL      ||
  if ((omni_cap_types_resolve_cfg(&v_norsv, (omnicode_cap_types_cfg_t *)OMNI_NULL, &src)                             // | || [B.2] DM_1A     ||
       != OMNI_CAP_TYPES_HALT)                                                                                       // | || [B.2] DM_1B     ||
      || (omni_cap_types_flight_card(&v_void, (omnicode_cap_types_flight_card_t *)OMNI_NULL)                         // | || [B.2] DM_2A     ||
          != OMNI_CAP_TYPES_HALT)                                                                                    // | || [B.2] DM_2B     ||
      || (omni_cap_types_flight_card(&nom, (omnicode_cap_types_flight_card_t *)OMNI_NULL)                            // | || [B.2] DM_3A     ||
          != OMNI_CAP_TYPES_ROLLBACK)                                                                                // | || [B.2] DM_3B     ||
      || (omni_cap_types_execute(&v_norsv, (omnicode_cap_types_cfg_t *)OMNI_NULL, &src, &crd)                        // | || [B.2] DM_4A     ||
          != OMNI_CAP_TYPES_HALT)                                                                                    // | || [B.2] DM_4B     ||
      || (crd.commit_ok != OMNI_C_CAP_FLAG_ZERO) || (crd.baton_mask != OMNI_C_CAP_FLAG_ZERO)                         // | || [B.2] DM_4C     ||
      || (crd.final_t4 != (int8_t)OMNI_CAP_TYPES_HALT)                                                               // | || [B.2] DM_4D     ||
      || (omni_cap_types_execute(&nom, (omnicode_cap_types_cfg_t *)OMNI_NULL, &src, &crd)                            // | || [B.2] DM_5A     ||
          != OMNI_CAP_TYPES_ROLLBACK)                                                                                // | || [B.2] DM_5B     ||
      || (omni_cap_types_execute(&v_stale, &cny_cfg, &src, &crd) != OMNI_CAP_TYPES_ROLLBACK)                         // | || [B.2] DM_6      ||
      || (cny_cfg.interface_rev != OMNI_CAP_TYPES_CANARY_REV)                                                        // | || [B.2] DM_CNY    ||
      || (omni_cap_types_execute((const omnicode_cap_types_cfg_t *)OMNI_NULL, &cny_cfg, &src, &crd)                  // | || [B.2] DM_7A     ||
          != OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [B.2] DM_7B     ||
      || (crd.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                      // | || [B.2] DM_7C1    ||
      || (crd.baton_mask != (uint8_t)OMNI_CAP_TYPES_BATON_BIT)                                                       // | || [B.2] DM_7C2    ||
      || (omni_cap_set_build(OMNI_C_CAP_PROBE_COMP48, OMNI_C_CAP_PROBE_PRB48, &v_void,                               // | || [B.2] DM_8A     ||
                             (omnicode_cap_set_t *)OMNI_NULL) != OMNI_CAP_TYPES_HALT)                                // | || [B.2] DM_8B     ||
      || (omni_cap_set_build(OMNI_CAP_TYPES_PROBE_RSV_DIRTY, OMNI_C_CAP_PROBE_PRB48, &nom, &cny_set)                 // | || [B.2] DM_9A     ||
          != OMNI_CAP_TYPES_ROLLBACK)                                                                                // | || [B.2] DM_9B     ||
      || (cny_set.effective_mask48 != OMNI_CAP_TYPES_CANARY_U64)) {                                                  // | || [B.2] DM_9C     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.2] R_DM      ||
  }                                                                                                                  // | || [B.2] E_DM      ||
  {                                                                                                                  // | || [B.2] ENV_BLK   ||
    const omnicode_cap_envelope_cfg_t enom = omni_cap_envelope_fallback_cfg();                                       // | || [B.2] E_NOM     ||
    omnicode_cap_envelope_cfg_t e_vd = enom;                                                                         // | || [B.2] E_VD      ||
    omnicode_cap_envelope_cfg_t e_nl = enom;                                                                         // | || [B.2] E_NL      ||
    omnicode_cap_envelope_cfg_t e_st = enom;                                                                         // | || [B.2] E_ST      ||
    omnicode_cap_envelope_cfg_t e_hm = enom;                                                                         // | || [B.2] E_HM      ||
    omnicode_cap_envelope_cfg_t e_bt = enom;                                                                         // | || [B.2] E_BT      ||
    omnicode_cap_envelope_cfg_t e_fl = enom;                                                                         // | || [B.2] E_FL      ||
    omnicode_cap_envelope_cfg_t e_fh = enom;                                                                         // | || [B.2] E_FH      ||
    omnicode_cap_envelope_cfg_t e_bb = enom;                                                                         // | || [B.2] E_BB      ||
    omnicode_cap_envelope_cfg_t e_hd = enom;                                                                         // | || [B.2] E_HD      ||
    omnicode_cap_envelope_cfg_t e_dv = enom;                                                                         // | || [B.2] E_DV      ||
    omnicode_cap_envelope_cfg_t e_rm = enom;                                                                         // | || [B.2] E_RM      ||
    omnicode_cap_envelope_cfg_t e_vm = enom;                                                                         // | || [B.2] E_VM      ||
    omnicode_cap_envelope_cfg_t e_nw = enom;                                                                         // | || [B.2] E_NW      ||
    omnicode_cap_envelope_cfg_t e_rx = enom;                                                                         // | || [B.2] E_RX      ||
    omnicode_cap_envelope_cfg_t ecny = enom;                                                                         // | || [B.2] E_CNY     ||
    omnicode_cap_envelope_source_t esrc = OMNI_CAP_ENVELOPE_SRC_DATA;                                                // | || [B.2] E_SRC     ||
    omnicode_cap_envelope_flight_card_t ecrd;                                                                        // | || [B.2] E_CRD     ||
    omnicode_cap_envelope_t env_cny;                                                                                 // | || [B.2] E_EVK     ||
    omnicode_cap_envelope_t env_flt;                                                                                 // | || [B.2] E_EVF     ||
    omnicode_cap_set_t set_ok;                                                                                       // | || [B.2] E_SOK     ||
    e_vd.interface_rev = OMNI_CAP_ENVELOPE_VOID_U16;                                                                 // | || [B.2] ME_VD     ||
    e_nl.mode_mask = OMNI_CAP_ENVELOPE_POISON_NO_LOCK;                                                               // | || [B.2] ME_NL     ||
    e_st.interface_rev = OMNI_CAP_ENVELOPE_STALE_REV4;                                                               // | || [B.2] ME_ST     ||
    e_hm.mode_mask = OMNI_CAP_ENVELOPE_POISON_HIGH_MODE;                                                             // | || [B.2] ME_HM     ||
    e_bt.default_tier = OMNI_CAP_ENVELOPE_BAD_TIER;                                                                  // | || [B.2] ME_BT     ||
    e_fl.thermal_floor_pct = OMNI_CAP_ENVELOPE_BAD_FLOOR_LO;                                                         // | || [B.2] ME_FL     ||
    e_fh.thermal_floor_pct = OMNI_CAP_ENVELOPE_BAD_FLOOR_HI;                                                         // | || [B.2] ME_FH     ||
    e_bb.strict_thermal_trap = OMNI_CAP_ENVELOPE_BAD_BOOL;                                                           // | || [B.2] ME_BB     ||
    e_hd.headless_boot = OMNI_CAP_ENVELOPE_BAD_BOOL;                                                                 // | || [B.2] ME_HD     ||
    e_dv.display_vram_guard = OMNI_CAP_ENVELOPE_BAD_BOOL;                                                            // | || [B.2] ME_DV     ||
    e_rm.ram_reserve_mib = OMNI_CAP_ENVELOPE_BAD_RAM_LO;                                                             // | || [B.2] ME_RM     ||
    e_vm.vram_reserve_mib = OMNI_CAP_ENVELOPE_BAD_VRAM_HI;                                                           // | || [B.2] ME_VM     ||
    e_nw.mode_mask = OMNI_CAP_ENVELOPE_NARROWED_MODE;                                                                // | || [B.2] ME_NW     ||
    e_rx.strict_thermal_trap = OMNI_C_CAP_FLAG_ZERO;                                                                 // | || [B.2] ME_RX     ||
    ecny.interface_rev = OMNI_CAP_ENVELOPE_CANARY_REV;                                                               // | || [B.2] ME_CN     ||
    env_cny.tier_code = OMNI_CAP_ENVELOPE_CANARY_U8;                                                                 // | || [B.2] ME_K1     ||
    env_cny.thermal_headroom_pct = OMNI_CAP_ENVELOPE_CANARY_U8;                                                      // | || [B.2] ME_K2     ||
    env_cny.thermal_floor_pct = OMNI_CAP_ENVELOPE_CANARY_U8;                                                         // | || [B.2] ME_K3     ||
    env_cny.simd_max_bytes = OMNI_CAP_ENVELOPE_CANARY_U8;                                                            // | || [B.2] ME_K4     ||
    env_cny.ram_reserve_mib = OMNI_CAP_ENVELOPE_CANARY_REV;                                                          // | || [B.2] ME_K5     ||
    env_cny.vram_reserve_mib = OMNI_CAP_ENVELOPE_CANARY_REV;                                                         // | || [B.2] ME_K6     ||
    if ((omni_cap_envelope_validate_cfg(&e_vd) != OMNI_CAP_ENVELOPE_HALT)                                            // | || [B.2] EV_1      ||
        || (omni_cap_envelope_validate_cfg(&e_nl) != OMNI_CAP_ENVELOPE_HALT)                                         // | || [B.2] EV_2      ||
        || (omni_cap_envelope_validate_cfg(&e_st) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_3      ||
        || (omni_cap_envelope_validate_cfg(&e_hm) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_4      ||
        || (omni_cap_envelope_validate_cfg(&e_bt) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_5      ||
        || (omni_cap_envelope_validate_cfg(&e_fl) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_6      ||
        || (omni_cap_envelope_validate_cfg(&e_fh) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_7      ||
        || (omni_cap_envelope_validate_cfg(&e_bb) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_8      ||
        || (omni_cap_envelope_validate_cfg(&e_hd) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_9      ||
        || (omni_cap_envelope_validate_cfg(&e_dv) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_A      ||
        || (omni_cap_envelope_validate_cfg(&e_rm) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_B      ||
        || (omni_cap_envelope_validate_cfg(&e_vm) != OMNI_CAP_ENVELOPE_ROLLBACK)                                     // | || [B.2] EV_C      ||
        || (omni_cap_envelope_validate_cfg(&e_nw) != OMNI_CAP_ENVELOPE_AWAIT)                                        // | || [B.2] EV_D      ||
        || (omni_cap_envelope_validate_cfg(&e_rx) != OMNI_CAP_ENVELOPE_AWAIT)                                        // | || [B.2] EV_E      ||
        || (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_PROCEED)                                              // | || [B.2] EFS_1A    ||
            != (uint8_t)OMNI_SENTINEL_PROCEED)                                                                       // | || [B.2] EFS_1B    ||
        || (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_AWAIT)                                                // | || [B.2] EFS_2A    ||
            != (uint8_t)OMNI_SENTINEL_AWAIT)                                                                         // | || [B.2] EFS_2B    ||
        || (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_ROLLBACK)                                             // | || [B.2] EFS_3A    ||
            != (uint8_t)OMNI_TRAP_BOUNDS)                                                                            // | || [B.2] EFS_3B    ||
        || (omni_cap_envelope_fault_sentinel(OMNI_CAP_ENVELOPE_HALT)                                                 // | || [B.2] EFS_4A    ||
            != (uint8_t)OMNI_SENTINEL_HALT)                                                                          // | || [B.2] EFS_4B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT, &e_vd)                       // | || [B.2] ETS_1A    ||
            != (uint8_t)OMNI_SENTINEL_HALT)                                                                          // | || [B.2] ETS_1B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_POISON_PCT, &enom)                            // | || [B.2] ETS_2A    ||
            != (uint8_t)OMNI_TRAP_BOUNDS)                                                                            // | || [B.2] ETS_2B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT, &e_st)                       // | || [B.2] ETS_3A    ||
            != (uint8_t)OMNI_TRAP_BOUNDS)                                                                            // | || [B.2] ETS_3B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT, &enom)                            // | || [B.2] ETS_4A    ||
            != (uint8_t)OMNI_SENTINEL_NULL)                                                                          // | || [B.2] ETS_4B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &enom)                          // | || [B.2] ETS_5A    ||
            != (uint8_t)OMNI_SENTINEL_HALT)                                                                          // | || [B.2] ETS_5B    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &e_rx)                          // | || [B.2] ETS_5C    ||
            != (uint8_t)OMNI_TRAP_THERMAL_POWER)                                                                     // | || [B.2] ETS_5D    ||
        || (omni_cap_envelope_thermal_sentinel(OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT, &enom)                       // | || [B.2] ETS_6A    ||
            != (uint8_t)OMNI_SENTINEL_PROCEED)) {                                                                    // | || [B.2] ETS_6B    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_EV      ||
    }                                                                                                                // | || [B.2] E_EV      ||
    if ((omni_cap_envelope_resolve_cfg(&e_nl, (omnicode_cap_envelope_cfg_t *)OMNI_NULL, &esrc)                       // | || [B.2] ED_1A     ||
         != OMNI_CAP_ENVELOPE_HALT)                                                                                  // | || [B.2] ED_1B     ||
        || (omni_cap_envelope_flight_card(&e_vd, (omnicode_cap_envelope_flight_card_t *)OMNI_NULL)                   // | || [B.2] ED_2A     ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] ED_2B     ||
        || (omni_cap_envelope_flight_card(&enom, (omnicode_cap_envelope_flight_card_t *)OMNI_NULL)                   // | || [B.2] ED_3A     ||
            != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                           // | || [B.2] ED_3B     ||
        || (omni_cap_envelope_execute(&e_nl, (omnicode_cap_envelope_cfg_t *)OMNI_NULL, &esrc, &ecrd)                 // | || [B.2] ED_4A     ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] ED_4B     ||
        || (ecrd.commit_ok != OMNI_C_CAP_FLAG_ZERO) || (ecrd.baton_mask != OMNI_C_CAP_FLAG_ZERO)                     // | || [B.2] ED_4C     ||
        || (ecrd.final_t4 != (int8_t)OMNI_CAP_ENVELOPE_HALT)                                                         // | || [B.2] ED_4D     ||
        || (omni_cap_envelope_execute(&enom, (omnicode_cap_envelope_cfg_t *)OMNI_NULL, &esrc, &ecrd)                 // | || [B.2] ED_5A     ||
            != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                           // | || [B.2] ED_5B     ||
        || (omni_cap_envelope_execute(&e_st, &ecny, &esrc, &ecrd) != OMNI_CAP_ENVELOPE_ROLLBACK)                     // | || [B.2] ED_6      ||
        || (ecny.interface_rev != OMNI_CAP_ENVELOPE_CANARY_REV)                                                      // | || [B.2] ED_CNY    ||
        || (omni_cap_envelope_execute(                                                                               // | || [B.2] ED_7A     ||
                (const omnicode_cap_envelope_cfg_t *)OMNI_NULL, &ecny, &esrc, &ecrd)                                 // | || [B.2] ED_7B     ||
            != OMNI_CAP_ENVELOPE_AWAIT)                                                                              // | || [B.2] ED_7C     ||
        || (ecrd.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.2] ED_7D     ||
        || (ecrd.baton_mask != (uint8_t)OMNI_CAP_ENVELOPE_BATON_MASK)                                                // | || [B.2] ED_7E     ||
        || (omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_POISON_PCT, &enom, &env_cny)                     // | || [B.2] ED_8A     ||
            != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                           // | || [B.2] ED_8B     ||
        || (env_cny.tier_code != OMNI_CAP_ENVELOPE_CANARY_U8)                                                        // | || [B.2] ED_8C     ||
        || (omni_cap_envelope_eval_headroom(                                                                         // | || [B.2] ED_9A     ||
                OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT, &enom, (omnicode_cap_envelope_t *)OMNI_NULL)                     // | || [B.2] ED_9B     ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] ED_9C     ||
        || (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL, &enom, &env_flt)                   // | || [B.2] ED_AA     ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] ED_AB     ||
        || (omni_cap_set_build(OMNI_CAP_ENVELOPE_PROBE_FULL48, OMNI_CAP_ENVELOPE_PROBE_FULL48,                       // | || [B.2] ED_BA     ||
                               &nom, &set_ok) != OMNI_CAP_TYPES_PROCEED)                                             // | || [B.2] ED_BB     ||
        || (omni_cap_envelope_shed_cap_set(&set_ok, &env_flt, &enom, &cny_set)                                       // | || [B.2] ED_CA     ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] ED_CB     ||
        || (cny_set.effective_mask48 != OMNI_CAP_TYPES_CANARY_U64)                                                   // | || [B.2] ED_CC     ||
        || (omni_cap_envelope_shed_cap_set(                                                                          // | || [B.2] ED_DA     ||
                &set_ok, &env_flt, &enom, (omnicode_cap_set_t *)OMNI_NULL)                                           // | || [B.2] ED_DB     ||
            != OMNI_CAP_ENVELOPE_HALT)) {                                                                            // | || [B.2] ED_DC     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_ED      ||
    }                                                                                                                // | || [B.2] E_ED      ||
  }                                                                                                                  // | || [B.2] END_EVB   ||
  {                                                                                                                  // | || [B.2] BUS_BLK   ||
    const omnicode_cap_bus_cfg_t bnom = omni_cap_bus_fallback_cfg();                                                 // | || [B.2] B_NOM     ||
    const omnicode_cap_envelope_cfg_t ecfg = omni_cap_envelope_fallback_cfg();                                       // | || [B.2] B_ECF     ||
    omnicode_cap_bus_cfg_t b_vd = bnom;                                                                              // | || [B.2] B_VD      ||
    omnicode_cap_bus_cfg_t b_nl = bnom;                                                                              // | || [B.2] B_NL      ||
    omnicode_cap_bus_cfg_t b_eg = bnom;                                                                              // | || [B.2] B_EG      ||
    omnicode_cap_bus_cfg_t b_st = bnom;                                                                              // | || [B.2] B_ST      ||
    omnicode_cap_bus_cfg_t b_hm = bnom;                                                                              // | || [B.2] B_HM      ||
    omnicode_cap_bus_cfg_t b_bb = bnom;                                                                              // | || [B.2] B_BB      ||
    omnicode_cap_bus_cfg_t b_rl = bnom;                                                                              // | || [B.2] B_RL      ||
    omnicode_cap_bus_cfg_t b_rh = bnom;                                                                              // | || [B.2] B_RH      ||
    omnicode_cap_bus_cfg_t b_dl = bnom;                                                                              // | || [B.2] B_DL      ||
    omnicode_cap_bus_cfg_t b_dh = bnom;                                                                              // | || [B.2] B_DH      ||
    omnicode_cap_bus_cfg_t b_sb = bnom;                                                                              // | || [B.2] B_SB      ||
    omnicode_cap_bus_cfg_t b_pd = bnom;                                                                              // | || [B.2] B_PD      ||
    omnicode_cap_bus_cfg_t b_nw = bnom;                                                                              // | || [B.2] B_NW      ||
    omnicode_cap_bus_cfg_t b_ra = bnom;                                                                              // | || [B.2] B_RA      ||
    omnicode_cap_bus_cfg_t bcny = bnom;                                                                              // | || [B.2] B_CNY     ||
    omnicode_cap_bus_source_t bsrc = OMNI_CAP_BUS_SRC_DATA;                                                          // | || [B.2] B_SRC     ||
    omnicode_cap_bus_flight_card_t bcrd;                                                                             // | || [B.2] B_CRD     ||
    omnicode_hal_bus_descriptor_t bus_cny;                                                                           // | || [B.2] B_BCN     ||
    omnicode_cap_envelope_t e_ok;                                                                                    // | || [B.2] B_EOK     ||
    omnicode_cap_envelope_t e_flt;                                                                                   // | || [B.2] B_EFL     ||
    b_vd.interface_rev = OMNI_CAP_BUS_VOID_U16;                                                                      // | || [B.2] MB_VD     ||
    b_nl.mode_mask = OMNI_CAP_BUS_POISON_NO_LOCK;                                                                    // | || [B.2] MB_NL     ||
    b_eg.allow_global_egress = OMNI_C_CAP_FLAG_ONE;                                                                  // | || [B.2] MB_EG     ||
    b_st.interface_rev = OMNI_CAP_BUS_STALE_REV4;                                                                    // | || [B.2] MB_ST     ||
    b_hm.mode_mask = OMNI_CAP_BUS_POISON_HIGH_MODE;                                                                  // | || [B.2] MB_HM     ||
    b_bb.strict_reserved_zero = OMNI_CAP_BUS_BAD_BOOL;                                                               // | || [B.2] MB_BB     ||
    b_rl.offline_max_rung = OMNI_CAP_BUS_BAD_RUNG_LO;                                                                // | || [B.2] MB_RL     ||
    b_rh.offline_max_rung = OMNI_CAP_BUS_BAD_RUNG_HI;                                                                // | || [B.2] MB_RH     ||
    b_dl.pacer_max_delta_ms = OMNI_CAP_BUS_BAD_DELTA_LO;                                                             // | || [B.2] MB_DL     ||
    b_dh.pacer_max_delta_ms = OMNI_CAP_BUS_BAD_DELTA_HI;                                                             // | || [B.2] MB_DH     ||
    b_sb.pacer_max_substeps = OMNI_CAP_BUS_BAD_SUBSTEPS_HI;                                                          // | || [B.2] MB_SB     ||
    b_pd.reserved_pad = OMNI_C_CAP_FLAG_ONE;                                                                         // | || [B.2] MB_PD     ||
    b_nw.mode_mask = OMNI_CAP_BUS_NARROWED_MODE;                                                                     // | || [B.2] MB_NW     ||
    b_ra.strict_ptr_align = OMNI_C_CAP_FLAG_ZERO;                                                                    // | || [B.2] MB_RA     ||
    bcny.interface_rev = OMNI_CAP_BUS_CANARY_REV;                                                                    // | || [B.2] MB_CN     ||
    omni_cap_bus_clear(&bus_cny);                                                                                    // | || [B.2] MB_CL     ||
    bus_cny.active_tier = OMNI_CAP_BUS_CANARY_U8;                                                                    // | || [B.2] MB_K1     ||
    if ((omni_cap_bus_validate_cfg(&b_vd) != OMNI_CAP_BUS_HALT)                                                      // | || [B.2] BV_1      ||
        || (omni_cap_bus_validate_cfg(&b_nl) != OMNI_CAP_BUS_HALT)                                                   // | || [B.2] BV_2      ||
        || (omni_cap_bus_validate_cfg(&b_eg) != OMNI_CAP_BUS_HALT)                                                   // | || [B.2] BV_3      ||
        || (omni_cap_bus_validate_cfg(&b_st) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_4      ||
        || (omni_cap_bus_validate_cfg(&b_hm) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_5      ||
        || (omni_cap_bus_validate_cfg(&b_bb) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_6      ||
        || (omni_cap_bus_validate_cfg(&b_rl) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_7      ||
        || (omni_cap_bus_validate_cfg(&b_rh) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_8      ||
        || (omni_cap_bus_validate_cfg(&b_dl) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_9      ||
        || (omni_cap_bus_validate_cfg(&b_dh) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_A      ||
        || (omni_cap_bus_validate_cfg(&b_sb) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_B      ||
        || (omni_cap_bus_validate_cfg(&b_pd) != OMNI_CAP_BUS_ROLLBACK)                                               // | || [B.2] BV_C      ||
        || (omni_cap_bus_validate_cfg(&b_nw) != OMNI_CAP_BUS_AWAIT)                                                  // | || [B.2] BV_D      ||
        || (omni_cap_bus_validate_cfg(&b_ra) != OMNI_CAP_BUS_AWAIT)                                                  // | || [B.2] BV_E      ||
        || (omni_cap_bus_fault_sentinel(OMNI_CAP_BUS_PROCEED) != (uint8_t)OMNI_SENTINEL_PROCEED)                     // | || [B.2] BFS_1     ||
        || (omni_cap_bus_fault_sentinel(OMNI_CAP_BUS_AWAIT) != (uint8_t)OMNI_SENTINEL_AWAIT)                         // | || [B.2] BFS_2     ||
        || (omni_cap_bus_fault_sentinel(OMNI_CAP_BUS_ROLLBACK) != (uint8_t)OMNI_TRAP_BOUNDS)                         // | || [B.2] BFS_3     ||
        || (omni_cap_bus_fault_sentinel(OMNI_CAP_BUS_HALT) != (uint8_t)OMNI_SENTINEL_HALT)) {                        // | || [B.2] BFS_4     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_BV      ||
    }                                                                                                                // | || [B.2] E_BV      ||
    if ((omni_cap_bus_ptr_sentinel(                                                                                  // | || [B.2] BPS_1A    ||
             OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &bnom)                                  // | || [B.2] BPS_1B    ||
         != (uint8_t)OMNI_SENTINEL_PROCEED)                                                                          // | || [B.2] BPS_1C    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_2A    ||
                OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &bnom)                            // | || [B.2] BPS_2B    ||
            != (uint8_t)OMNI_TRAP_BUS)                                                                               // | || [B.2] BPS_2C    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_3A    ||
                OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &b_ra)                            // | || [B.2] BPS_3B    ||
            != (uint8_t)OMNI_SENTINEL_PROCEED)                                                                       // | || [B.2] BPS_3C    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_4A    ||
                OMNI_C_CAP_ZERO64, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &bnom) != (uint8_t)OMNI_TRAP_BUS)                  // | || [B.2] BPS_4B    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_5A    ||
                OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, OMNI_CAP_BUS_PROBE_BAD_SLOT, &bnom)                                 // | || [B.2] BPS_5B    ||
            != (uint8_t)OMNI_TRAP_BUS)                                                                               // | || [B.2] BPS_5C    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_6A    ||
                OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &b_vd)                               // | || [B.2] BPS_6B    ||
            != (uint8_t)OMNI_SENTINEL_HALT)                                                                          // | || [B.2] BPS_6C    ||
        || (omni_cap_bus_ptr_sentinel(                                                                               // | || [B.2] BPS_7A    ||
                OMNI_CAP_BUS_PROBE_ADDR_ALIGNED, (int8_t)OMNI_HAL_BUS_CSR_SLOT, &b_st)                               // | || [B.2] BPS_7B    ||
            != (uint8_t)OMNI_TRAP_BOUNDS)) {                                                                         // | || [B.2] BPS_7C    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_BPS     ||
    }                                                                                                                // | || [B.2] E_BPS     ||
    if ((omni_cap_bus_resolve_cfg(&b_nl, (omnicode_cap_bus_cfg_t *)OMNI_NULL, &bsrc)                                 // | || [B.2] BD_1A     ||
         != OMNI_CAP_BUS_HALT)                                                                                       // | || [B.2] BD_1B     ||
        || (omni_cap_bus_flight_card(&b_vd, (omnicode_cap_bus_flight_card_t *)OMNI_NULL)                             // | || [B.2] BD_2A     ||
            != OMNI_CAP_BUS_HALT)                                                                                    // | || [B.2] BD_2B     ||
        || (omni_cap_bus_flight_card(&bnom, (omnicode_cap_bus_flight_card_t *)OMNI_NULL)                             // | || [B.2] BD_3A     ||
            != OMNI_CAP_BUS_ROLLBACK)                                                                                // | || [B.2] BD_3B     ||
        || (omni_cap_bus_execute(&b_eg, (omnicode_cap_bus_cfg_t *)OMNI_NULL, &bsrc, &bcrd)                           // | || [B.2] BD_4A     ||
            != OMNI_CAP_BUS_HALT)                                                                                    // | || [B.2] BD_4B     ||
        || (bcrd.commit_ok != OMNI_C_CAP_FLAG_ZERO) || (bcrd.baton_mask != OMNI_C_CAP_FLAG_ZERO)                     // | || [B.2] BD_4C     ||
        || (bcrd.final_t4 != (int8_t)OMNI_CAP_BUS_HALT)                                                              // | || [B.2] BD_4D     ||
        || (omni_cap_bus_execute(&bnom, (omnicode_cap_bus_cfg_t *)OMNI_NULL, &bsrc, &bcrd)                           // | || [B.2] BD_5A     ||
            != OMNI_CAP_BUS_ROLLBACK)                                                                                // | || [B.2] BD_5B     ||
        || (omni_cap_bus_execute(&b_st, &bcny, &bsrc, &bcrd) != OMNI_CAP_BUS_ROLLBACK)                               // | || [B.2] BD_6      ||
        || (bcny.interface_rev != OMNI_CAP_BUS_CANARY_REV)                                                           // | || [B.2] BD_CNY    ||
        || (omni_cap_bus_execute(                                                                                    // | || [B.2] BD_7A     ||
                (const omnicode_cap_bus_cfg_t *)OMNI_NULL, &bcny, &bsrc, &bcrd)                                      // | || [B.2] BD_7B1    ||
            != OMNI_CAP_BUS_AWAIT)                                                                                   // | || [B.2] BD_7B2    ||
        || (bcrd.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.2] BD_7C     ||
        || (bcrd.baton_mask != (uint8_t)OMNI_CAP_BUS_BATON_MASK)) {                                                  // | || [B.2] BD_7D     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_BD1     ||
    }                                                                                                                // | || [B.2] E_BD1     ||
    if ((omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &ecfg, &e_ok)                             // | || [B.2] BD_E1A    ||
         != OMNI_CAP_ENVELOPE_PROCEED)                                                                               // | || [B.2] BD_E1B    ||
        || (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL, &ecfg, &e_flt)                     // | || [B.2] BD_E2A    ||
            != OMNI_CAP_ENVELOPE_HALT)                                                                               // | || [B.2] BD_E2B    ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.2] BD_S1A    ||
                OMNI_CAP_BUS_POISON_UPPER_MASK64, OMNI_C_CAP_ZERO64, &e_ok,                                          // | || [B.2] BD_S1B    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.2] BD_S1C    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.2] BD_S1D    ||
                &bnom, &bus_cny, &bsrc) != OMNI_CAP_BUS_ROLLBACK)                                                    // | || [B.2] BD_S1E    ||
        || (bus_cny.active_tier != OMNI_CAP_BUS_CANARY_U8)                                                           // | || [B.2] BD_S1F    ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.2] BD_SX1    ||
                OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_CAP_BUS_POISON_EXT_MASK64, &e_ok,                              // | || [B.2] BD_SX2    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.2] BD_SX3    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.2] BD_SX4    ||
                &bnom, &bus_cny, &bsrc) != OMNI_CAP_BUS_ROLLBACK)                                                    // | || [B.2] BD_SX5    ||
        || (bus_cny.active_tier != OMNI_CAP_BUS_CANARY_U8)                                                           // | || [B.2] BD_SX6    ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.2] BD_S2A    ||
                OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_C_CAP_ZERO64, &e_flt,                                          // | || [B.2] BD_S2B    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.2] BD_S2C    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.2] BD_S2D    ||
                &bnom, (omnicode_hal_bus_descriptor_t *)OMNI_NULL, &bsrc) != OMNI_CAP_BUS_HALT)                      // | || [B.2] BD_S2E    ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.2] BD_S3A    ||
                OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_C_CAP_ZERO64, &e_ok,                                           // | || [B.2] BD_S3B    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.2] BD_S3C    ||
                OMNI_C_CAP_VIEW_BAD_COLS, OMNI_C_CAP_VIEW_BAD_ROWS, &bnom, &bus_cny, &bsrc)                          // | || [B.2] BD_S3D    ||
            != OMNI_CAP_BUS_ROLLBACK)                                                                                // | || [B.2] BD_S3E    ||
        || (bus_cny.active_tier != OMNI_CAP_BUS_CANARY_U8)) {                                                        // | || [B.2] BD_S3F    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_BD2     ||
    }                                                                                                                // | || [B.2] E_BD2     ||
  }                                                                                                                  // | || [B.2] END_BUS   ||
  {                                                                                                                  // | || [B.2] PRB_BLK   ||
    const omnicode_cap_probe_cfg_t pnom = omni_cap_probe_fallback_cfg();                                             // | || [B.2] P_NOM     ||
    omnicode_cap_probe_cfg_t p_vd = pnom;                                                                            // | || [B.2] P_VD      ||
    omnicode_cap_probe_cfg_t p_nl = pnom;                                                                            // | || [B.2] P_NL      ||
    omnicode_cap_probe_cfg_t p_st = pnom;                                                                            // | || [B.2] P_ST      ||
    omnicode_cap_probe_cfg_t p_hm = pnom;                                                                            // | || [B.2] P_HM      ||
    omnicode_cap_probe_cfg_t p_bb = pnom;                                                                            // | || [B.2] P_BB      ||
    omnicode_cap_probe_cfg_t p_hl = pnom;                                                                            // | || [B.2] P_HL      ||
    omnicode_cap_probe_cfg_t p_hh = pnom;                                                                            // | || [B.2] P_HH      ||
    omnicode_cap_probe_cfg_t p_rm = pnom;                                                                            // | || [B.2] P_RM      ||
    omnicode_cap_probe_cfg_t p_nw = pnom;                                                                            // | || [B.2] P_NW      ||
    omnicode_cap_probe_cfg_t p_r6 = pnom;                                                                            // | || [B.2] P_R6      ||
    omnicode_cap_probe_cfg_t pcny = pnom;                                                                            // | || [B.2] P_CNY     ||
    omnicode_cap_probe_source_t psrc = OMNI_CAP_PROBE_SRC_DATA;                                                      // | || [B.2] P_SRC     ||
    omnicode_cap_probe_flight_card_t pcrd;                                                                           // | || [B.2] P_CRD     ||
    omnicode_body_capabilities_t b_ok;                                                                               // | || [B.2] P_BOK     ||
    omnicode_body_capabilities_t b_drt;                                                                              // | || [B.2] P_BDR     ||
    omnicode_body_capabilities_t b_cny;                                                                              // | || [B.2] P_BCN     ||
    omnicode_chassis_probe_t ch64 = omni_chassis_probe_compile_time();                                               // | || [B.2] P_C64     ||
    omnicode_chassis_probe_t ch32 = ch64;                                                                            // | || [B.2] P_C32     ||
    omnicode_regbank_t rbk_cny;                                                                                      // | || [B.2] P_RBK     ||
    uint64_t h_cny = OMNI_CAP_PROBE_CANARY_U64;                                                                      // | || [B.2] P_HCN     ||
    uint64_t r8_rd = OMNI_C_CAP_ZERO64;                                                                              // | || [B.2] P_R8R     ||
    p_vd.interface_rev = OMNI_CAP_PROBE_VOID_U16;                                                                    // | || [B.2] MP_VD     ||
    p_nl.mode_mask = OMNI_CAP_PROBE_POISON_NO_LOCK;                                                                  // | || [B.2] MP_NL     ||
    p_st.interface_rev = OMNI_CAP_PROBE_STALE_REV4;                                                                  // | || [B.2] MP_ST     ||
    p_hm.mode_mask = OMNI_CAP_PROBE_POISON_HIGH_MODE;                                                                // | || [B.2] MP_HM     ||
    p_bb.bind_ext_csrs = OMNI_CAP_PROBE_BAD_BOOL;                                                                    // | || [B.2] MP_BB     ||
    p_hl.default_headroom_pct = OMNI_CAP_PROBE_BAD_HEADROOM_LO;                                                      // | || [B.2] MP_HL     ||
    p_hh.default_headroom_pct = OMNI_CAP_PROBE_BAD_HEADROOM_HI;                                                      // | || [B.2] MP_HH     ||
    p_rm.fallback_ram_mib = OMNI_CAP_PROBE_BAD_RAM_LO;                                                               // | || [B.2] MP_RM     ||
    p_nw.mode_mask = OMNI_CAP_PROBE_NARROWED_MODE;                                                                   // | || [B.2] MP_NW     ||
    p_r6.require_64bit = OMNI_C_CAP_FLAG_ONE;                                                                        // | || [B.2] MP_R6     ||
    pcny.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                  // | || [B.2] MP_CN     ||
    ch64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [B.2] MP_A64    ||
    ch64.ptr_bits = OMNI_C_CAP_PTR64_BITS;                                                                           // | || [B.2] MP_P64    ||
    ch32.arch_id = (uint8_t)OMNI_ARCH_X86_32;                                                                        // | || [B.2] MP_A32    ||
    ch32.ptr_bits = OMNI_C_CAP_PTR32_BITS;                                                                           // | || [B.2] MP_P32    ||
    omni_cap_probe_clear(&b_cny);                                                                                    // | || [B.2] MP_CL     ||
    b_cny.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                 // | || [B.2] MP_K1     ||
    omni_regbank_init(&rbk_cny);                                                                                     // | || [B.2] MP_RK     ||
    if ((omni_cap_probe_validate_cfg(&p_vd) != OMNI_CAP_PROBE_HALT)                                                  // | || [B.2] PV_1      ||
        || (omni_cap_probe_validate_cfg(&p_nl) != OMNI_CAP_PROBE_HALT)                                               // | || [B.2] PV_2      ||
        || (omni_cap_probe_validate_cfg(&p_st) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_3      ||
        || (omni_cap_probe_validate_cfg(&p_hm) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_4      ||
        || (omni_cap_probe_validate_cfg(&p_bb) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_5      ||
        || (omni_cap_probe_validate_cfg(&p_hl) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_6      ||
        || (omni_cap_probe_validate_cfg(&p_hh) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_7      ||
        || (omni_cap_probe_validate_cfg(&p_rm) != OMNI_CAP_PROBE_ROLLBACK)                                           // | || [B.2] PV_8      ||
        || (omni_cap_probe_validate_cfg(&p_nw) != OMNI_CAP_PROBE_AWAIT)                                              // | || [B.2] PV_9      ||
        || (omni_cap_probe_fault_sentinel(OMNI_CAP_PROBE_PROCEED)                                                    // | || [B.2] PFS_1A    ||
            != (uint8_t)OMNI_SENTINEL_PROCEED)                                                                       // | || [B.2] PFS_1B    ||
        || (omni_cap_probe_fault_sentinel(OMNI_CAP_PROBE_AWAIT)                                                      // | || [B.2] PFS_2A    ||
            != (uint8_t)OMNI_SENTINEL_AWAIT)                                                                         // | || [B.2] PFS_2B    ||
        || (omni_cap_probe_fault_sentinel(OMNI_CAP_PROBE_ROLLBACK)                                                   // | || [B.2] PFS_3A    ||
            != (uint8_t)OMNI_TRAP_BOUNDS)                                                                            // | || [B.2] PFS_3B    ||
        || (omni_cap_probe_fault_sentinel(OMNI_CAP_PROBE_HALT)                                                       // | || [B.2] PFS_4A    ||
            != (uint8_t)OMNI_SENTINEL_HALT)) {                                                                       // | || [B.2] PFS_4B    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_PV      ||
    }                                                                                                                // | || [B.2] E_PV      ||
    if ((omni_cap_probe_resolve_cfg(&p_nl, (omnicode_cap_probe_cfg_t *)OMNI_NULL, &psrc)                             // | || [B.2] PD_1A     ||
         != OMNI_CAP_PROBE_HALT)                                                                                     // | || [B.2] PD_1B     ||
        || (omni_cap_probe_flight_card(&p_vd, (omnicode_cap_probe_flight_card_t *)OMNI_NULL)                         // | || [B.2] PD_2A     ||
            != OMNI_CAP_PROBE_HALT)                                                                                  // | || [B.2] PD_2B     ||
        || (omni_cap_probe_flight_card(&pnom, (omnicode_cap_probe_flight_card_t *)OMNI_NULL)                         // | || [B.2] PD_3A     ||
            != OMNI_CAP_PROBE_ROLLBACK)                                                                              // | || [B.2] PD_3B     ||
        || (omni_cap_probe_execute(&p_nl, (omnicode_cap_probe_cfg_t *)OMNI_NULL, &psrc, &pcrd)                       // | || [B.2] PD_4A     ||
            != OMNI_CAP_PROBE_HALT)                                                                                  // | || [B.2] PD_4B     ||
        || (pcrd.commit_ok != OMNI_C_CAP_FLAG_ZERO) || (pcrd.baton_mask != OMNI_C_CAP_FLAG_ZERO)                     // | || [B.2] PD_4C     ||
        || (pcrd.final_t4 != (int8_t)OMNI_CAP_PROBE_HALT)                                                            // | || [B.2] PD_4D     ||
        || (omni_cap_probe_execute(&p_st, &pcny, &psrc, &pcrd) != OMNI_CAP_PROBE_ROLLBACK)                           // | || [B.2] PD_5      ||
        || (pcny.interface_rev != OMNI_CAP_PROBE_CANARY_REV)                                                         // | || [B.2] PD_CNY    ||
        || (omni_cap_probe_execute(                                                                                  // | || [B.2] PD_6A     ||
                (const omnicode_cap_probe_cfg_t *)OMNI_NULL, &pcny, &psrc, &pcrd)                                    // | || [B.2] PD_6B     ||
            != OMNI_CAP_PROBE_AWAIT)                                                                                 // | || [B.2] PD_6C     ||
        || (pcrd.commit_ok != OMNI_C_CAP_FLAG_ONE)                                                                   // | || [B.2] PD_6D     ||
        || (pcrd.baton_mask != (uint8_t)OMNI_CAP_PROBE_BATON_MASK)) {                                                // | || [B.2] PD_6E     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_PD1     ||
    }                                                                                                                // | || [B.2] E_PD1     ||
    if ((omni_cap_probe_synthesize(                                                                                  // | || [B.2] PS_0A     ||
             &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                                  // | || [B.2] PS_0B     ||
             OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                       // | || [B.2] PS_0C     ||
             OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                            // | || [B.2] PS_0D     ||
             (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                         // | || [B.2] PS_0E     ||
             &pnom, &b_ok, &psrc) != OMNI_CAP_PROBE_PROCEED)) {                                                      // | || [B.2] PS_0F     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_PS0     ||
    }                                                                                                                // | || [B.2] E_PS0     ||
    b_drt = b_ok;                                                                                                    // | || [B.2] PS_DR1    ||
    b_drt.handoff_cap_word64 |= OMNI_CAP_TYPES_PROBE_RSV_DIRTY;                                                      // | || [B.2] PS_DR2    ||
    if ((omni_cap_probe_synthesize(                                                                                  // | || [B.2] PS_1A     ||
             &ch64, OMNI_CAP_TYPES_PROBE_RSV_DIRTY, OMNI_CAP_PROBE_INSPIRON_MASK48,                                  // | || [B.2] PS_1B     ||
             OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                       // | || [B.2] PS_1C     ||
             OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                            // | || [B.2] PS_1D     ||
             (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                         // | || [B.2] PS_1E     ||
             &pnom, (omnicode_body_capabilities_t *)OMNI_NULL, &psrc) != OMNI_CAP_PROBE_HALT)                        // | || [B.2] PS_1F     ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.2] PS_2A     ||
                &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [B.2] PS_2B     ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, OMNI_CAP_PROBE_BAD_HEADROOM_LO,                                  // | || [B.2] PS_2C     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.2] PS_2D     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.2] PS_2E     ||
                &pnom, &b_cny, &psrc) != OMNI_CAP_PROBE_HALT)                                                        // | || [B.2] PS_2F     ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.2] PS_3A     ||
                &ch32, OMNI_CAP_ISA_BASE_X86_32_MASK48, OMNI_CAP_ISA_BASE_X86_32_MASK48,                             // | || [B.2] PS_3B     ||
                OMNI_CAP_BUS_PROBE_MIN_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                         // | || [B.2] PS_3C     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.2] PS_3D     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.2] PS_3E     ||
                &p_r6, &b_cny, &psrc) != OMNI_CAP_PROBE_ROLLBACK)                                                    // | || [B.2] PS_3F     ||
        || (b_cny.interface_rev != OMNI_CAP_PROBE_CANARY_REV)                                                        // | || [B.2] PS_CN1    ||
        || (omni_cap_probe_export_handoff_word64(&b_drt, (uint64_t *)OMNI_NULL)                                      // | || [B.2] PS_4A     ||
            != OMNI_CAP_PROBE_HALT)                                                                                  // | || [B.2] PS_4B     ||
        || (omni_cap_probe_export_handoff_word64(&b_cny, &h_cny) != OMNI_CAP_PROBE_ROLLBACK)                         // | || [B.2] PS_5      ||
        || (h_cny != OMNI_CAP_PROBE_CANARY_U64)                                                                      // | || [B.2] PS_CN2    ||
        || (omni_cap_probe_bind_regbank(                                                                             // | || [B.2] PS_6A     ||
                &b_ok, &rbk_cny, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                    // | || [B.2] PS_6B     ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &pnom) != OMNI_CAP_PROBE_ROLLBACK)                                     // | || [B.2] PS_6C     ||
        || (omni_cap_probe_bind_regbank(                                                                             // | || [B.2] PS_7A     ||
                &b_ok, &rbk_cny, OMNI_CAP_BUS_PROBE_ADDR_MISALIGNED,                                                 // | || [B.2] PS_7B     ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &pnom) != OMNI_CAP_PROBE_ROLLBACK)                                // | || [B.2] PS_7C     ||
        || (omni_cap_probe_bind_regbank(                                                                             // | || [B.2] PS_8A     ||
                &b_drt, &rbk_cny, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                   // | || [B.2] PS_8B     ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &pnom) != OMNI_CAP_PROBE_HALT)                                    // | || [B.2] PS_8C     ||
        || !omni_regbank_read(&rbk_cny, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, &r8_rd)                              // | || [B.2] PS_9A     ||
        || (r8_rd != OMNI_C_CAP_ZERO64) || (b_ok.csr_bind_mask != OMNI_C_CAP_FLAG_ZERO)) {                           // | || [B.2] PS_9B     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.2] R_PD2     ||
    }                                                                                                                // | || [B.2] E_PD2     ||
  }                                                                                                                  // | || [B.2] END_PRB   ||
  return OMNI_CCAP_PROCEED;                                                                                        // ==| || [B.2] S2_OK     ||
}                                                                                                                    // | || [B.2] END_S2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Section 3 Invariants - 48-Bit Vocabulary & 6-Domain Byte Partition | Z=0 INVAR ]--------------+ || [B.3] INVAR     ||
// || | DOC: WHAT - Sweeps all 48 bits (0..47), 6 domains (0..5), extract/replace bytes, popcount & OOB boundaries.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disjoint 6x8=48 bit mapping, clean hi16 scrubbing & fail-closed OOB handling hold exact.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Loops across every domain and bit index verifying shifts, masks, queries & dirty-hi16 rejections.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Section 3 Exhaustive 48-Bit Feature & Six-Domain Slice Invariants Suite ]-------------------------- | || [B.3.1] VOCAB   ||
/** @brief Section 3: Sweep all 48 bits, 6 domain shifts/masks/bytes, popcount & OOB guards. */                      // | || [B.3] DOC_S3    ||
OMNI_NODISCARD static inline enum omnicode_c_cap_verdict                                                             // | || [B.3] FN_S3_T   ||
c_cap_sec3_invariants(void) OMNI_NOEXCEPT {                                                                          // | || [B.3] FN_S3     ||
  uint64_t accum = OMNI_C_CAP_ZERO64;                                                                                // | || [B.3] S3_ACC    ||
  uint64_t dom_or = OMNI_C_CAP_ZERO64;                                                                               // | || [B.3] S3_DOR    ||
  uint64_t sliced = OMNI_C_CAP_ZERO64;                                                                               // | || [B.3] S3_SLC    ||
  uint8_t dom = OMNI_C_CAP_FLAG_ZERO;                                                                                // | || [B.3] S3_DOM    ||
  uint8_t bit_i = OMNI_C_CAP_FLAG_ZERO;                                                                              // | || [B.3] S3_BI     ||
  for (dom = OMNI_C_CAP_FLAG_ZERO; dom < (uint8_t)OMNI_C_CAP_EXP_DOMAINS; ++dom) {                                   // | || [B.3] LP_DM     ||
    const uint8_t sh = omni_cap_domain_shift(dom);                                                                   // | || [B.3] DM_SH     ||
    const uint64_t dm = omni_cap_domain_mask64(dom);                                                                 // | || [B.3] DM_MK     ||
    const uint8_t pat = ((dom & OMNI_C_CAP_FLAG_ONE) == OMNI_C_CAP_FLAG_ZERO)                                        // | || [B.3] DM_PT1    ||
        ? OMNI_C_CAP_BAND_A5 : OMNI_C_CAP_BAND_5A;                                                                   // | || [B.3] DM_PT2    ||
    if (!omni_cap_domain_is_valid(dom) || (sh != (uint8_t)(dom * (uint8_t)OMNI_CAP_BITS_PER_DOMAIN))                 // | || [B.3] DM_C1     ||
        || ((dom_or & dm) != OMNI_C_CAP_ZERO64)) {                                                                   // | || [B.3] DM_C2     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_DM      ||
    }                                                                                                                // | || [B.3] E_DM      ||
    dom_or |= dm;                                                                                                    // | || [B.3] DM_OR     ||
    sliced = omni_cap_replace_domain_byte(sliced, dom, pat);                                                         // | || [B.3] DM_RP     ||
    if (omni_cap_extract_domain_byte(sliced, dom) != pat) {                                                          // | || [B.3] DM_EX     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_EX      ||
    }                                                                                                                // | || [B.3] E_EX      ||
  }                                                                                                                  // | || [B.3] ELP_DM    ||
  for (bit_i = OMNI_C_CAP_FLAG_ZERO; bit_i < (uint8_t)OMNI_C_CAP_EXP_BITS; ++bit_i) {                                // | || [B.3] LP_48     ||
    const uint64_t fm = OMNI_CAP_FLAG_MASK64(bit_i);                                                                 // | || [B.3] B_FM      ||
    const uint8_t own = omni_cap_domain_for_bit(bit_i);                                                              // | || [B.3] B_OWN     ||
    if (!omni_cap_bit_is_valid(bit_i) || !omni_cap_domain_is_valid(own)                                              // | || [B.3] B_C1      ||
        || ((fm & omni_cap_domain_mask64(own)) != fm) || !omni_cap_has_feature(fm, bit_i)                            // | || [B.3] B_C2      ||
        || !omni_cap_has_all_features(OMNI_CAP_VALID_MASK48, fm)) {                                                  // | || [B.3] B_C3      ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_BT      ||
    }                                                                                                                // | || [B.3] E_BT      ||
    accum |= fm;                                                                                                     // | || [B.3] B_OR      ||
  }                                                                                                                  // | || [B.3] ELP_48    ||
  if ((dom_or != OMNI_CAP_VALID_MASK48) || (accum != OMNI_CAP_VALID_MASK48)                                          // | || [B.3] HY_1      ||
      || (omni_cap_feature_count(accum) != (uint8_t)OMNI_C_CAP_EXP_BITS)                                             // | || [B.3] HY_2      ||
      || !omni_cap_mask48_is_clean(sliced)                                                                           // | || [B.3] HY_3      ||
      || omni_cap_mask48_is_clean(OMNI_CAP_TYPES_PROBE_RSV_DIRTY)                                                    // | || [B.3] HY_4      ||
      || (omni_cap_mask48_scrub(OMNI_CAP_TYPES_PROBE_RSV_DIRTY) != OMNI_C_CAP_ONE64)                                 // | || [B.3] HY_5      ||
      || omni_cap_has_feature(OMNI_CAP_TYPES_PROBE_RSV_DIRTY, (uint8_t)OMNI_CAP_BIT_SIMD_128)                        // | || [B.3] HY_6      ||
      || omni_cap_has_all_features(OMNI_CAP_VALID_MASK48, OMNI_CAP_TYPES_PROBE_RSV_DIRTY)                            // | || [B.3] HY_7      ||
      || omni_cap_bit_is_valid(OMNI_C_CAP_OOB_BIT48)                                                                 // | || [B.3] HY_8      ||
      || omni_cap_domain_is_valid(OMNI_C_CAP_OOB_DOM6)                                                               // | || [B.3] HY_9      ||
      || (omni_cap_domain_for_bit(OMNI_C_CAP_OOB_BIT48) != (uint8_t)OMNI_C_CAP_EXP_DOMAINS)                          // | || [B.3] HY_A      ||
      || (omni_cap_domain_mask64(OMNI_C_CAP_OOB_DOM6) != OMNI_C_CAP_ZERO64)                                          // | || [B.3] HY_B      ||
      || (omni_cap_replace_domain_byte(sliced, OMNI_C_CAP_OOB_DOM6, OMNI_C_CAP_BAND_A5)                              // | || [B.3] HY_C1     ||
          != sliced)) {                                                                                              // | || [B.3] HY_C2     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.3] R_HY      ||
  }                                                                                                                  // | || [B.3] E_HY      ||
  {                                                                                                                  // | || [B.3] ENV_INV   ||
    const omnicode_cap_envelope_cfg_t enom = omni_cap_envelope_fallback_cfg();                                       // | || [B.3] EI_NOM    ||
    omnicode_cap_envelope_cfg_t ehdl = enom;                                                                         // | || [B.3] EI_HDL    ||
    omnicode_cap_envelope_cfg_t ecst = enom;                                                                         // | || [B.3] EI_CST    ||
    ehdl.headless_boot = OMNI_C_CAP_FLAG_ONE;                                                                        // | || [B.3] EI_H1     ||
    ehdl.display_vram_guard = OMNI_C_CAP_FLAG_ZERO;                                                                  // | || [B.3] EI_H2     ||
    ecst.ram_reserve_mib = OMNI_C_CAP_CUST_RAM_MIB;                                                                  // | || [B.3] EI_C1     ||
    ecst.vram_reserve_mib = OMNI_C_CAP_CUST_VRAM_MIB;                                                                // | || [B.3] EI_C2     ||
    if (!omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                        // | || [B.3] EI_T0     ||
        || !omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                   // | || [B.3] EI_T1     ||
        || !omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                  // | || [B.3] EI_T2     ||
        || omni_cap_envelope_tier_is_active((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                // | || [B.3] EI_TFF    ||
        || !omni_cap_envelope_tier_is_valid((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                                // | || [B.3] EI_VFF    ||
        || omni_cap_envelope_tier_is_valid(OMNI_CAP_ENVELOPE_BAD_TIER)                                               // | || [B.3] EI_VB3    ||
        || (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                 // | || [B.3] EI_F0A    ||
            != (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MIN_PCT)                                                          // | || [B.3] EI_F0B    ||
        || (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                               // | || [B.3] EI_F1A    ||
            != (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_IDEAL_PCT)                                                        // | || [B.3] EI_F1B    ||
        || (omni_cap_envelope_floor_pct_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                              // | || [B.3] EI_F2A    ||
            != (uint8_t)OMNI_CAP_ENV_THERMAL_FLOOR_MAX_PCT)                                                          // | || [B.3] EI_F2B    ||
        || (omni_cap_envelope_simd_max_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                  // | || [B.3] EI_S0A    ||
            != (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                                                  // | || [B.3] EI_S0B    ||
        || (omni_cap_envelope_simd_max_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                // | || [B.3] EI_S1A    ||
            != (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                                     // | || [B.3] EI_S1B    ||
        || (omni_cap_envelope_simd_max_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                               // | || [B.3] EI_S2A    ||
            != (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                                                     // | || [B.3] EI_S2B    ||
        || (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                  // | || [B.3] EI_K0A    ||
            != (uint16_t)OMNI_CAP_ENV_CLOCK_MIN_HZ)                                                                  // | || [B.3] EI_K0B    ||
        || (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                // | || [B.3] EI_K1A    ||
            != (uint16_t)OMNI_CAP_ENV_CLOCK_IDEAL_HZ)                                                                // | || [B.3] EI_K1B    ||
        || (omni_cap_envelope_clock_hz_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                               // | || [B.3] EI_K2A    ||
            != (uint16_t)OMNI_CAP_ENV_CLOCK_MAX_HZ)                                                                  // | || [B.3] EI_K2B    ||
        || (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                  // | || [B.3] EI_A0A    ||
            != (uint32_t)OMNI_CAP_ENV_AUDIO_MIN_HZ)                                                                  // | || [B.3] EI_A0B    ||
        || (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                // | || [B.3] EI_A1A    ||
            != (uint32_t)OMNI_CAP_ENV_AUDIO_IDEAL_HZ)                                                                // | || [B.3] EI_A1B    ||
        || (omni_cap_envelope_audio_hz_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                               // | || [B.3] EI_A2A    ||
            != (uint32_t)OMNI_CAP_ENV_AUDIO_MAX_HZ)                                                                  // | || [B.3] EI_A2B    ||
        || (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                 // | || [B.3] EI_L0A    ||
            != (uint8_t)OMNI_CACHELINE_BYTES_MIN)                                                                    // | || [B.3] EI_L0B    ||
        || (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                               // | || [B.3] EI_L1A    ||
            != (uint8_t)OMNI_CACHELINE_BYTES)                                                                        // | || [B.3] EI_L1B    ||
        || (omni_cap_envelope_cacheline_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                              // | || [B.3] EI_L2A    ||
            != (uint8_t)OMNI_CACHELINE_BYTES_MAX)                                                                    // | || [B.3] EI_L2B    ||
        || (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                              // | || [B.3] EI_M2A    ||
            != OMNI_C_CAP_ZERO64)                                                                                    // | || [B.3] EI_M2B    ||
        || (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                               // | || [B.3] EI_M1A    ||
            != OMNI_CAP_ENV_SHED_ABOVE_32B_MASK64)                                                                   // | || [B.3] EI_M1B    ||
        || (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                 // | || [B.3] EI_M0A    ||
            != OMNI_CAP_ENV_SHED_TO_SCALAR_MASK64)                                                                   // | || [B.3] EI_M0B    ||
        || (omni_cap_envelope_shed_mask_for_tier((uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL)                           // | || [B.3] EI_MFA    ||
            != OMNI_CAP_ENV_SHED_ALL_MASK64)) {                                                                      // | || [B.3] EI_MFB    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_EI1     ||
    }                                                                                                                // | || [B.3] E_EI1     ||
    if ((omni_cap_envelope_ram_reserve_for_cfg(&enom)                                                                // | || [B.3] EI_R1A    ||
         != (uint16_t)OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB)                                                          // | || [B.3] EI_R1B    ||
        || (omni_cap_envelope_vram_reserve_for_cfg(&enom)                                                            // | || [B.3] EI_V1A    ||
            != (uint16_t)OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB)                                                        // | || [B.3] EI_V1B    ||
        || (omni_cap_envelope_ram_reserve_for_cfg(&ehdl)                                                             // | || [B.3] EI_R2A    ||
            != (uint16_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB)                                                        // | || [B.3] EI_R2B    ||
        || (omni_cap_envelope_vram_reserve_for_cfg(&ehdl) != OMNI_CAP_ENV_ZERO_U16)                                  // | || [B.3] EI_V2     ||
        || (omni_cap_envelope_usable_ram_mib(                                                                        // | || [B.3] EI_U1A    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                                                                // | || [B.3] EI_U1B    ||
                omni_cap_envelope_ram_reserve_for_cfg(&enom))                                                        // | || [B.3] EI_U1C    ||
            != OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM)                                                              // | || [B.3] EI_U1D    ||
        || (omni_cap_envelope_usable_ram_mib(                                                                        // | || [B.3] EI_U2A    ||
                OMNI_CAP_ENVELOPE_PROBE_LOW_RAM_MIB,                                                                 // | || [B.3] EI_U2B    ||
                omni_cap_envelope_ram_reserve_for_cfg(&enom)) != OMNI_CAP_ENV_ZERO_U32)                              // | || [B.3] EI_U2C    ||
        || (omni_cap_envelope_usable_vram_mib(                                                                       // | || [B.3] EI_U3A    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                                               // | || [B.3] EI_U3B    ||
                omni_cap_envelope_vram_reserve_for_cfg(&enom))                                                       // | || [B.3] EI_U3C    ||
            != OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM)                                                             // | || [B.3] EI_U3D    ||
        || (omni_cap_envelope_usable_ram_mib(                                                                        // | || [B.3] EI_U4A    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                                                                // | || [B.3] EI_U4B    ||
                omni_cap_envelope_ram_reserve_for_cfg(&ecst)) != OMNI_C_CAP_CUST_USABLE_RAM)                         // | || [B.3] EI_U4C    ||
        || (omni_cap_envelope_usable_vram_mib(                                                                       // | || [B.3] EI_U5A    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                                                               // | || [B.3] EI_U5B    ||
                omni_cap_envelope_vram_reserve_for_cfg(&ecst)) != OMNI_C_CAP_CUST_USABLE_VRAM)) {                    // | || [B.3] EI_U5C    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_EI2     ||
    }                                                                                                                // | || [B.3] E_EI2     ||
  }                                                                                                                  // | || [B.3] END_EI    ||
  {                                                                                                                  // | || [B.3] BUS_INV   ||
    const omnicode_cap_bus_cfg_t bnom = omni_cap_bus_fallback_cfg();                                                 // | || [B.3] BI_NOM    ||
    omnicode_cap_bus_cfg_t b_c2 = bnom;                                                                              // | || [B.3] BI_C2     ||
    omnicode_cap_bus_cfg_t b_air = bnom;                                                                             // | || [B.3] BI_AIR    ||
    uint16_t s_or = OMNI_CAP_BUS_ZERO_U16;                                                                           // | || [B.3] BI_SOR    ||
    uint16_t b_or = OMNI_CAP_BUS_ZERO_U16;                                                                           // | || [B.3] BI_BOR    ||
    uint8_t sid = OMNI_C_CAP_FLAG_ZERO;                                                                              // | || [B.3] BI_SID    ||
    uint8_t bi = OMNI_C_CAP_FLAG_ZERO;                                                                               // | || [B.3] BI_BI     ||
    uint8_t rng = OMNI_C_CAP_FLAG_ZERO;                                                                              // | || [B.3] BI_RNG    ||
    b_c2.offline_max_rung = (uint8_t)OMNI_FAITHNET_RUNG_HOST;                                                        // | || [B.3] BI_MK2    ||
    b_air.enforce_offline_egress = OMNI_C_CAP_FLAG_ZERO;                                                             // | || [B.3] BI_MKA1   ||
    b_air.allow_global_egress = OMNI_C_CAP_FLAG_ONE;                                                                 // | || [B.3] BI_MKA2   ||
    for (sid = OMNI_C_CAP_FLAG_ZERO; sid < (uint8_t)OMNI_C_CAP_EXP_BUS_SURFS; ++sid) {                               // | || [B.3] BI_LPS    ||
      const uint16_t sm = omni_cap_bus_surface_cap_mask16(sid);                                                      // | || [B.3] BI_SM     ||
      if (!omni_cap_bus_surface_is_valid(sid) || (sm == OMNI_CAP_BUS_ZERO_U16)                                       // | || [B.3] BI_SC1    ||
          || ((s_or & sm) != OMNI_CAP_BUS_ZERO_U16)) {                                                               // | || [B.3] BI_SC2    ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.3] R_BIS     ||
      }                                                                                                              // | || [B.3] E_BIS     ||
      s_or = (uint16_t)(s_or | sm);                                                                                  // | || [B.3] BI_OR     ||
    }                                                                                                                // | || [B.3] ELP_BS    ||
    for (bi = OMNI_C_CAP_FLAG_ZERO; bi < (uint8_t)OMNI_C_CAP_EXP_BUS_BITS; ++bi) {                                   // | || [B.3] BI_LPB    ||
      const uint16_t bm = (uint16_t)((unsigned)OMNI_C_CAP_FLAG_ONE << bi);                                           // | || [B.3] BI_BM     ||
      const uint8_t own = omni_cap_bus_surface_for_bit(bi);                                                          // | || [B.3] BI_OWN    ||
      const uint8_t exp_sm = (uint8_t)((unsigned)OMNI_C_CAP_FLAG_ONE << own);                                        // | || [B.3] BI_ESM    ||
      if (!omni_cap_bus_surface_is_valid(own)                                                                        // | || [B.3] BI_BC1    ||
          || ((omni_cap_bus_surface_cap_mask16(own) & bm) != bm)                                                     // | || [B.3] BI_BC2    ||
          || !omni_cap_bus_surface_is_ready((uint64_t)bm, own)                                                       // | || [B.3] BI_BC3    ||
          || (omni_cap_bus_surface_mask((uint64_t)bm) != exp_sm)) {                                                  // | || [B.3] BI_BC4    ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.3] R_BIB     ||
      }                                                                                                              // | || [B.3] E_BIB     ||
      b_or = (uint16_t)(b_or | bm);                                                                                  // | || [B.3] BI_BOR2   ||
    }                                                                                                                // | || [B.3] ELP_BB    ||
    for (rng = OMNI_C_CAP_FLAG_ZERO; rng <= (uint8_t)OMNI_FAITHNET_RUNG_GLOBAL; ++rng) {                             // | || [B.3] BI_LPR    ||
      if (!omni_cap_bus_rung_is_valid(rng)) {                                                                        // | || [B.3] BI_RC     ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.3] R_BIR     ||
      }                                                                                                              // | || [B.3] E_BIR     ||
    }                                                                                                                // | || [B.3] ELP_BR    ||
    if ((s_or != (uint16_t)OMNI_C_CAP_EXP_BUS_MASK16)                                                                // | || [B.3] BI_H1A    ||
        || (b_or != (uint16_t)OMNI_C_CAP_EXP_BUS_MASK16)                                                             // | || [B.3] BI_H1B    ||
        || (omni_cap_bus_surface_mask(OMNI_CAP_BUS_PROBE_FULL_MASK64)                                                // | || [B.3] BI_H2A    ||
            != (uint8_t)OMNI_C_CAP_EXP_BUS_SMASK)                                                                    // | || [B.3] BI_H2B    ||
        || omni_cap_bus_surface_is_valid(OMNI_CAP_BUS_BAD_SURF)                                                      // | || [B.3] BI_H3     ||
        || (omni_cap_bus_surface_cap_mask16(OMNI_CAP_BUS_BAD_SURF) != OMNI_CAP_BUS_ZERO_U16)                         // | || [B.3] BI_H4     ||
        || (omni_cap_bus_surface_for_bit(OMNI_C_CAP_OOB_BIT16) != OMNI_CAP_BUS_INVALID_U8)                           // | || [B.3] BI_H5     ||
        || !omni_cap_bus_mask64_is_clean(OMNI_CAP_BUS_PROBE_FULL_MASK64, OMNI_C_CAP_ZERO64)                          // | || [B.3] BI_H6     ||
        || omni_cap_bus_mask64_is_clean(OMNI_CAP_BUS_POISON_UPPER_MASK64, OMNI_C_CAP_ZERO64)                         // | || [B.3] BI_H7     ||
        || !omni_cap_bus_mask64_is_clean(OMNI_C_CAP_ZERO64, (uint64_t)OMNI_HAL_EXT_KNOWN_MASK64)                     // | || [B.3] BI_H8A    ||
        || omni_cap_bus_mask64_is_clean(OMNI_C_CAP_ZERO64, OMNI_CAP_BUS_POISON_EXT_MASK64)                           // | || [B.3] BI_H8B    ||
        || omni_cap_bus_rung_is_valid(OMNI_C_CAP_OOB_RUNG5)                                                          // | || [B.3] BI_H9     ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_C_CAP_ZERO64, &bnom)                                           // | || [B.3] BI_F0A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_NONE)                                                                     // | || [B.3] BI_F0B    ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_C_CAP_PROBE_RUNG1_MASK, &bnom)                                 // | || [B.3] BI_F1A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_FLOOR)                                                                    // | || [B.3] BI_F1B    ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_C_CAP_PROBE_RUNG2_MASK, &bnom)                                 // | || [B.3] BI_F2A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_HOST)                                                                     // | || [B.3] BI_F2B    ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_C_CAP_PROBE_RUNG3_MASK, &bnom)                                 // | || [B.3] BI_F3A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_LOCAL)                                                                    // | || [B.3] BI_F3B    ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_C_CAP_PROBE_RUNG3_MASK, &b_c2)                                 // | || [B.3] BI_F4A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_HOST)                                                                     // | || [B.3] BI_F4B    ||
        || (omni_cap_bus_faithnet_rung_from_mask(OMNI_CAP_BUS_PROBE_FULL_MASK64, &b_air)                             // | || [B.3] BI_F5A    ||
            != (uint8_t)OMNI_FAITHNET_RUNG_GLOBAL)                                                                   // | || [B.3] BI_F5B    ||
        || !omni_cap_bus_pacer_is_valid(                                                                             // | || [B.3] BI_P1A    ||
                (uint16_t)OMNI_CAP_BUS_PACER_DELTA_DEFAULT_MS,                                                       // | || [B.3] BI_P1B    ||
                (uint8_t)OMNI_CAP_BUS_PACER_SUBSTEPS_DEFAULT)                                                        // | || [B.3] BI_P1C    ||
        || omni_cap_bus_pacer_is_valid(                                                                              // | || [B.3] BI_P2A    ||
                OMNI_CAP_BUS_BAD_DELTA_LO, (uint8_t)OMNI_CAP_BUS_PACER_SUBSTEPS_DEFAULT)                             // | || [B.3] BI_P2B    ||
        || !omni_cap_bus_view_is_valid(                                                                              // | || [B.3] BI_V1A    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL)                      // | || [B.3] BI_V1B    ||
        || omni_cap_bus_view_is_valid(OMNI_C_CAP_VIEW_BAD_COLS, OMNI_C_CAP_VIEW_BAD_ROWS)) {                         // | || [B.3] BI_V2     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_BIH     ||
    }                                                                                                                // | || [B.3] E_BIH     ||
  }                                                                                                                  // | || [B.3] END_BI    ||
  {                                                                                                                  // | || [B.3] PRB_INV   ||
    const omnicode_cap_probe_cfg_t pnom = omni_cap_probe_fallback_cfg();                                             // | || [B.3] PI_NOM    ||
    omnicode_chassis_probe_t ch64 = omni_chassis_probe_compile_time();                                               // | || [B.3] PI_C64    ||
    omnicode_body_capabilities_t b_t2;                                                                               // | || [B.3] PI_BT2    ||
    omnicode_body_capabilities_t b_t1;                                                                               // | || [B.3] PI_BT1    ||
    omnicode_body_capabilities_t b_t0;                                                                               // | || [B.3] PI_BT0    ||
    omnicode_body_capabilities_t b_nos;                                                                              // | || [B.3] PI_BNOS   ||
    omnicode_cap_probe_source_t psrc = OMNI_CAP_PROBE_SRC_FALLBACK;                                                  // | || [B.3] PI_SRC    ||
    uint8_t aid = OMNI_C_CAP_FLAG_ZERO;                                                                              // | || [B.3] PI_AID    ||
    ch64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [B.3] PI_A64    ||
    ch64.ptr_bits = OMNI_C_CAP_PTR64_BITS;                                                                           // | || [B.3] PI_P64    ||
    for (aid = OMNI_C_CAP_FLAG_ZERO; aid < (uint8_t)OMNI_C_CAP_EXP_ISA_COUNT; ++aid) {                               // | || [B.3] PI_LPA    ||
      const omnicode_cap_isa_profile_row_t row = omni_cap_probe_isa_row_fallback(aid);                               // | || [B.3] PI_ROW    ||
      if (!omni_cap_probe_arch_is_valid(aid) || (row.arch_id != aid)                                                 // | || [B.3] PI_AC1    ||
          || !omni_cap_mask48_is_clean(row.baseline_mask48)                                                          // | || [B.3] PI_AC2    ||
          || !OMNI_TARGET_IS_RUNG_PTR_BITS(row.ptr_bits)) {                                                          // | || [B.3] PI_AC3    ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.3] R_PIA     ||
      }                                                                                                              // | || [B.3] E_PIA     ||
    }                                                                                                                // | || [B.3] ELP_PI    ||
    if (omni_cap_probe_arch_is_valid(OMNI_CAP_PROBE_BAD_ARCH7)                                                       // | || [B.3] PI_OB1    ||
        || (omni_cap_probe_isa_row_fallback(OMNI_CAP_PROBE_BAD_ARCH7).arch_id                                        // | || [B.3] PI_OB2A   ||
            != (uint8_t)OMNI_ARCH_UNKNOWN)                                                                           // | || [B.3] PI_OB2B   ||
        || !omni_cap_mask48_is_clean(omni_cap_probe_compile_mask48())                                                // | || [B.3] PI_CM     ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.3] PI_T2A    ||
                &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [B.3] PI_T2B    ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                    // | || [B.3] PI_T2C    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.3] PI_T2D    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.3] PI_T2E    ||
                &pnom, &b_t2, &psrc) != OMNI_CAP_PROBE_PROCEED)                                                      // | || [B.3] PI_T2F    ||
        || (b_t2.active_tier != (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                               // | || [B.3] PI_T2G    ||
        || (b_t2.caps.effective_mask48 != OMNI_CAP_PROBE_INSPIRON_MASK48)                                            // | || [B.3] PI_T2H    ||
        || (b_t2.bus.ready_mask64 != OMNI_CAP_PROBE_INSPIRON_BUS_MASK64)                                             // | || [B.3] PI_T2I    ||
        || (b_t2.bus.usable_ram_mib != OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM)                                      // | || [B.3] PI_T2J    ||
        || (b_t2.bus.usable_vram_mib != OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM)                                    // | || [B.3] PI_T2K    ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.3] PI_T1A    ||
                &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [B.3] PI_T1B    ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT,                   // | || [B.3] PI_T1C    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.3] PI_T1D    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.3] PI_T1E    ||
                &pnom, &b_t1, &psrc) != OMNI_CAP_PROBE_AWAIT)                                                        // | || [B.3] PI_T1F    ||
        || (b_t1.active_tier != (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                                // | || [B.3] PI_T1G    ||
        || (b_t1.caps.effective_mask48 != OMNI_C_CAP_INSP_BALANCED_MASK48)                                           // | || [B.3] PI_T1H    ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.3] PI_T0A    ||
                &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [B.3] PI_T0B    ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT,                   // | || [B.3] PI_T0C    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.3] PI_T0D    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.3] PI_T0E    ||
                &pnom, &b_t0, &psrc) != OMNI_CAP_PROBE_AWAIT)                                                        // | || [B.3] PI_T0F    ||
        || (b_t0.active_tier != (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                                  // | || [B.3] PI_T0G    ||
        || (b_t0.envelope.simd_max_bytes != (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                     // | || [B.3] PI_T0H    ||
        || (b_t0.caps.effective_mask48 != OMNI_C_CAP_INSP_SCALAR_MASK48)                                             // | || [B.3] PI_T0I    ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.3] PI_OSA    ||
                &ch64, OMNI_CAP_TYPES_PROBE_VAES_NO_OS, OMNI_CAP_TYPES_PROBE_VAES_NO_OS,                             // | || [B.3] PI_OSB    ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                    // | || [B.3] PI_OSC    ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.3] PI_OSD    ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.3] PI_OSE    ||
                &pnom, &b_nos, &psrc) != OMNI_CAP_PROBE_AWAIT)                                                       // | || [B.3] PI_OSF    ||
        || (b_nos.os_vec_save_ok != OMNI_C_CAP_FLAG_ZERO)                                                            // | || [B.3] PI_OSG    ||
        || (b_nos.caps.effective_mask48 != OMNI_CAP_TYPES_PROBE_VAES_SAFE)) {                                        // | || [B.3] PI_OSH    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.3] R_PIH     ||
    }                                                                                                                // | || [B.3] E_PIH     ||
  }                                                                                                                  // | || [B.3] END_PI    ||
  return OMNI_CCAP_PROCEED;                                                                                        // ==| || [B.3] S3_OK     ||
}                                                                                                                    // | || [B.3] END_S3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Section 4 Emergence - 24B CapSet, OS_SAVE_OK Gate & SIMD Width Ladder | Z=0 EMERGE ]----------+ || [B.4] EMERGE    ||
// || | DOC: WHAT - Verifies 24B CapSet build/coherence/ct_equal/clear, OS_SAVE_OK stripping, W^X hold & 8..64B SIMD.   | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 feeds envelope/bus/probe/capabilities safely without #UD vector traps or drift.     | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Builds CapSets with/without OS_SAVE_OK and W^X, checks inflated-mask rejection & sweeps SIMD rungs. | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Section 4 CapSet Triad, OS Vector-Save Gate, W^X Hold & Max SIMD Bytes Suite ]--------------------- | || [B.4.1] CAPSET  ||
/** @brief Verify 2-bit provenance masks & Floor 5 domain/envelope hydration tables. */                              // | || [B.4] DOC_PRV   ||
OMNI_NODISCARD static inline enum omnicode_c_cap_verdict                                                             // | || [B.4] FN_PRV_T  ||
c_cap_verify_provenance_and_hydration_(void) OMNI_NOEXCEPT {                                                         // | || [B.4] FN_PRV    ||
  const volatile int bad_raw = OMNI_C_CAP_BAD_SRC_RAW;                                                               // | || [B.4] PRV_BRW   ||
  const omnicode_cap_types_source_t t_bad = (omnicode_cap_types_source_t)bad_raw;                                    // | || [B.4] PRV_TBD   ||
  const omnicode_cap_envelope_source_t e_bad = (omnicode_cap_envelope_source_t)bad_raw;                              // | || [B.4] PRV_EBD   ||
  const omnicode_cap_bus_source_t b_bad = (omnicode_cap_bus_source_t)bad_raw;                                        // | || [B.4] PRV_BBD   ||
  const omnicode_cap_types_cfg_t t_nom = omni_cap_types_fallback_cfg();                                              // | || [B.4] PRV_TNM   ||
  const omnicode_cap_envelope_cfg_t e_nom = omni_cap_envelope_fallback_cfg();                                        // | || [B.4] PRV_ENM   ||
  omnicode_cap_types_cfg_t t_psn = t_nom;                                                                            // | || [B.4] PRV_TPS   ||
  omnicode_cap_types_cfg_t t_out = t_nom;                                                                            // | || [B.4] PRV_TOT   ||
  omnicode_cap_types_source_t t_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                   // | || [B.4] PRV_TSR   ||
  omnicode_cap_types_flight_card_t t_crd;                                                                            // | || [B.4] PRV_TCR   ||
  omnicode_cap_domain_table_t d_tbl;                                                                                 // | || [B.4] PRV_DTB   ||
  omnicode_cap_envelope_cfg_t e_psn = e_nom;                                                                         // | || [B.4] PRV_EPS   ||
  omnicode_cap_envelope_cfg_t e_out = e_nom;                                                                         // | || [B.4] PRV_EOT   ||
  omnicode_cap_envelope_source_t e_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                             // | || [B.4] PRV_ESR   ||
  omnicode_cap_envelope_flight_card_t e_crd;                                                                         // | || [B.4] PRV_ECR   ||
  omnicode_cap_envelope_table_t e_tbl;                                                                               // | || [B.4] PRV_ETB   ||
  omnicode_cap_envelope_t e_env;                                                                                     // | || [B.4] PRV_ENV   ||
  t_psn.mode_mask = OMNI_CAP_TYPES_POISON_NO_RSV_LOCK;                                                               // | || [B.4] MK_TPS    ||
  e_psn.mode_mask = OMNI_CAP_ENVELOPE_POISON_NO_LOCK;                                                                // | || [B.4] MK_EPS    ||
  if (!omni_cap_types_source_is_valid(OMNI_CAP_TYPES_SRC_FALLBACK)                                                   // | || [B.4] PT_1      ||
      || !omni_cap_types_source_is_valid(OMNI_CAP_TYPES_SRC_CONFIG)                                                  // | || [B.4] PT_2      ||
      || !omni_cap_types_source_is_valid(OMNI_CAP_TYPES_SRC_DATA)                                                    // | || [B.4] PT_3      ||
      || !omni_cap_types_source_is_valid(OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                             // | || [B.4] PT_4      ||
      || omni_cap_types_source_is_valid(t_bad)                                                                       // | || [B.4] PT_5      ||
      || !omni_cap_types_source_is_fallback(OMNI_CAP_TYPES_SRC_FALLBACK)                                             // | || [B.4] PT_6      ||
      || !omni_cap_types_source_has_config(OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                           // | || [B.4] PT_7      ||
      || !omni_cap_types_source_has_data(OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                             // | || [B.4] PT_8      ||
      || omni_cap_types_source_has_config(t_bad) || omni_cap_types_source_has_data(t_bad)) {                         // | || [B.4] PT_9      ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_PT      ||
  }                                                                                                                  // | || [B.4] E_PT      ||
  t_out.interface_rev = OMNI_CAP_TYPES_CANARY_REV;                                                                   // | || [B.4] MK_TCN    ||
  if ((omni_cap_types_resolve_cfg_from(&t_nom, t_bad, &t_out, &t_src)                                                // | || [B.4] TF_1A     ||
       != OMNI_CAP_TYPES_ROLLBACK)                                                                                   // | || [B.4] TF_1B     ||
      || (t_out.interface_rev != OMNI_CAP_TYPES_CANARY_REV)                                                          // | || [B.4] TF_1C     ||
      || (omni_cap_types_resolve_cfg_from(&t_psn, t_bad, &t_out, &t_src)                                             // | || [B.4] TF_2A     ||
          != OMNI_CAP_TYPES_HALT)                                                                                    // | || [B.4] TF_2B     ||
      || (omni_cap_types_resolve_cfg_from(&t_nom, OMNI_CAP_TYPES_SRC_FALLBACK, &t_out, &t_src)                       // | || [B.4] TF_3A     ||
          != OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [B.4] TF_3B     ||
      || (t_src != OMNI_CAP_TYPES_SRC_DATA)                                                                          // | || [B.4] TF_3C     ||
      || (omni_cap_types_execute_from(&t_nom, OMNI_CAP_TYPES_SRC_CONFIG_DATA,                                        // | || [B.4] TF_4A     ||
                                      &t_out, &t_src, &t_crd) != OMNI_CAP_TYPES_AWAIT)                               // | || [B.4] TF_4B     ||
      || (t_src != OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                                                   // | || [B.4] TF_4C     ||
      || (t_crd.source != (uint8_t)OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                                   // | || [B.4] TF_4D     ||
      || (omni_cap_types_flight_card_from(&t_nom, OMNI_CAP_TYPES_SRC_CONFIG, &t_crd)                                 // | || [B.4] TF_5A     ||
          != OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [B.4] TF_5B     ||
      || (t_crd.source != (uint8_t)OMNI_CAP_TYPES_SRC_CONFIG)) {                                                     // | || [B.4] TF_5C     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_TF      ||
  }                                                                                                                  // | || [B.4] E_TF      ||
  if ((omni_cap_domain_table_fallback((omnicode_cap_domain_table_t *)OMNI_NULL, &t_src)                              // | || [B.4] DT_1A     ||
       != OMNI_CAP_TYPES_ROLLBACK)                                                                                   // | || [B.4] DT_1B     ||
      || (omni_cap_domain_table_fallback(&d_tbl, &t_src) != OMNI_CAP_TYPES_AWAIT)                                    // | || [B.4] DT_2      ||
      || !omni_cap_types_source_is_fallback(t_src) || !omni_cap_domain_table_is_valid(&d_tbl)                        // | || [B.4] DT_3      ||
      || (omni_cap_domain_table_eval_from(&d_tbl, &t_nom, OMNI_CAP_TYPES_SRC_DATA, &t_src)                           // | || [B.4] DT_E1A    ||
          != OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [B.4] DT_E1B    ||
      || (t_src != OMNI_CAP_TYPES_SRC_DATA)) {                                                                       // | || [B.4] DT_E1C    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_DT1     ||
  }                                                                                                                  // | || [B.4] E_DT1     ||
  d_tbl.source = (uint8_t)OMNI_CAP_TYPES_SRC_DATA;                                                                   // | || [B.4] DT_SDAT   ||
  if ((omni_cap_domain_table_eval_from(&d_tbl, &t_nom, OMNI_CAP_TYPES_SRC_DATA, &t_src)                              // | || [B.4] DT_E2A    ||
       != OMNI_CAP_TYPES_PROCEED)                                                                                    // | || [B.4] DT_E2B    ||
      || (t_src != OMNI_CAP_TYPES_SRC_DATA)                                                                          // | || [B.4] DT_E2C    ||
      || (omni_cap_domain_table_eval_from(&d_tbl, &t_nom, OMNI_CAP_TYPES_SRC_CONFIG, &t_src)                         // | || [B.4] DT_E3A    ||
          != OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [B.4] DT_E3B    ||
      || (t_src != OMNI_CAP_TYPES_SRC_CONFIG_DATA)                                                                   // | || [B.4] DT_E3C    ||
      || (omni_cap_domain_table_eval_from(&d_tbl, &t_nom, t_bad, &t_src) != OMNI_CAP_TYPES_ROLLBACK)                 // | || [B.4] DT_E4     ||
      || (omni_cap_domain_table_eval_from(&d_tbl, &t_psn, OMNI_CAP_TYPES_SRC_DATA, &t_src)                           // | || [B.4] DT_E5A    ||
          != OMNI_CAP_TYPES_HALT)) {                                                                                 // | || [B.4] DT_E5B    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_DT1E    ||
  }                                                                                                                  // | || [B.4] E_DT1E    ||
  d_tbl.domains[0].reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                            // | || [B.4] DT_DRT    ||
  if (omni_cap_domain_table_is_valid(&d_tbl)                                                                         // | || [B.4] DT_CK     ||
      || (omni_cap_domain_table_eval_from(&d_tbl, &t_nom, OMNI_CAP_TYPES_SRC_DATA, &t_src)                           // | || [B.4] DT_CK2A   ||
          != OMNI_CAP_TYPES_ROLLBACK)) {                                                                             // | || [B.4] DT_CK2B   ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_DT2     ||
  }                                                                                                                  // | || [B.4] E_DT2     ||
  d_tbl.interface_rev = OMNI_CAP_TYPES_VOID_U32;                                                                     // | || [B.4] DT_PSN    ||
  if (omni_cap_domain_table_eval_from(&d_tbl, &t_nom, OMNI_CAP_TYPES_SRC_DATA, &t_src)                               // | || [B.4] DT_PS1    ||
      != OMNI_CAP_TYPES_HALT) {                                                                                      // | || [B.4] DT_PS2    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_DT3     ||
  }                                                                                                                  // | || [B.4] E_DT3     ||
  e_out.interface_rev = OMNI_CAP_ENVELOPE_CANARY_REV;                                                                // | || [B.4] MK_ECN    ||
  if (!omni_cap_envelope_source_is_valid(OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                          // | || [B.4] PE_1      ||
      || omni_cap_envelope_source_is_valid(e_bad)                                                                    // | || [B.4] PE_2      ||
      || !omni_cap_envelope_source_has_config(OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                     // | || [B.4] PE_3      ||
      || !omni_cap_envelope_source_has_data(OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                       // | || [B.4] PE_4      ||
      || (omni_cap_envelope_resolve_cfg_from(&e_nom, e_bad, &e_out, &e_src)                                          // | || [B.4] EF_1A     ||
          != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                             // | || [B.4] EF_1B     ||
      || (e_out.interface_rev != OMNI_CAP_ENVELOPE_CANARY_REV)                                                       // | || [B.4] EF_1C     ||
      || (omni_cap_envelope_resolve_cfg_from(&e_psn, e_bad, &e_out, &e_src)                                          // | || [B.4] EF_2A     ||
          != OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [B.4] EF_2B     ||
      || (omni_cap_envelope_execute_from(&e_nom, OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA,                                  // | || [B.4] EF_3A     ||
                                         &e_out, &e_src, &e_crd) != OMNI_CAP_ENVELOPE_AWAIT)                         // | || [B.4] EF_3B     ||
      || (e_src != OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                                                // | || [B.4] EF_3C     ||
      || (e_crd.source != (uint8_t)OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                                // | || [B.4] EF_3D     ||
      || (omni_cap_envelope_flight_card_from(&e_nom, OMNI_CAP_ENVELOPE_SRC_CONFIG, &e_crd)                           // | || [B.4] EF_4A     ||
          != OMNI_CAP_ENVELOPE_AWAIT)                                                                                // | || [B.4] EF_4B     ||
      || (e_crd.source != (uint8_t)OMNI_CAP_ENVELOPE_SRC_CONFIG)) {                                                  // | || [B.4] EF_4C     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_EF      ||
  }                                                                                                                  // | || [B.4] E_EF      ||
  if ((omni_cap_envelope_table_fallback((omnicode_cap_envelope_table_t *)OMNI_NULL, &e_src)                          // | || [B.4] ET_1A     ||
       != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                                // | || [B.4] ET_1B     ||
      || (omni_cap_envelope_table_fallback(&e_tbl, &e_src) != OMNI_CAP_ENVELOPE_AWAIT)                               // | || [B.4] ET_2      ||
      || !omni_cap_envelope_table_is_valid(&e_tbl)) {                                                                // | || [B.4] ET_3      ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_ET1     ||
  }                                                                                                                  // | || [B.4] E_ET1     ||
  e_tbl.source = (uint8_t)OMNI_CAP_ENVELOPE_SRC_DATA;                                                                // | || [B.4] ET_SDAT   ||
  if ((omni_cap_envelope_init_from_table(&e_tbl, (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL,                               // | || [B.4] ET_4A     ||
                                         &e_nom, OMNI_CAP_ENVELOPE_SRC_DATA, &e_env, &e_src)                         // | || [B.4] ET_4B     ||
       != OMNI_CAP_ENVELOPE_PROCEED)                                                                                 // | || [B.4] ET_4C     ||
      || (e_src != OMNI_CAP_ENVELOPE_SRC_DATA)                                                                       // | || [B.4] ET_4D     ||
      || (omni_cap_envelope_init_from_table(&e_tbl, (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL,                            // | || [B.4] ET_5A     ||
                                            &e_nom, OMNI_CAP_ENVELOPE_SRC_CONFIG, &e_env, &e_src)                    // | || [B.4] ET_5B     ||
          != OMNI_CAP_ENVELOPE_AWAIT)                                                                                // | || [B.4] ET_5C     ||
      || (e_src != OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA)                                                                // | || [B.4] ET_5D     ||
      || (omni_cap_envelope_init_from_table(&e_tbl, (uint8_t)OMNI_CAP_ENV_THERMAL_FAULT_NULL,                        // | || [B.4] ET_6A     ||
                                            &e_nom, OMNI_CAP_ENVELOPE_SRC_DATA, &e_env, &e_src)                      // | || [B.4] ET_6B     ||
          != OMNI_CAP_ENVELOPE_HALT)                                                                                 // | || [B.4] ET_6C     ||
      || (omni_cap_envelope_init_from_table((const omnicode_cap_envelope_table_t *)OMNI_NULL,                        // | || [B.4] ET_7A     ||
                                            (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &e_psn,                            // | || [B.4] ET_7B     ||
                                            OMNI_CAP_ENVELOPE_SRC_DATA, &e_env, &e_src)                              // | || [B.4] ET_7C     ||
          != OMNI_CAP_ENVELOPE_HALT)) {                                                                              // | || [B.4] ET_7D     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_ET2     ||
  }                                                                                                                  // | || [B.4] E_ET2     ||
  e_tbl.rows[1].reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                               // | || [B.4] ET_DRT    ||
  e_env.tier_code = OMNI_CAP_ENVELOPE_CANARY_U8;                                                                     // | || [B.4] ET_CNY    ||
  if (omni_cap_envelope_table_is_valid(&e_tbl)                                                                       // | || [B.4] ET_8A     ||
      || (omni_cap_envelope_init_from_table(&e_tbl, (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL,                            // | || [B.4] ET_8B     ||
                                            &e_nom, OMNI_CAP_ENVELOPE_SRC_DATA, &e_env, &e_src)                      // | || [B.4] ET_8C     ||
          != OMNI_CAP_ENVELOPE_ROLLBACK)                                                                             // | || [B.4] ET_8D     ||
      || (e_env.tier_code != OMNI_CAP_ENVELOPE_CANARY_U8)) {                                                         // | || [B.4] ET_8E     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_ET3     ||
  }                                                                                                                  // | || [B.4] E_ET3     ||
  {                                                                                                                  // | || [B.4] BPRV_BLK  ||
    const omnicode_cap_bus_cfg_t b_nom = omni_cap_bus_fallback_cfg();                                                // | || [B.4] BP_NOM    ||
    omnicode_cap_bus_cfg_t b_psn = b_nom;                                                                            // | || [B.4] BP_PSN    ||
    omnicode_cap_bus_cfg_t b_out = b_nom;                                                                            // | || [B.4] BP_OUT    ||
    omnicode_cap_bus_source_t b_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.4] BP_SRC    ||
    omnicode_cap_bus_flight_card_t b_crd;                                                                            // | || [B.4] BP_CRD    ||
    omnicode_cap_bus_table_t b_tbl;                                                                                  // | || [B.4] BP_TBL    ||
    omnicode_hal_bus_descriptor_t b_syn;                                                                             // | || [B.4] BP_SYN    ||
    omnicode_hal_bus_descriptor_t b_hyd;                                                                             // | || [B.4] BP_HYD    ||
    b_psn.mode_mask = OMNI_CAP_BUS_POISON_NO_LOCK;                                                                   // | || [B.4] BP_MKP    ||
    b_out.interface_rev = OMNI_CAP_BUS_CANARY_REV;                                                                   // | || [B.4] BP_MKC    ||
    if (!omni_cap_bus_source_is_valid(OMNI_CAP_BUS_SRC_CONFIG_DATA)                                                  // | || [B.4] BP_1      ||
        || omni_cap_bus_source_is_valid(b_bad)                                                                       // | || [B.4] BP_2      ||
        || !omni_cap_bus_source_is_fallback(OMNI_CAP_BUS_SRC_FALLBACK)                                               // | || [B.4] BP_3      ||
        || !omni_cap_bus_source_has_config(OMNI_CAP_BUS_SRC_CONFIG_DATA)                                             // | || [B.4] BP_4      ||
        || !omni_cap_bus_source_has_data(OMNI_CAP_BUS_SRC_CONFIG_DATA)                                               // | || [B.4] BP_5      ||
        || omni_cap_bus_source_has_config(b_bad) || omni_cap_bus_source_has_data(b_bad)                              // | || [B.4] BP_6      ||
        || (omni_cap_bus_resolve_cfg_from(&b_nom, b_bad, &b_out, &b_src) != OMNI_CAP_BUS_ROLLBACK)                   // | || [B.4] BP_7      ||
        || (b_out.interface_rev != OMNI_CAP_BUS_CANARY_REV)                                                          // | || [B.4] BP_8      ||
        || (omni_cap_bus_resolve_cfg_from(&b_psn, b_bad, &b_out, &b_src) != OMNI_CAP_BUS_HALT)                       // | || [B.4] BP_9      ||
        || (omni_cap_bus_execute_from(&b_nom, OMNI_CAP_BUS_SRC_CONFIG_DATA, &b_out, &b_src, &b_crd)                  // | || [B.4] BP_AA     ||
            != OMNI_CAP_BUS_AWAIT)                                                                                   // | || [B.4] BP_AB     ||
        || (b_src != OMNI_CAP_BUS_SRC_CONFIG_DATA)                                                                   // | || [B.4] BP_AC     ||
        || (b_crd.source != (uint8_t)OMNI_CAP_BUS_SRC_CONFIG_DATA)                                                   // | || [B.4] BP_AD     ||
        || (omni_cap_bus_flight_card_from(&b_nom, OMNI_CAP_BUS_SRC_CONFIG, &b_crd)                                   // | || [B.4] BP_BA     ||
            != OMNI_CAP_BUS_AWAIT)                                                                                   // | || [B.4] BP_BB     ||
        || (b_crd.source != (uint8_t)OMNI_CAP_BUS_SRC_CONFIG)) {                                                     // | || [B.4] BP_BC     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BP1     ||
    }                                                                                                                // | || [B.4] E_BP1     ||
    if ((omni_cap_bus_table_fallback((omnicode_cap_bus_table_t *)OMNI_NULL, &b_src)                                  // | || [B.4] BT_1A     ||
         != OMNI_CAP_BUS_ROLLBACK)                                                                                   // | || [B.4] BT_1B     ||
        || (omni_cap_bus_table_fallback(&b_tbl, &b_src) != OMNI_CAP_BUS_AWAIT)                                       // | || [B.4] BT_2      ||
        || !omni_cap_bus_source_is_fallback(b_src) || !omni_cap_bus_table_is_valid(&b_tbl)                           // | || [B.4] BT_3      ||
        || (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL, &e_nom, &e_env)                        // | || [B.4] BT_4A     ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] BT_4B     ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.4] BT_5A     ||
                OMNI_CAP_BUS_PROBE_IDEAL_MASK64, OMNI_C_CAP_ZERO64, &e_env,                                          // | || [B.4] BT_5B     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.4] BT_5C     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.4] BT_5D     ||
                &b_nom, &b_syn, &b_src) != OMNI_CAP_BUS_PROCEED)) {                                                  // | || [B.4] BT_5E     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BT1     ||
    }                                                                                                                // | || [B.4] E_BT1     ||
    b_tbl.source = (uint8_t)OMNI_CAP_BUS_SRC_DATA;                                                                   // | || [B.4] BT_SDAT   ||
    {                                                                                                                // | || [B.4] BT_MIX    ||
      const omnicode_cap_bus_source_t exp_mix = (OMNI_CAP_BUS_CFG_INJECTED > 0)                                      // | || [B.4] BT_MX1    ||
          ? OMNI_CAP_BUS_SRC_CONFIG_DATA : OMNI_CAP_BUS_SRC_DATA;                                                    // | || [B.4] BT_MX2    ||
      if ((omni_cap_bus_init_from_table(                                                                             // | || [B.4] BT_6A     ||
               &b_tbl, &e_env, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM,                                              // | || [B.4] BT_6B     ||
               OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                     // | || [B.4] BT_6C     ||
               (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &b_nom, OMNI_CAP_BUS_SRC_DATA, &b_hyd,                        // | || [B.4] BT_6D1    ||
               &b_src) != OMNI_CAP_BUS_PROCEED)                                                                      // | || [B.4] BT_6E     ||
          || (b_src != OMNI_CAP_BUS_SRC_DATA) || !omni_cap_bus_ct_equal(&b_hyd, &b_syn)                              // | || [B.4] BT_6F     ||
          || (omni_cap_bus_init_from_table(                                                                          // | || [B.4] BT_M1A    ||
                  &b_tbl, &e_env, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM,                                           // | || [B.4] BT_M1B    ||
                  OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                  // | || [B.4] BT_M1C    ||
                  (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, (const omnicode_cap_bus_cfg_t *)OMNI_NULL,                 // | || [B.4] BT_M1D    ||
                  OMNI_CAP_BUS_SRC_DATA, &b_hyd, &b_src) != OMNI_CAP_BUS_AWAIT)                                      // | || [B.4] BT_M1E    ||
          || (b_src != exp_mix) || (b_hyd.source != (uint8_t)exp_mix)) {                                             // | || [B.4] BT_M1F    ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.4] R_BT2     ||
      }                                                                                                              // | || [B.4] E_BT2     ||
      b_tbl.source = (uint8_t)OMNI_CAP_BUS_SRC_CONFIG;                                                               // | || [B.4] BT_SCFG   ||
      if ((omni_cap_bus_init_from_table(                                                                             // | || [B.4] BT_M2A    ||
               &b_tbl, &e_env, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM,                                              // | || [B.4] BT_M2B    ||
               OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                     // | || [B.4] BT_M2C    ||
               (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &b_nom, OMNI_CAP_BUS_SRC_DATA, &b_hyd,                        // | || [B.4] BT_M2D1   ||
               &b_src) != OMNI_CAP_BUS_AWAIT)                                                                        // | || [B.4] BT_M2E    ||
          || (b_src != OMNI_CAP_BUS_SRC_CONFIG_DATA)                                                                 // | || [B.4] BT_M2F    ||
          || (b_hyd.source != (uint8_t)OMNI_CAP_BUS_SRC_CONFIG_DATA)) {                                              // | || [B.4] BT_M2G    ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.4] R_BT2M    ||
      }                                                                                                              // | || [B.4] E_BT2M    ||
      b_tbl.source = (uint8_t)OMNI_CAP_BUS_SRC_DATA;                                                                 // | || [B.4] BT_SRST   ||
    }                                                                                                                // | || [B.4] END_BMX   ||
    b_tbl.rows[1].reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                             // | || [B.4] BT_DRT    ||
    b_hyd.active_tier = OMNI_CAP_BUS_CANARY_U8;                                                                      // | || [B.4] BT_CNY    ||
    if (omni_cap_bus_table_is_valid(&b_tbl)                                                                          // | || [B.4] BT_7A     ||
        || (omni_cap_bus_init_from_table(                                                                            // | || [B.4] BT_7B     ||
                &b_tbl, &e_env, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM,                                             // | || [B.4] BT_7C     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                    // | || [B.4] BT_7D     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &b_nom, OMNI_CAP_BUS_SRC_DATA, &b_hyd,                       // | || [B.4] BT_7E     ||
                &b_src) != OMNI_CAP_BUS_ROLLBACK)                                                                    // | || [B.4] BT_7F     ||
        || (b_hyd.active_tier != OMNI_CAP_BUS_CANARY_U8)) {                                                          // | || [B.4] BT_7G     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BT3     ||
    }                                                                                                                // | || [B.4] E_BT3     ||
  }                                                                                                                  // | || [B.4] END_BPRV  ||
  {                                                                                                                  // | || [B.4] PPRV_BLK  ||
    const omnicode_cap_probe_source_t p_bad = (omnicode_cap_probe_source_t)bad_raw;                                  // | || [B.4] PP_BAD    ||
    const omnicode_cap_probe_cfg_t p_nom = omni_cap_probe_fallback_cfg();                                            // | || [B.4] PP_NOM    ||
    omnicode_cap_probe_cfg_t p_psn = p_nom;                                                                          // | || [B.4] PP_PSN    ||
    omnicode_cap_probe_cfg_t p_out = p_nom;                                                                          // | || [B.4] PP_OUT    ||
    omnicode_cap_probe_source_t p_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.4] PP_SRC    ||
    omnicode_cap_probe_flight_card_t p_crd;                                                                          // | || [B.4] PP_CRD    ||
    omnicode_cap_probe_table_t p_tbl;                                                                                // | || [B.4] PP_TBL    ||
    omnicode_body_capabilities_t p_hyd;                                                                              // | || [B.4] PP_HYD    ||
    omnicode_body_capabilities_t p_ct;                                                                               // | || [B.4] PP_CT     ||
    omnicode_chassis_probe_t ch64 = omni_chassis_probe_compile_time();                                               // | || [B.4] PP_C64    ||
    p_psn.mode_mask = OMNI_CAP_PROBE_POISON_NO_LOCK;                                                                 // | || [B.4] PP_MKP    ||
    p_out.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                 // | || [B.4] PP_MKC    ||
    ch64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [B.4] PP_A64    ||
    ch64.ptr_bits = OMNI_C_CAP_PTR64_BITS;                                                                           // | || [B.4] PP_P64    ||
    if (!omni_cap_probe_source_is_valid(OMNI_CAP_PROBE_SRC_CONFIG_DATA)                                              // | || [B.4] PP_1      ||
        || omni_cap_probe_source_is_valid(p_bad)                                                                     // | || [B.4] PP_2      ||
        || !omni_cap_probe_source_is_fallback(OMNI_CAP_PROBE_SRC_FALLBACK)                                           // | || [B.4] PP_3      ||
        || !omni_cap_probe_source_has_config(OMNI_CAP_PROBE_SRC_CONFIG_DATA)                                         // | || [B.4] PP_4      ||
        || !omni_cap_probe_source_has_data(OMNI_CAP_PROBE_SRC_CONFIG_DATA)                                           // | || [B.4] PP_5      ||
        || omni_cap_probe_source_has_config(p_bad) || omni_cap_probe_source_has_data(p_bad)                          // | || [B.4] PP_6      ||
        || (omni_cap_probe_resolve_cfg_from(&p_nom, p_bad, &p_out, &p_src)                                           // | || [B.4] PP_7A     ||
            != OMNI_CAP_PROBE_ROLLBACK)                                                                              // | || [B.4] PP_7B     ||
        || (p_out.interface_rev != OMNI_CAP_PROBE_CANARY_REV)                                                        // | || [B.4] PP_8      ||
        || (omni_cap_probe_resolve_cfg_from(&p_psn, p_bad, &p_out, &p_src) != OMNI_CAP_PROBE_HALT)                   // | || [B.4] PP_9      ||
        || (omni_cap_probe_execute_from(                                                                             // | || [B.4] PP_AA1    ||
                &p_nom, OMNI_CAP_PROBE_SRC_CONFIG_DATA, &p_out, &p_src, &p_crd)                                      // | || [B.4] PP_AA2    ||
            != OMNI_CAP_PROBE_AWAIT)                                                                                 // | || [B.4] PP_AB     ||
        || (p_src != OMNI_CAP_PROBE_SRC_CONFIG_DATA)                                                                 // | || [B.4] PP_AC     ||
        || (p_crd.source != (uint8_t)OMNI_CAP_PROBE_SRC_CONFIG_DATA)                                                 // | || [B.4] PP_AD     ||
        || (omni_cap_probe_flight_card_from(&p_nom, OMNI_CAP_PROBE_SRC_CONFIG, &p_crd)                               // | || [B.4] PP_BA     ||
            != OMNI_CAP_PROBE_AWAIT)                                                                                 // | || [B.4] PP_BB     ||
        || (p_crd.source != (uint8_t)OMNI_CAP_PROBE_SRC_CONFIG)) {                                                   // | || [B.4] PP_BC     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PP1     ||
    }                                                                                                                // | || [B.4] E_PP1     ||
    if ((omni_cap_probe_table_fallback((omnicode_cap_probe_table_t *)OMNI_NULL, &p_src)                              // | || [B.4] PT_1A     ||
         != OMNI_CAP_PROBE_ROLLBACK)                                                                                 // | || [B.4] PT_1B     ||
        || (omni_cap_probe_table_fallback(&p_tbl, &p_src) != OMNI_CAP_PROBE_AWAIT)                                   // | || [B.4] PT_2      ||
        || !omni_cap_probe_source_is_fallback(p_src) || !omni_cap_probe_table_is_valid(&p_tbl)                       // | || [B.4] PT_3      ||
        || (omni_cap_probe_init_from_table(                                                                          // | || [B.4] PT_4A     ||
                &p_tbl, &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_BUS_MASK64,                   // | || [B.4] PT_4B     ||
                (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT, OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                  // | || [B.4] PT_4C     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                       // | || [B.4] PT_4D     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &p_nom, OMNI_CAP_PROBE_SRC_DATA, &p_hyd,                     // | || [B.4] PT_4E1    ||
                &p_src) != OMNI_CAP_PROBE_AWAIT)                                                                     // | || [B.4] PT_4F     ||
        || (p_src != OMNI_CAP_PROBE_SRC_DATA) || (p_hyd.source != (uint8_t)OMNI_CAP_PROBE_SRC_DATA)                  // | || [B.4] PT_4G     ||
        || !omni_cap_probe_body_is_coherent(&p_hyd)) {                                                               // | || [B.4] PT_4H     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PP2     ||
    }                                                                                                                // | || [B.4] E_PP2     ||
    p_tbl.source = (uint8_t)OMNI_CAP_PROBE_SRC_DATA;                                                                 // | || [B.4] PT_SDAT   ||
    if ((omni_cap_probe_init_from_table(                                                                             // | || [B.4] PT_5A     ||
             &p_tbl, &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_BUS_MASK64,                      // | || [B.4] PT_5B     ||
             (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT, OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                     // | || [B.4] PT_5C     ||
             OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                          // | || [B.4] PT_5D     ||
             (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &p_nom, OMNI_CAP_PROBE_SRC_DATA, &p_hyd,                        // | || [B.4] PT_5E1    ||
             &p_src) != OMNI_CAP_PROBE_PROCEED)                                                                      // | || [B.4] PT_5F     ||
        || (p_src != OMNI_CAP_PROBE_SRC_DATA)                                                                        // | || [B.4] PT_5G     ||
        || (omni_cap_probe_compile_time(&p_nom, &p_ct, &p_src) < OMNI_CAP_PROBE_AWAIT)                               // | || [B.4] PT_6A     ||
        || !omni_cap_probe_body_is_coherent(&p_ct)) {                                                                // | || [B.4] PT_6B     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PP3     ||
    }                                                                                                                // | || [B.4] E_PP3     ||
    p_tbl.rows[1].reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                             // | || [B.4] PT_DRT    ||
    p_hyd.interface_rev = OMNI_CAP_PROBE_CANARY_REV;                                                                 // | || [B.4] PT_CNY    ||
    if (omni_cap_probe_table_is_valid(&p_tbl)                                                                        // | || [B.4] PT_7A     ||
        || (omni_cap_probe_init_from_table(                                                                          // | || [B.4] PT_7B     ||
                &p_tbl, &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_BUS_MASK64,                   // | || [B.4] PT_7C     ||
                (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT, OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB,                  // | || [B.4] PT_7D     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB, (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL,                       // | || [B.4] PT_7E     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL, &p_nom, OMNI_CAP_PROBE_SRC_DATA, &p_hyd,                     // | || [B.4] PT_7F1    ||
                &p_src) != OMNI_CAP_PROBE_ROLLBACK)                                                                  // | || [B.4] PT_7G     ||
        || (p_hyd.interface_rev != OMNI_CAP_PROBE_CANARY_REV)) {                                                     // | || [B.4] PT_7H     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PP4     ||
    }                                                                                                                // | || [B.4] E_PP4     ||
  }                                                                                                                  // | || [B.4] END_PPRV  ||
  {                                                                                                                  // | || [B.4] HPRV_BLK  ||
    const omnicode_capabilities_hub_source_t h_bad = (omnicode_capabilities_hub_source_t)bad_raw;                    // | || [B.4] HP_BAD    ||
    const omnicode_cap_bus_cfg_t b_nm = omni_cap_bus_fallback_cfg();                                                 // | || [B.4] HP_BNM    ||
    const omnicode_cap_probe_cfg_t p_nm = omni_cap_probe_fallback_cfg();                                             // | || [B.4] HP_PNM    ||
    const omnicode_capabilities_cfg_t h_nm = omni_capabilities_fallback_cfg();                                       // | || [B.4] HP_HNM    ||
    const enum omnicode_capabilities_hub_status exp_s1 = (OMNI_CAPABILITIES_CFG_INJECTED > 0)                        // | || [B.4] HP_ES1    ||
        ? OMNI_CAPABILITIES_HUB_AWAIT : OMNI_CAPABILITIES_HUB_PROCEED;                                               // | || [B.4] HP_ES2    ||
    if (omni_capabilities_source_has_config(h_bad) || omni_capabilities_source_has_data(h_bad)                       // | || [B.4] HP_1      ||
        || (omni_cap_types_protocol_status(&t_nom) != OMNI_CAP_TYPES_PROCEED)                                        // | || [B.4] HP_2      ||
        || (omni_cap_envelope_protocol_status(&e_nom) != OMNI_CAP_ENVELOPE_PROCEED)                                  // | || [B.4] HP_3      ||
        || (omni_cap_bus_protocol_status(&b_nm) != OMNI_CAP_BUS_PROCEED)                                             // | || [B.4] HP_4      ||
        || (omni_cap_probe_protocol_status(&p_nm) != OMNI_CAP_PROBE_PROCEED)                                         // | || [B.4] HP_5      ||
        || (omni_capabilities_protocol_status(&h_nm) != OMNI_CAPABILITIES_HUB_PROCEED)                               // | || [B.4] HP_6      ||
        || (omni_capabilities_hub_sec1_always_pass(true) != OMNI_CAPABILITIES_HUB_PROCEED)                           // | || [B.4] HP_7      ||
        || (omni_capabilities_hub_sec1_always_pass(false) != exp_s1)) {                                              // | || [B.4] HP_8      ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_HP      ||
    }                                                                                                                // | || [B.4] E_HP      ||
  }                                                                                                                  // | || [B.4] END_HPRV  ||
  return OMNI_CCAP_PROCEED;                                                                                        // ==| || [B.4] PRV_OK    ||
}                                                                                                                    // | || [B.4] END_PRV   ||
/** @brief Section 4: Verify 24B CapSet triad, OS_SAVE_OK wide-SIMD gate, W^X & 8..64B ladder. */                    // | || [B.4] DOC_S4    ||
OMNI_NODISCARD static inline enum omnicode_c_cap_verdict                                                             // | || [B.4] FN_S4_T   ||
c_cap_sec4_emergence(void) OMNI_NOEXCEPT {                                                                           // | || [B.4] FN_S4     ||
  const omnicode_cap_types_cfg_t nom = omni_cap_types_fallback_cfg();                                                // | || [B.4] S4_NOM    ||
  omnicode_cap_types_cfg_t wx_cfg = nom;                                                                             // | || [B.4] S4_WXC    ||
  omnicode_cap_set_t set_a;                                                                                          // | || [B.4] S4_SA     ||
  omnicode_cap_set_t set_b;                                                                                          // | || [B.4] S4_SB     ||
  omnicode_cap_set_t set_os;                                                                                         // | || [B.4] S4_SOS    ||
  omnicode_cap_set_t set_wx;                                                                                         // | || [B.4] S4_SWX    ||
  wx_cfg.require_wx_bit = OMNI_C_CAP_FLAG_ONE;                                                                       // | || [B.4] MK_WX     ||
  if ((omni_cap_set_build(OMNI_C_CAP_PROBE_COMP48, OMNI_C_CAP_PROBE_PRB48, &nom, &set_a)                             // | || [B.4] CS_1A     ||
       != OMNI_CAP_TYPES_PROCEED)                                                                                    // | || [B.4] CS_1B     ||
      || (set_a.effective_mask48 != OMNI_C_CAP_PROBE_EXP_EFF48)                                                      // | || [B.4] CS_1C     ||
      || !omni_cap_set_is_coherent(&set_a)                                                                           // | || [B.4] CS_1D     ||
      || (omni_cap_set_build(OMNI_C_CAP_PROBE_COMP48, OMNI_C_CAP_PROBE_PRB48, &nom, &set_b)                          // | || [B.4] CS_2A     ||
          != OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [B.4] CS_2B     ||
      || !omni_cap_set_ct_equal(&set_a, &set_b)                                                                      // | || [B.4] CS_2C     ||
      || (omni_cap_set_build(                                                                                        // | || [B.4] CS_3A     ||
              OMNI_C_CAP_PROBE_ALLSIMD_NO_OS, OMNI_C_CAP_PROBE_ALLSIMD_NO_OS, &nom, &set_os)                         // | || [B.4] CS_3B     ||
          != OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [B.4] CS_3C     ||
      || (set_os.effective_mask48 != OMNI_C_CAP_PROBE_STRIPPED_SIMD)                                                 // | || [B.4] CS_3D     ||
      || omni_cap_set_ct_equal(&set_a, &set_os)                                                                      // | || [B.4] CS_3E     ||
      || (omni_cap_mask48_apply_os_vec_gate(OMNI_C_CAP_PROBE_ALLSIMD_NO_OS, false)                                   // | || [B.4] CS_4A     ||
          != OMNI_C_CAP_PROBE_ALLSIMD_NO_OS)                                                                         // | || [B.4] CS_4B     ||
      || (omni_cap_set_build(                                                                                        // | || [B.4] CS_4C1    ||
              OMNI_CAP_TYPES_PROBE_VAES_NO_OS, OMNI_CAP_TYPES_PROBE_VAES_NO_OS, &nom, &set_os)                       // | || [B.4] CS_4C2    ||
          != OMNI_CAP_TYPES_PROCEED)                                                                                 // | || [B.4] CS_4C3    ||
      || (set_os.effective_mask48 != OMNI_CAP_TYPES_PROBE_VAES_SAFE)                                                 // | || [B.4] CS_4C4    ||
      || (omni_cap_set_build(                                                                                        // | || [B.4] CS_5A     ||
              OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, OMNI_CAP_TYPES_PROBE_WITH_OSSAVE, &wx_cfg, &set_wx)                  // | || [B.4] CS_5B     ||
          != OMNI_CAP_TYPES_AWAIT)                                                                                   // | || [B.4] CS_5C     ||
      || (omni_cap_set_build(OMNI_C_CAP_PROBE_COMP48, OMNI_C_CAP_PROBE_PRB48, &wx_cfg, &set_wx)                      // | || [B.4] CS_6A     ||
          != OMNI_CAP_TYPES_PROCEED)) {                                                                              // | || [B.4] CS_6B     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_CS      ||
  }                                                                                                                  // | || [B.4] E_CS      ||
  set_b.effective_mask48 |= OMNI_CAP_FLAG_MASK64(OMNI_CAP_BIT_SIMD_512);                                             // | || [B.4] INF_EFF   ||
  if (omni_cap_set_is_coherent(&set_b)) {                                                                            // | || [B.4] INF_CK    ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_INF     ||
  }                                                                                                                  // | || [B.4] E_INF     ||
  {                                                                                                                  // | || [B.4] TFN_BLK   ||
    omnicode_cap_domain_table_t d_tbl;                                                                               // | || [B.4] TFN_DT    ||
    omnicode_cap_types_source_t d_src = OMNI_CAP_TYPES_SRC_FALLBACK;                                                 // | || [B.4] TFN_DS    ||
    if ((omni_cap_domain_table_fallback(&d_tbl, &d_src) != OMNI_CAP_TYPES_AWAIT)                                     // | || [B.4] TFN_1     ||
        || (omni_cap_domain_table_fnv1a64(&d_tbl) == OMNI_C_CAP_ZERO64)                                              // | || [B.4] TFN_2     ||
        || (omni_cap_set_fnv1a64(&set_a) == OMNI_C_CAP_ZERO64)                                                       // | || [B.4] TFN_3     ||
        || (omni_cap_set_fnv1a64(&set_a) == omni_cap_set_fnv1a64(&set_os))) {                                        // | || [B.4] TFN_4     ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_TFN     ||
    }                                                                                                                // | || [B.4] E_TFN     ||
  }                                                                                                                  // | || [B.4] END_TFN   ||
  omni_cap_set_clear(&set_a);                                                                                        // | || [B.4] CLR_SA    ||
  if ((set_a.compiled_mask48 != OMNI_C_CAP_ZERO64) || (set_a.probed_mask48 != OMNI_C_CAP_ZERO64)                     // | || [B.4] CLR_CK1   ||
      || (set_a.effective_mask48 != OMNI_C_CAP_ZERO64)                                                               // | || [B.4] CLR_CK2   ||
      || (omni_cap_max_simd_bytes_for_mask(OMNI_C_CAP_ZERO64)                                                        // | || [B.4] SW_8A     ||
          != (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                                                    // | || [B.4] SW_8B     ||
      || (omni_cap_max_simd_bytes_for_mask(OMNI_C_CAP_PROBE_SIMD128_EXT)                                             // | || [B.4] SW_16A    ||
          != (uint8_t)OMNI_CAP_SIMD_128_BYTES)                                                                       // | || [B.4] SW_16B    ||
      || (omni_cap_max_simd_bytes_for_mask(set_wx.effective_mask48)                                                  // | || [B.4] SW_32A    ||
          != (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                                       // | || [B.4] SW_32B    ||
      || (omni_cap_max_simd_bytes_for_mask(OMNI_C_CAP_PROBE_SCALABLE)                                                // | || [B.4] SW_64A    ||
          != (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                                                       // | || [B.4] SW_64B    ||
      || (omni_cap_max_simd_bytes_for_mask(OMNI_CAP_TYPES_PROBE_RSV_DIRTY) != OMNI_C_CAP_FLAG_ZERO)                  // | || [B.4] SW_0      ||
      || (omni_cap_types_triad_gate(set_wx.effective_mask48) != OMNI_C_CAP_TRIAD_POS1)                               // | || [B.4] TG_P1     ||
      || (omni_cap_types_triad_gate(OMNI_C_CAP_ZERO64) != OMNI_C_CAP_TRIAD_ZERO)                                     // | || [B.4] TG_Z0     ||
      || (omni_cap_types_triad_gate(OMNI_CAP_TYPES_PROBE_RSV_DIRTY) != OMNI_C_CAP_TRIAD_NEG1)) {                     // | || [B.4] TG_N1     ||
    return OMNI_CCAP_ROLLBACK;                                                                                       // | || [B.4] R_SW      ||
  }                                                                                                                  // | || [B.4] E_SW      ||
  {                                                                                                                  // | || [B.4] ENV_EMR   ||
    const omnicode_cap_envelope_cfg_t enom = omni_cap_envelope_fallback_cfg();                                       // | || [B.4] EE_NOM    ||
    omnicode_cap_envelope_cfg_t erlx = enom;                                                                         // | || [B.4] EE_RLX    ||
    omnicode_cap_envelope_t e0;                                                                                      // | || [B.4] EE_E0     ||
    omnicode_cap_envelope_t e1;                                                                                      // | || [B.4] EE_E1     ||
    omnicode_cap_envelope_t e2;                                                                                      // | || [B.4] EE_E2     ||
    omnicode_cap_envelope_t e_dup;                                                                                   // | || [B.4] EE_ED     ||
    omnicode_cap_set_t set_full;                                                                                     // | || [B.4] EE_SF     ||
    omnicode_cap_set_t set_s2;                                                                                       // | || [B.4] EE_S2     ||
    omnicode_cap_set_t set_s1;                                                                                       // | || [B.4] EE_S1     ||
    omnicode_cap_set_t set_s0;                                                                                       // | || [B.4] EE_S0     ||
    erlx.strict_thermal_trap = OMNI_C_CAP_FLAG_ZERO;                                                                 // | || [B.4] EE_MKR    ||
    if ((omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &enom, &e0)                           // | || [B.4] EE_H1A    ||
         != OMNI_CAP_ENVELOPE_HALT)                                                                                  // | || [B.4] EE_H1B    ||
        || (omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT, &erlx, &e0)                        // | || [B.4] EE_H2A    ||
            != OMNI_CAP_ENVELOPE_AWAIT)                                                                              // | || [B.4] EE_H2B    ||
        || (e0.tier_code != (uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN)                                                      // | || [B.4] EE_H2C    ||
        || (e0.simd_max_bytes != (uint8_t)OMNI_CAP_SIMD_SCALAR_BYTES)                                                // | || [B.4] EE_H2D    ||
        || (omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &enom, &e1)                        // | || [B.4] EE_H3A    ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] EE_H3B    ||
        || (e1.tier_code != (uint8_t)OMNI_CAP_ENV_BALANCED_IDEAL)                                                    // | || [B.4] EE_H3C    ||
        || (e1.simd_max_bytes != (uint8_t)OMNI_CAP_SIMD_256_BYTES)                                                   // | || [B.4] EE_H3D    ||
        || (omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT, &enom, &e2)                     // | || [B.4] EE_H4A    ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] EE_H4B    ||
        || (e2.tier_code != (uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX)                                                   // | || [B.4] EE_H4C    ||
        || (e2.simd_max_bytes != (uint8_t)OMNI_CAP_SIMD_512_BYTES)                                                   // | || [B.4] EE_H4D    ||
        || (omni_cap_envelope_eval_headroom(OMNI_CAP_ENVELOPE_PROBE_BALANCED_PCT, &enom, &e_dup)                     // | || [B.4] EE_H5A    ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] EE_H5B    ||
        || !omni_cap_envelope_ct_equal(&e1, &e_dup) || omni_cap_envelope_ct_equal(&e0, &e1)                          // | || [B.4] EE_CEQ    ||
        || (omni_cap_set_build(OMNI_CAP_ENVELOPE_PROBE_FULL48, OMNI_CAP_ENVELOPE_PROBE_FULL48,                       // | || [B.4] EE_B1A    ||
                               &nom, &set_full) != OMNI_CAP_TYPES_PROCEED)                                           // | || [B.4] EE_B1B    ||
        || (omni_cap_envelope_shed_cap_set(&set_full, &e2, &enom, &set_s2)                                           // | || [B.4] EE_SH2A   ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] EE_SH2B   ||
        || (set_s2.effective_mask48 != OMNI_CAP_ENVELOPE_PROBE_FULL48)                                               // | || [B.4] EE_SH2C   ||
        || (omni_cap_envelope_shed_cap_set(&set_full, &e1, &enom, &set_s1)                                           // | || [B.4] EE_SH1A   ||
            != OMNI_CAP_ENVELOPE_PROCEED)                                                                            // | || [B.4] EE_SH1B   ||
        || (set_s1.effective_mask48 != OMNI_CAP_ENVELOPE_PROBE_SHED32)                                               // | || [B.4] EE_SH1C   ||
        || (omni_cap_envelope_shed_cap_set(&set_full, &e0, &enom, &set_s0)                                           // | || [B.4] EE_SH0A   ||
            != OMNI_CAP_ENVELOPE_AWAIT)                                                                              // | || [B.4] EE_SH0B   ||
        || (set_s0.effective_mask48 != OMNI_CAP_ENVELOPE_PROBE_SHED8)                                                // | || [B.4] EE_SH0C   ||
        || !omni_cap_set_is_coherent(&set_s0)                                                                        // | || [B.4] EE_COH    ||
        || (omni_cap_envelope_shed_mask48(                                                                           // | || [B.4] EE_S16A   ||
                OMNI_CAP_ENVELOPE_PROBE_FULL48, (uint8_t)OMNI_CAP_SIMD_128_BYTES)                                    // | || [B.4] EE_S16B   ||
            != OMNI_CAP_ENVELOPE_PROBE_SHED16)                                                                       // | || [B.4] EE_S16C   ||
        || (omni_cap_envelope_triad_gate(OMNI_CAP_ENVELOPE_PROBE_WORKSTATION_PCT)                                    // | || [B.4] EE_TG1A   ||
            != OMNI_C_CAP_TRIAD_POS1)                                                                                // | || [B.4] EE_TG1B   ||
        || (omni_cap_envelope_triad_gate(OMNI_CAP_ENVELOPE_PROBE_SURVIVAL_PCT)                                       // | || [B.4] EE_TG2A   ||
            != OMNI_C_CAP_TRIAD_ZERO)                                                                                // | || [B.4] EE_TG2B   ||
        || (omni_cap_envelope_triad_gate(OMNI_CAP_ENVELOPE_PROBE_POISON_PCT)                                         // | || [B.4] EE_TG3A   ||
            != OMNI_C_CAP_TRIAD_NEG1)                                                                                // | || [B.4] EE_TG3B   ||
        || (omni_cap_envelope_triad_gate(OMNI_CAP_ENVELOPE_PROBE_BREACH_PCT)                                         // | || [B.4] EE_TG4A   ||
            != OMNI_C_CAP_TRIAD_NEG2)) {                                                                             // | || [B.4] EE_TG4B   ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_EE      ||
    }                                                                                                                // | || [B.4] E_EE      ||
    omni_cap_envelope_clear(&e_dup);                                                                                 // | || [B.4] EE_CLR    ||
    {                                                                                                                // | || [B.4] EFN_BLK   ||
      omnicode_cap_envelope_table_t e_tbl;                                                                           // | || [B.4] EFN_ET    ||
      omnicode_cap_envelope_source_t e_src = OMNI_CAP_ENVELOPE_SRC_FALLBACK;                                         // | || [B.4] EFN_ES    ||
      if ((omni_cap_envelope_table_fallback(&e_tbl, &e_src) != OMNI_CAP_ENVELOPE_AWAIT)                              // | || [B.4] EFN_1     ||
          || (omni_cap_envelope_table_fnv1a64(&e_tbl) == OMNI_C_CAP_ZERO64)                                          // | || [B.4] EFN_2     ||
          || (omni_cap_envelope_fnv1a64(&e1) == OMNI_C_CAP_ZERO64)                                                   // | || [B.4] EFN_3     ||
          || (omni_cap_envelope_fnv1a64(&e1) == omni_cap_envelope_fnv1a64(&e0))) {                                   // | || [B.4] EFN_4     ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.4] R_EFN     ||
      }                                                                                                              // | || [B.4] E_EFN     ||
    }                                                                                                                // | || [B.4] END_EFN   ||
    if ((e_dup.tier_code != OMNI_C_CAP_FLAG_ZERO)                                                                    // | || [B.4] EE_CL1    ||
        || (e_dup.ram_reserve_mib != OMNI_CAP_ENV_ZERO_U16)) {                                                       // | || [B.4] EE_CL2    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_ECL     ||
    }                                                                                                                // | || [B.4] E_ECL     ||
  }                                                                                                                  // | || [B.4] END_EE    ||
  {                                                                                                                  // | || [B.4] BUS_EMR   ||
    const omnicode_cap_bus_cfg_t bnom = omni_cap_bus_fallback_cfg();                                                 // | || [B.4] BE_NOM    ||
    const omnicode_cap_envelope_cfg_t ecfg = omni_cap_envelope_fallback_cfg();                                       // | || [B.4] BE_ECF    ||
    omnicode_cap_bus_cfg_t b_nw = bnom;                                                                              // | || [B.4] BE_NW     ||
    omnicode_cap_bus_cfg_t b_st = bnom;                                                                              // | || [B.4] BE_ST     ||
    omnicode_cap_bus_cfg_t b_vd = bnom;                                                                              // | || [B.4] BE_VD     ||
    omnicode_cap_envelope_t e_max;                                                                                   // | || [B.4] BE_E2     ||
    omnicode_cap_envelope_t e_min;                                                                                   // | || [B.4] BE_E0     ||
    omnicode_hal_bus_descriptor_t b_max;                                                                             // | || [B.4] BE_B2     ||
    omnicode_hal_bus_descriptor_t b_dup;                                                                             // | || [B.4] BE_BD     ||
    omnicode_hal_bus_descriptor_t b_min;                                                                             // | || [B.4] BE_B0     ||
    omnicode_cap_bus_source_t s_out = OMNI_CAP_BUS_SRC_FALLBACK;                                                     // | || [B.4] BE_SR     ||
    b_nw.mode_mask = OMNI_CAP_BUS_NARROWED_MODE;                                                                     // | || [B.4] BE_MKNW   ||
    const uint64_t ext_quad = (uint64_t)OMNI_HAL_EXT_DMA | (uint64_t)OMNI_HAL_EXT_IOMMU                              // | || [B.4] BE_XQ1    ||
        | (uint64_t)OMNI_HAL_EXT_HV_GUEST | (uint64_t)OMNI_HAL_EXT_VIRTIO;                                           // | || [B.4] BE_XQ2    ||
    const uint64_t ext_hv = (uint64_t)OMNI_HAL_EXT_HV_GUEST | (uint64_t)OMNI_HAL_EXT_VIRTIO;                         // | || [B.4] BE_XHV    ||
    b_st.interface_rev = OMNI_CAP_BUS_STALE_REV4;                                                                    // | || [B.4] BE_MKST   ||
    b_vd.interface_rev = OMNI_CAP_BUS_VOID_U16;                                                                      // | || [B.4] BE_MKVD   ||
    if ((omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_WORKSTATION_MAX, &ecfg, &e_max)                           // | || [B.4] BE_1A     ||
         != OMNI_CAP_ENVELOPE_PROCEED)                                                                               // | || [B.4] BE_1B     ||
        || (omni_cap_envelope_init_tier((uint8_t)OMNI_CAP_ENV_SURVIVAL_MIN, &ecfg, &e_min)                           // | || [B.4] BE_2A     ||
            != OMNI_CAP_ENVELOPE_AWAIT)                                                                              // | || [B.4] BE_2B     ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.4] BE_3A     ||
                OMNI_CAP_BUS_PROBE_FULL_MASK64, ext_quad, &e_max,                                                    // | || [B.4] BE_3B     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.4] BE_3C     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.4] BE_3D     ||
                &bnom, &b_max, &s_out) != OMNI_CAP_BUS_PROCEED)                                                      // | || [B.4] BE_3E     ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.4] BE_4A     ||
                OMNI_CAP_BUS_PROBE_FULL_MASK64, ext_quad, &e_max,                                                    // | || [B.4] BE_4B     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_RAM, OMNI_CAP_ENVELOPE_PROBE_HOST_USABLE_VRAM,                   // | || [B.4] BE_4C     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.4] BE_4D     ||
                &bnom, &b_dup, &s_out) != OMNI_CAP_BUS_PROCEED)                                                      // | || [B.4] BE_4E     ||
        || !omni_hal_bus_has_ext_cap(&b_max, (uint64_t)(OMNI_HAL_EXT_DMA | OMNI_HAL_EXT_IOMMU))                      // | || [B.4] BE_EX1    ||
        || !omni_hal_bus_has_ext_cap(&b_max, ext_hv)                                                                 // | || [B.4] BE_EX2    ||
        || omni_hal_bus_has_ext_cap(&b_max, (uint64_t)OMNI_HAL_EXT_NVME_WEAR)                                        // | || [B.4] BE_EX3    ||
        || (omni_cap_bus_synthesize(                                                                                 // | || [B.4] BE_5A     ||
                OMNI_CAP_BUS_PROBE_MIN_MASK64, OMNI_C_CAP_ZERO64, &e_min,                                            // | || [B.4] BE_5B     ||
                (uint32_t)OMNI_CAP_ENV_RAM_HEADLESS_FLOOR_MIB, OMNI_CAP_BUS_ZERO_U32,                                // | || [B.4] BE_5C     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_MIN, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_MIN,                          // | || [B.4] BE_5D     ||
                &bnom, &b_min, &s_out) != OMNI_CAP_BUS_AWAIT)                                                        // | || [B.4] BE_5E     ||
        || !omni_cap_bus_is_coherent(&b_max) || !omni_cap_bus_is_coherent(&b_min)                                    // | || [B.4] BE_6      ||
        || !omni_cap_bus_ct_equal(&b_max, &b_dup) || omni_cap_bus_ct_equal(&b_max, &b_min)                           // | || [B.4] BE_7      ||
        || (omni_cap_bus_triad_gate(&bnom) != OMNI_CAP_BUS_PROCEED)                                                  // | || [B.4] BE_TG1    ||
        || (omni_cap_bus_triad_gate(&b_nw) != OMNI_CAP_BUS_AWAIT)                                                    // | || [B.4] BE_TG2    ||
        || (omni_cap_bus_triad_gate(&b_st) != OMNI_CAP_BUS_ROLLBACK)                                                 // | || [B.4] BE_TG3    ||
        || (omni_cap_bus_triad_gate(&b_vd) != OMNI_CAP_BUS_HALT)) {                                                  // | || [B.4] BE_TG4    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BE      ||
    }                                                                                                                // | || [B.4] E_BE      ||
    b_dup.reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                                     // | || [B.4] BE_DRT    ||
    {                                                                                                                // | || [B.4] BFN_BLK   ||
      omnicode_cap_bus_table_t b_tbl;                                                                                // | || [B.4] BFN_BT    ||
      omnicode_cap_bus_source_t bt_src = OMNI_CAP_BUS_SRC_FALLBACK;                                                  // | || [B.4] BFN_BS    ||
      uint64_t f_bmax = OMNI_C_CAP_ZERO64;                                                                           // | || [B.4] BFN_F1    ||
      uint64_t f_bmin = OMNI_C_CAP_ZERO64;                                                                           // | || [B.4] BFN_F2    ||
      uint32_t c_bmax = OMNI_CAP_BUS_ZERO_U32;                                                                       // | || [B.4] BFN_C1    ||
      uint32_t c_bmin = OMNI_CAP_BUS_ZERO_U32;                                                                       // | || [B.4] BFN_C2    ||
      if ((omni_cap_bus_table_fallback(&b_tbl, &bt_src) != OMNI_CAP_BUS_AWAIT)                                       // | || [B.4] BFN_1     ||
          || (omni_cap_bus_table_fnv1a64(&b_tbl) == OMNI_C_CAP_ZERO64)                                               // | || [B.4] BFN_2     ||
          || !omni_cap_bus_attest(&b_max, &f_bmax, &c_bmax)                                                          // | || [B.4] BFN_3     ||
          || !omni_cap_bus_attest(&b_min, &f_bmin, &c_bmin)                                                          // | || [B.4] BFN_4     ||
          || (f_bmax == OMNI_C_CAP_ZERO64) || (f_bmax == f_bmin) || (c_bmax == c_bmin)) {                            // | || [B.4] BFN_5     ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.4] R_BFN     ||
      }                                                                                                              // | || [B.4] E_BFN     ||
    }                                                                                                                // | || [B.4] END_BFN   ||
    if (omni_cap_bus_is_coherent(&b_dup)) {                                                                          // | || [B.4] BE_COH    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BCH     ||
    }                                                                                                                // | || [B.4] E_BCH     ||
    omni_cap_bus_clear(&b_dup);                                                                                      // | || [B.4] BE_CLR    ||
    if ((b_dup.interface_rev != OMNI_CAP_BUS_ZERO_U32)                                                               // | || [B.4] BE_CL1    ||
        || (b_dup.ready_mask64 != OMNI_C_CAP_ZERO64)) {                                                              // | || [B.4] BE_CL2    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_BCL     ||
    }                                                                                                                // | || [B.4] E_BCL     ||
  }                                                                                                                  // | || [B.4] END_BE    ||
  {                                                                                                                  // | || [B.4] PRB_EMR   ||
    const omnicode_cap_probe_cfg_t pnom = omni_cap_probe_fallback_cfg();                                             // | || [B.4] PE_NOM    ||
    omnicode_cap_probe_cfg_t p_noext = pnom;                                                                         // | || [B.4] PE_NX     ||
    omnicode_chassis_probe_t ch64 = omni_chassis_probe_compile_time();                                               // | || [B.4] PE_CH     ||
    omnicode_body_capabilities_t body_a;                                                                             // | || [B.4] PE_BA     ||
    omnicode_body_capabilities_t body_b;                                                                             // | || [B.4] PE_BB     ||
    omnicode_regbank_t rbk;                                                                                          // | || [B.4] PE_RB     ||
    omnicode_aligned_regbank_t abk;                                                                                  // | || [B.4] PE_AB     ||
    omnicode_cap_probe_source_t s_out = OMNI_CAP_PROBE_SRC_FALLBACK;                                                 // | || [B.4] PE_SR     ||
    uint64_t hnd = OMNI_C_CAP_ZERO64;                                                                                // | || [B.4] PE_HND    ||
    uint64_t r8 = OMNI_C_CAP_ZERO64;                                                                                 // | || [B.4] PE_R8     ||
    uint64_t r7 = OMNI_C_CAP_ZERO64;                                                                                 // | || [B.4] PE_R7     ||
    uint64_t r10 = OMNI_C_CAP_ZERO64;                                                                                // | || [B.4] PE_R10    ||
    uint64_t r11 = OMNI_C_CAP_ZERO64;                                                                                // | || [B.4] PE_R11    ||
    uint64_t r12 = OMNI_C_CAP_ZERO64;                                                                                // | || [B.4] PE_R12    ||
    uint64_t r13 = OMNI_C_CAP_ZERO64;                                                                                // | || [B.4] PE_R13    ||
    uint64_t a8 = OMNI_C_CAP_ZERO64;                                                                                 // | || [B.4] PE_A8     ||
    p_noext.bind_ext_csrs = OMNI_C_CAP_FLAG_ZERO;                                                                    // | || [B.4] PE_MKNX   ||
    ch64.arch_id = (uint8_t)OMNI_ARCH_X86_64;                                                                        // | || [B.4] PE_A64    ||
    ch64.ptr_bits = OMNI_C_CAP_PTR64_BITS;                                                                           // | || [B.4] PE_P64    ||
    omni_regbank_init(&rbk);                                                                                         // | || [B.4] PE_IR     ||
    omni_regbank_init(&abk.bank);                                                                                    // | || [B.4] PE_IA     ||
    if ((omni_cap_probe_synthesize(                                                                                  // | || [B.4] PE_1A     ||
             &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                                  // | || [B.4] PE_1B     ||
             OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                       // | || [B.4] PE_1C     ||
             OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                            // | || [B.4] PE_1D     ||
             (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                         // | || [B.4] PE_1E     ||
             &pnom, &body_a, &s_out) != OMNI_CAP_PROBE_PROCEED)                                                      // | || [B.4] PE_1F     ||
        || (omni_cap_probe_synthesize(                                                                               // | || [B.4] PE_2A     ||
                &ch64, OMNI_CAP_PROBE_INSPIRON_MASK48, OMNI_CAP_PROBE_INSPIRON_MASK48,                               // | || [B.4] PE_2B     ||
                OMNI_CAP_PROBE_INSPIRON_BUS_MASK64, (uint8_t)OMNI_CAP_PROBE_HEADROOM_DEFAULT_PCT,                    // | || [B.4] PE_2C     ||
                OMNI_CAP_ENVELOPE_PROBE_HOST_RAM_MIB, OMNI_CAP_ENVELOPE_PROBE_HOST_VRAM_MIB,                         // | || [B.4] PE_2D     ||
                (uint16_t)OMNI_CAP_BUS_VIEW_COLS_IDEAL, (uint16_t)OMNI_CAP_BUS_VIEW_ROWS_IDEAL,                      // | || [B.4] PE_2E     ||
                &pnom, &body_b, &s_out) != OMNI_CAP_PROBE_PROCEED)                                                   // | || [B.4] PE_2F     ||
        || !omni_cap_probe_ct_equal(&body_a, &body_b)                                                                // | || [B.4] PE_CEQ    ||
        || (omni_cap_probe_export_handoff_word64(&body_a, &hnd) != OMNI_CAP_PROBE_PROCEED)                           // | || [B.4] PE_EXP    ||
        || (hnd != OMNI_CAP_PROBE_INSPIRON_MASK48)                                                                   // | || [B.4] PE_HOK    ||
        || (omni_cap_probe_bind_regbank(                                                                             // | || [B.4] PE_B1A    ||
                &body_a, &rbk, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                      // | || [B.4] PE_B1B    ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &pnom) != OMNI_CAP_PROBE_PROCEED)                                 // | || [B.4] PE_B1C    ||
        || (body_a.csr_bind_mask != (uint8_t)OMNI_CAP_CSR_BIND_FULL)                                                 // | || [B.4] PE_M1F    ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, &r8)                                     // | || [B.4] PE_RD8    ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_BUS_SLOT, &r7)                                        // | || [B.4] PE_RD7    ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_DMA_SLOT, &r10)                                       // | || [B.4] PE_RD10   ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_VECTOR_SLOT, &r11)                                    // | || [B.4] PE_RD11   ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_SURFACE_SLOT, &r12)                                   // | || [B.4] PE_RD12   ||
        || !omni_regbank_read(&rbk, (int8_t)OMNI_CAP_PROBE_CSR_POWER_SLOT, &r13)                                     // | || [B.4] PE_RD13   ||
        || (r8 != OMNI_CAP_PROBE_INSPIRON_MASK48) || (r7 != OMNI_CAP_BUS_PROBE_ADDR_ALIGNED)                         // | || [B.4] PE_RV87   ||
        || (r10 != omni_cap_probe_pack_dma_csr(&body_a))                                                             // | || [B.4] PE_RV10   ||
        || (r11 != omni_cap_probe_pack_vector_csr(&body_a))                                                          // | || [B.4] PE_RV11   ||
        || (r12 != omni_cap_probe_pack_surface_csr(&body_a))                                                         // | || [B.4] PE_RV12   ||
        || (r13 != omni_cap_probe_pack_power_csr(&body_a))                                                           // | || [B.4] PE_RV13   ||
        || (omni_cap_probe_bind_aligned_regbank(                                                                     // | || [B.4] PE_AB1    ||
                &body_b, &abk, OMNI_CAP_BUS_PROBE_ADDR_ALIGNED,                                                      // | || [B.4] PE_AB2    ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &p_noext) != OMNI_CAP_PROBE_AWAIT)                                // | || [B.4] PE_AB3    ||
        || (body_b.csr_bind_mask != (uint8_t)OMNI_CAP_CSR_BIND_CORE)                                                 // | || [B.4] PE_M03    ||
        || !omni_regbank_read(&abk.bank, (int8_t)OMNI_CAP_PROBE_CSR_RIGHTS_SLOT, &a8)                                // | || [B.4] PE_AR8    ||
        || (a8 != OMNI_CAP_PROBE_INSPIRON_MASK48)) {                                                                 // | || [B.4] PE_AV8    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PE      ||
    }                                                                                                                // | || [B.4] E_PE      ||
    body_b.reserved_pad[0] = OMNI_C_CAP_FLAG_ONE;                                                                    // | || [B.4] PE_DRT    ||
    {                                                                                                                // | || [B.4] PFN_BLK   ||
      omnicode_cap_probe_table_t p_tbl;                                                                              // | || [B.4] PFN_PT    ||
      omnicode_cap_probe_source_t pt_src = OMNI_CAP_PROBE_SRC_FALLBACK;                                              // | || [B.4] PFN_PS    ||
      uint64_t f_ba = OMNI_C_CAP_ZERO64;                                                                             // | || [B.4] PFN_FA    ||
      uint32_t c_ba = (uint32_t)0U;                                                                                  // | || [B.4] PFN_CA    ||
      uint64_t h_acc = omni_fnv1a64_init();                                                                          // | || [B.4] PFN_HA    ||
      uint8_t le8[OMNI_CAP_HANDOFF_EXPORT_BYTES];                                                                    // | || [B.4] PFN_L8    ||
      if ((omni_cap_probe_table_fallback(&p_tbl, &pt_src) != OMNI_CAP_PROBE_AWAIT)                                   // | || [B.4] PFN_1     ||
          || (omni_cap_probe_table_fnv1a64(&p_tbl) == OMNI_C_CAP_ZERO64)                                             // | || [B.4] PFN_2     ||
          || !omni_cap_probe_body_attest(&body_a, &f_ba, &c_ba) || (f_ba == OMNI_C_CAP_ZERO64)                       // | || [B.4] PFN_3     ||
          || (omni_cap_probe_export_handoff_le8(&body_a, le8, &h_acc) != OMNI_CAP_PROBE_PROCEED)                     // | || [B.4] PFN_4     ||
          || (omni_load_le64_unaligned(le8) != OMNI_CAP_PROBE_INSPIRON_MASK48)                                       // | || [B.4] PFN_5     ||
          || (h_acc == omni_fnv1a64_init())) {                                                                       // | || [B.4] PFN_6     ||
        return OMNI_CCAP_ROLLBACK;                                                                                   // | || [B.4] R_PFN     ||
      }                                                                                                              // | || [B.4] E_PFN     ||
    }                                                                                                                // | || [B.4] END_PFN   ||
    if (omni_cap_probe_body_is_coherent(&body_b)) {                                                                  // | || [B.4] PE_COH    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PCH     ||
    }                                                                                                                // | || [B.4] E_PCH     ||
    omni_cap_probe_clear(&body_b);                                                                                   // | || [B.4] PE_CLR    ||
    if ((body_b.interface_rev != OMNI_CAP_PROBE_ZERO_U16)                                                            // | || [B.4] PE_CL1    ||
        || (body_b.handoff_cap_word64 != OMNI_C_CAP_ZERO64)) {                                                       // | || [B.4] PE_CL2    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_PCL     ||
    }                                                                                                                // | || [B.4] E_PCL     ||
  }                                                                                                                  // | || [B.4] END_PE    ||
  {                                                                                                                  // | || [B.4] HUB_BLK   ||
    const omnicode_capabilities_cfg_t hnom = omni_capabilities_fallback_cfg();                                       // | || [B.4] HB_NOM    ||
    omnicode_capabilities_cfg_t h_vd = hnom;                                                                         // | || [B.4] HB_VD     ||
    omnicode_capabilities_cfg_t h_st = hnom;                                                                         // | || [B.4] HB_ST     ||
    omnicode_capabilities_cfg_t h_bm = hnom;                                                                         // | || [B.4] HB_BM     ||
    omnicode_capabilities_cfg_t h_bf = hnom;                                                                         // | || [B.4] HB_BF     ||
    omnicode_capabilities_cfg_t h_out = hnom;                                                                        // | || [B.4] HB_OUT    ||
    omnicode_capabilities_cfg_t h_cny = hnom;                                                                        // | || [B.4] HB_CNY    ||
    omnicode_capabilities_hub_source_t h_src = OMNI_CAPABILITIES_SRC_FALLBACK;                                       // | || [B.4] HB_SRC    ||
    omnicode_capabilities_flight_card_t h_crd;                                                                       // | || [B.4] HB_CRD    ||
    unsigned int m = 0U;                                                                                             // | || [B.4] HB_M      ||
    unsigned int coh = 0U;                                                                                           // | || [B.4] HB_COH    ||
    h_vd.interface_rev = (uint16_t)OMNI_CAPABILITIES_VOID_REV;                                                       // | || [B.4] HB_MVD    ||
    h_st.interface_rev = (uint16_t)OMNI_CAPABILITIES_STALE_REV_LO;                                                   // | || [B.4] HB_MST    ||
    h_bm.def_mask = (uint8_t)OMNI_CAPABILITIES_BAD_MASK_NO_ENV;                                                      // | || [B.4] HB_MBM    ||
    h_bf.stage_explicit = (uint8_t)OMNI_CAPABILITIES_BAD_FLAG;                                                       // | || [B.4] HB_MBF    ||
    h_cny.interface_rev = (uint16_t)OMNI_CAPABILITIES_STALE_REV_HI;                                                  // | || [B.4] HB_MCN    ||
    for (m = 0U; m < (unsigned int)OMNI_CAPABILITIES_MASK_SPACE; ++m) {                                              // | || [B.4] HB_LP     ||
      if (omni_capabilities_mask_is_coherent(m)) {                                                                   // | || [B.4] HB_IF     ||
        ++coh;                                                                                                       // | || [B.4] HB_UP     ||
      }                                                                                                              // | || [B.4] HB_EI     ||
    }                                                                                                                // | || [B.4] HB_ELP    ||
    if (!c_cap_stage0_audit_ok() || !c_cap_stage1_audit_ok()                                                         // | || [B.4] HB_ST01   ||
        || !c_cap_stage2_audit_ok() || !c_cap_stage3_audit_ok()                                                      // | || [B.4] HB_ST23   ||
        || !c_cap_stage4_audit_ok()                                                                                  // | || [B.4] HB_ST4    ||
        || (coh != (unsigned int)OMNI_CAPABILITIES_COHERENT_STATES)                                                  // | || [B.4] HB_C5     ||
        || !omni_capabilities_self_audit() || !omni_capabilities_all_stages_ready()                                  // | || [B.4] HB_SA     ||
        || (omni_capabilities_hub_self_audit() != OMNI_CAPABILITIES_HUB_PROCEED)                                     // | || [B.4] HB_HSA    ||
        || (omni_capabilities_hub_edge_probe() != OMNI_CAPABILITIES_HUB_PROCEED)                                     // | || [B.4] HB_EDG    ||
        || (omni_capabilities_macro_clarity() != OMNI_CAPABILITIES_CPI_CLEAR)                                        // | || [B.4] HB_MAC    ||
        || (omni_capabilities_hub_audit_verdict(&hnom) != OMNI_CAPABILITIES_HUB_PROCEED)                             // | || [B.4] HB_VRD    ||
        || (omni_capabilities_mask_leaf_count(OMNI_CAPABILITIES_MASK_ALL)                                            // | || [B.4] HB_LC1    ||
            != (uint8_t)OMNI_CAPABILITIES_LEAF_COUNT)                                                                // | || [B.4] HB_LC2    ||
        || (omni_capabilities_active_leaf_count() != (uint8_t)OMNI_CAPABILITIES_LEAF_COUNT)) {                       // | || [B.4] HB_ALC    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_HB1     ||
    }                                                                                                                // | || [B.4] E_HB1     ||
    if ((omni_capabilities_execute(&hnom, &h_out, &h_src, &h_crd)                                                    // | || [B.4] HB_EX1A   ||
         != OMNI_CAPABILITIES_HUB_PROCEED)                                                                           // | || [B.4] HB_EX1B   ||
        || (h_src != OMNI_CAPABILITIES_SRC_DATA) || (h_crd.commit_ok != OMNI_C_CAP_FLAG_ONE)                         // | || [B.4] HB_EX2    ||
        || (h_crd.baton_mask != (uint8_t)OMNI_CAPABILITIES_MASK_ALL)                                                 // | || [B.4] HB_EX3    ||
        || (h_crd.tip_mask != (uint8_t)OMNI_CAPABILITIES_BIT_PROBE)                                                  // | || [B.4] HB_EX4    ||
        || (omni_capabilities_execute_from(                                                                          // | || [B.4] HB_CF1    ||
                &hnom, OMNI_CAPABILITIES_SRC_CONFIG_DATA, &h_out, &h_src, &h_crd)                                    // | || [B.4] HB_CF2    ||
            != OMNI_CAPABILITIES_HUB_AWAIT)                                                                          // | || [B.4] HB_CF3    ||
        || (h_src != OMNI_CAPABILITIES_SRC_CONFIG_DATA)                                                              // | || [B.4] HB_CF4    ||
        || (omni_capabilities_execute_from(                                                                          // | || [B.4] HB_C1A    ||
                &hnom, OMNI_CAPABILITIES_SRC_CONFIG, &h_out, &h_src, &h_crd)                                         // | || [B.4] HB_C1B    ||
            != OMNI_CAPABILITIES_HUB_AWAIT)                                                                          // | || [B.4] HB_C1C    ||
        || (h_src != OMNI_CAPABILITIES_SRC_CONFIG)                                                                   // | || [B.4] HB_C1D1   ||
        || (h_crd.source != (uint8_t)OMNI_CAPABILITIES_SRC_CONFIG)                                                   // | || [B.4] HB_C1D2   ||
        || (omni_capabilities_execute_from(                                                                          // | || [B.4] HB_FL1    ||
                (const omnicode_capabilities_cfg_t *)OMNI_NULL,                                                      // | || [B.4] HB_FL2    ||
                OMNI_CAPABILITIES_SRC_DATA, &h_out, &h_src, &h_crd)                                                  // | || [B.4] HB_FL3    ||
            != OMNI_CAPABILITIES_HUB_AWAIT)                                                                          // | || [B.4] HB_FL4    ||
        || (omni_capabilities_execute(                                                                               // | || [B.4] HB_VD1    ||
                &h_vd, (omnicode_capabilities_cfg_t *)OMNI_NULL, &h_src, &h_crd)                                     // | || [B.4] HB_VD2    ||
            != OMNI_CAPABILITIES_HUB_HALT)                                                                           // | || [B.4] HB_VD3    ||
        || (h_crd.commit_ok != OMNI_C_CAP_FLAG_ZERO) || (h_crd.baton_mask != OMNI_C_CAP_FLAG_ZERO)                   // | || [B.4] HB_VD4    ||
        || (omni_capabilities_execute(                                                                               // | || [B.4] HB_NL1    ||
                &hnom, (omnicode_capabilities_cfg_t *)OMNI_NULL, &h_src, &h_crd)                                     // | || [B.4] HB_NL2    ||
            != OMNI_CAPABILITIES_HUB_ROLLBACK)                                                                       // | || [B.4] HB_NL3    ||
        || (omni_capabilities_execute(&h_st, &h_cny, &h_src, &h_crd)                                                 // | || [B.4] HB_ST1    ||
            != OMNI_CAPABILITIES_HUB_ROLLBACK)                                                                       // | || [B.4] HB_ST2    ||
        || (omni_capabilities_execute(&h_bm, &h_cny, &h_src, &h_crd)                                                 // | || [B.4] HB_BM1    ||
            != OMNI_CAPABILITIES_HUB_ROLLBACK)                                                                       // | || [B.4] HB_BM2    ||
        || (omni_capabilities_execute(&h_bf, &h_cny, &h_src, &h_crd)                                                 // | || [B.4] HB_BF1    ||
            != OMNI_CAPABILITIES_HUB_ROLLBACK)                                                                       // | || [B.4] HB_BF2    ||
        || (h_cny.interface_rev != (uint16_t)OMNI_CAPABILITIES_STALE_REV_HI)) {                                      // | || [B.4] HB_CNK    ||
      return OMNI_CCAP_ROLLBACK;                                                                                     // | || [B.4] R_HB2     ||
    }                                                                                                                // | || [B.4] E_HB2     ||
  }                                                                                                                  // | || [B.4] END_HUB   ||
  return c_cap_verify_provenance_and_hydration_();                                                                 // ==| || [B.4] S4_OK     ||
}                                                                                                                    // | || [B.4] END_S4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Runs four standalone test suites verifying all 48 flags, six families, OS vector-save  : || [B.5] HUMAN     ||
// ||   :   safety, and 24-byte CapSet coherence across six C and C++ compilers with zero heap allocation.              : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External Floor 4A Leaf 0 DAR driver exercising Flight Cards, DAR 0xF3/  : || [B.5] ENGINE    ||
// ||   :   0xF9 codes, Null-Sink Dominance, canary non-mutation, OS_SAVE_OK wide-SIMD stripping & 8..64B SIMD rungs.   : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | archetype=operational | subsystems=4 | zero_heap=true | omni_null=true         : || [B.5] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.5] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] 4x4 DAR CELL | AUDIT --> CLOSING | Floor 4A Driver Audit   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Standalone Capabilities Driver Audit Index (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]---------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_probe : External Floor 4A Hub+Leaves DAR cell (18 static asserts + 1 OMNI_TRIPWIRE = 19).          | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 18 OMNI_STATIC_ASSERT pins locking 5-stage Hub 0x00..0x0F & Leaves 0..3.   | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Non-destructive driver self-audit checking Hub+Leaves IDs & B.1..B.4.      | || [A.0] STEP_2    ||
// || | - [A.3]    [ASSERT]   Live Gate    : 1 OMNI_TRIPWIRE + 4-Signal Quad c_cap_triad_gate() gating main() exit.     | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : 4-Signal Quad map & DAR_MAP 1..4 pointing to error_codes/capabilities.     | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.         | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Dual WHY & 22-key @audit_contract (domain=tests, static_asserts=19).       | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Static ABI & Baton Calipers) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, 48+16=64 partition, Option 4 -8/-7, 24B/8B/20B PODs & Leaf 0 0x01 baton at compile time.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any Floor 4A Leaf 0 layout, alignment, or baton drift before a single test binary executes.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates 7 OMNI_STATIC_ASSERT calipers across C99..C23 and C++20..23 compiler dialects.            | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (7 pins hold) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile error on ABI drift)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Seven Compile-Time Floor 4A Leaf 0 ABI & Baton Calipers ]------------------------------------------ | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_1A    ||
    (OMNI_CAP_TYPES_INTERFACE_REV == OMNI_C_CAP_TEST_REV)                                                            // | || [A.1] PIN_1B1   ||
        && (OMNI_CAPABILITIES_INTERFACE_REV == OMNI_C_CAP_TEST_REV),                                                 // | || [A.1] PIN_1B2   ||
    c_cap_rev5_pin,                                                                                                  // | || [A.1] PIN_1U    ||
    "Floor 4A capabilities/types.h must lock ABI interface Rev 5"                                                    // | || [A.1] PIN_1C    ||
);                                                                                                                 // ==| || [A.1] PIN_1E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_2A    ||
    (OMNI_CAP_DOMAIN_COUNT == OMNI_C_CAP_EXP_DOMAINS)                                                                // | || [A.1] PIN_2B0   ||
        && (OMNI_CAP_FEATURE_BITS == OMNI_C_CAP_EXP_BITS)                                                            // | || [A.1] PIN_2B1   ||
        && (OMNI_CAP_RESERVED_BITS == OMNI_C_CAP_EXP_RSV),                                                           // | || [A.1] PIN_2B2   ||
    c_cap_48b_6dom_pin,                                                                                              // | || [A.1] PIN_2U    ||
    "Floor 4A must partition 64-bit word into 6 domains (48 active bits) + 16 reserved zero bits"                    // | || [A.1] PIN_2C    ||
);                                                                                                                 // ==| || [A.1] PIN_2E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_3A    ||
    (OMNI_CAP_CSR_RIGHTS_SLOT == (-8)) && (OMNI_CAP_CSR_BUS_SLOT == (-7))                                            // | || [A.1] PIN_3B1   ||
        && (OMNI_CAP_LEAF_COUNT == OMNI_C_CAP_EXP_LEAVES)                                                            // | || [A.1] PIN_3B2   ||
        && (OMNI_CAP_COHERENT_STATES == OMNI_C_CAP_EXP_COHERENT),                                                    // | || [A.1] PIN_3B3   ||
    c_cap_option4_and_dag_pin,                                                                                       // | || [A.1] PIN_3U    ||
    "Option 4 @-8 rights / @-7 bus and 4-leaf / 5-state Floor 4A DAG must stay pinned"                               // | || [A.1] PIN_3C    ||
);                                                                                                                 // ==| || [A.1] PIN_3E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_4A    ||
    (sizeof(omnicode_cap_set_t) == (size_t)OMNI_C_CAP_EXP_SET_BYTES)                                                 // | || [A.1] PIN_4B1   ||
        && (sizeof(omnicode_cap_domain_spec_t) == (size_t)OMNI_CAP_DOMAIN_SPEC_BYTES)                                // | || [A.1] PIN_4B2   ||
        && (sizeof(omnicode_cap_domain_table_t) == (size_t)OMNI_CAP_DOMAIN_TABLE_BYTES)                              // | || [A.1] PIN_4B3   ||
        && ((int)OMNI_CAP_TYPES_SRC_CONFIG_DATA == 3),                                                               // | || [A.1] PIN_4B4   ||
    c_cap_set_24b_pin,                                                                                               // | || [A.1] PIN_4U    ||
    "CapSet (24B), domain_spec (16B), domain_table (104B) & SRC_CONFIG_DATA==3 must stay pinned"                     // | || [A.1] PIN_4C    ||
);                                                                                                                 // ==| || [A.1] PIN_4E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_5A    ||
    (sizeof(omnicode_cap_types_cfg_t) == (size_t)OMNI_C_CAP_EXP_CFG_BYTES)                                           // | || [A.1] PIN_5B1   ||
        && (OMNI_ALIGNOF(omnicode_cap_types_cfg_t) == OMNI_U_CONST(2)),                                              // | || [A.1] PIN_5B2   ||
    c_cap_cfg_8b_pin,                                                                                                // | || [A.1] PIN_5U    ||
    "omnicode_cap_types_cfg_t must lock exact 8B size and 2B alignment"                                              // | || [A.1] PIN_5C    ||
);                                                                                                                 // ==| || [A.1] PIN_5E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_6A    ||
    (sizeof(omnicode_cap_types_flight_card_t) == (size_t)OMNI_C_CAP_EXP_FC_BYTES)                                    // | || [A.1] PIN_6B1   ||
        && (OMNI_ALIGNOF(omnicode_cap_types_flight_card_t) == OMNI_U_CONST(4)),                                      // | || [A.1] PIN_6B2   ||
    c_cap_fc_20b_pin,                                                                                                // | || [A.1] PIN_6U    ||
    "omnicode_cap_types_flight_card_t must lock exact 20B size and 4B alignment"                                     // | || [A.1] PIN_6C    ||
);                                                                                                                 // ==| || [A.1] PIN_6E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7A    ||
    (OMNI_CAP_TYPES_LEAF_BIT == 0x01U) && (OMNI_CAP_TYPES_BATON_BIT == 0x01U)                                        // | || [A.1] PIN_7B1   ||
        && (OMNI_CAP_TYPES_CUMULATIVE_MASK == 0x01U) && (OMNI_CAP_TYPES_BATON_MASK == 0x01U)                         // | || [A.1] PIN_7B2   ||
        && (OMNI_CAPABILITIES_TYPES_SEALED == 1U),                                                                   // | || [A.1] PIN_7B3   ||
    c_cap_leaf0_baton_pin,                                                                                           // | || [A.1] PIN_7U    ||
    "Floor 4A Leaf 0 uniform 4-macro baton must lock 0x01 and SEALED=1"                                              // | || [A.1] PIN_7C    ||
);                                                                                                                 // ==| || [A.1] PIN_7E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_8A    ||
    (sizeof(omnicode_cap_envelope_t) == (size_t)OMNI_C_CAP_EXP_ENV_BYTES)                                            // | || [A.1] PIN_8B1   ||
        && (OMNI_ALIGNOF(omnicode_cap_envelope_t) == OMNI_U_CONST(2))                                                // | || [A.1] PIN_8B2   ||
        && (sizeof(omnicode_cap_envelope_cfg_t) == (size_t)OMNI_C_CAP_EXP_ENV_CFG_BYTES)                             // | || [A.1] PIN_8B3   ||
        && (OMNI_ALIGNOF(omnicode_cap_envelope_cfg_t) == OMNI_U_CONST(2))                                            // | || [A.1] PIN_8B4   ||
        && (sizeof(omnicode_cap_envelope_flight_card_t) == (size_t)OMNI_C_CAP_EXP_FC_BYTES)                          // | || [A.1] PIN_8B5   ||
        && (OMNI_ALIGNOF(omnicode_cap_envelope_flight_card_t) == OMNI_U_CONST(4))                                    // | || [A.1] PIN_8B6   ||
        && (sizeof(omnicode_cap_envelope_row_t) == (size_t)OMNI_CAP_ENVELOPE_ROW_BYTES)                              // | || [A.1] PIN_8B7   ||
        && (sizeof(omnicode_cap_envelope_table_t) == (size_t)OMNI_CAP_ENVELOPE_TABLE_BYTES)                          // | || [A.1] PIN_8B8   ||
        && ((int)OMNI_CAP_ENVELOPE_SRC_CONFIG_DATA == 3),                                                            // | || [A.1] PIN_8B9   ||
    c_cap_env_pods_pin,                                                                                              // | || [A.1] PIN_8U    ||
    "Floor 4A Leaf 1 PODs (8B/12B/20B/24B/104B) & SRC_CONFIG_DATA==3 must stay pinned"                               // | || [A.1] PIN_8C    ||
);                                                                                                                 // ==| || [A.1] PIN_8E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_9A    ||
    (OMNI_CAP_ENVELOPE_INTERFACE_REV == OMNI_C_CAP_TEST_REV)                                                         // | || [A.1] PIN_9B1   ||
        && (OMNI_CAP_ENVELOPE_COUNT == OMNI_C_CAP_EXP_ENV_COUNT)                                                     // | || [A.1] PIN_9B2   ||
        && (OMNI_CAP_ENV_RAM_DESKTOP_RESERVE_MIB == OMNI_C_CAP_EXP_DESKTOP_RAM)                                      // | || [A.1] PIN_9B3   ||
        && (OMNI_CAP_ENV_VRAM_DISPLAY_FLOOR_MIB == OMNI_U_CONST(350)),                                               // | || [A.1] PIN_9B4   ||
    c_cap_env_tiers_pin,                                                                                             // | || [A.1] PIN_9U    ||
    "Floor 4A Leaf 1 must lock Rev 5, 4 envelopes, 3072 MiB RAM and 350 MiB VRAM floors"                             // | || [A.1] PIN_9C    ||
);                                                                                                                 // ==| || [A.1] PIN_9E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_AA    ||
    (OMNI_CAP_ENVELOPE_LEAF_BIT == 0x02U) && (OMNI_CAP_ENVELOPE_BATON_BIT == 0x02U)                                  // | || [A.1] PIN_AB1   ||
        && (OMNI_CAP_ENVELOPE_CUMULATIVE_MASK == 0x03U)                                                              // | || [A.1] PIN_AB2   ||
        && (OMNI_CAP_ENVELOPE_BATON_MASK == 0x03U)                                                                   // | || [A.1] PIN_AB3   ||
        && (OMNI_CAPABILITIES_ENVELOPE_SEALED == 1U),                                                                // | || [A.1] PIN_AB4   ||
    c_cap_leaf1_baton_pin,                                                                                           // | || [A.1] PIN_AU    ||
    "Floor 4A Leaf 1 uniform 4-macro baton must lock 0x02->0x03 and SEALED=1"                                        // | || [A.1] PIN_AC    ||
);                                                                                                                 // ==| || [A.1] PIN_AE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BA    ||
    (sizeof(omnicode_hal_bus_descriptor_t) == (size_t)OMNI_C_CAP_EXP_BUS_DESC_BYTES)                                 // | || [A.1] PIN_BB1   ||
        && (OMNI_ALIGNOF(omnicode_hal_bus_descriptor_t) == OMNI_U_CONST(8))                                          // | || [A.1] PIN_BB2   ||
        && (sizeof(omnicode_cap_bus_cfg_t) == (size_t)OMNI_C_CAP_EXP_BUS_CFG_BYTES)                                  // | || [A.1] PIN_BB3   ||
        && (sizeof(omnicode_hal_surface_row_t) == (size_t)OMNI_C_CAP_EXP_BUS_ROW_BYTES)                              // | || [A.1] PIN_BB4   ||
        && (sizeof(omnicode_cap_bus_table_t) == (size_t)OMNI_C_CAP_EXP_BUS_TBL_BYTES)                                // | || [A.1] PIN_BB5   ||
        && (sizeof(omnicode_cap_bus_flight_card_t) == (size_t)OMNI_C_CAP_EXP_FC_BYTES)                               // | || [A.1] PIN_BB6   ||
        && ((int)OMNI_CAP_BUS_SRC_CONFIG_DATA == 3),                                                                 // | || [A.1] PIN_BB7   ||
    c_cap_bus_pods_pin,                                                                                              // | || [A.1] PIN_BU    ||
    "Floor 4A Leaf 2 PODs (64B/12B/16B/120B/20B) & SRC_CONFIG_DATA==3 must stay pinned"                              // | || [A.1] PIN_BC    ||
);                                                                                                                 // ==| || [A.1] PIN_BE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CA    ||
    (OMNI_CAP_BUS_INTERFACE_REV == OMNI_C_CAP_TEST_REV)                                                              // | || [A.1] PIN_CB1   ||
        && (OMNI_HAL_SURFACE_COUNT == OMNI_C_CAP_EXP_BUS_SURFS)                                                      // | || [A.1] PIN_CB2   ||
        && (OMNI_HAL_CAP_BIT_COUNT == OMNI_C_CAP_EXP_BUS_BITS)                                                       // | || [A.1] PIN_CB3   ||
        && (OMNI_HAL_SURFACE_MASK_ALL == OMNI_C_CAP_EXP_BUS_SMASK)                                                   // | || [A.1] PIN_CB4   ||
        && (OMNI_HAL_CAP_VALID_MASK16 == OMNI_C_CAP_EXP_BUS_MASK16)                                                  // | || [A.1] PIN_CB5   ||
        && (OMNI_HAL_BUS_CSR_SLOT == (-7)),                                                                          // | || [A.1] PIN_CB6   ||
    c_cap_bus_surfs_pin,                                                                                             // | || [A.1] PIN_CU    ||
    "Floor 4A Leaf 2 must lock Rev 5, 7 HAL surfaces (0x7F), 16 bits (0xFFFF) & @-7 CSR slot"                        // | || [A.1] PIN_CC    ||
);                                                                                                                 // ==| || [A.1] PIN_CE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_DA    ||
    (OMNI_CAP_BUS_LEAF_BIT == 0x04U) && (OMNI_CAP_BUS_BATON_BIT == 0x04U)                                            // | || [A.1] PIN_DB1   ||
        && (OMNI_CAP_BUS_CUMULATIVE_MASK == 0x07U)                                                                   // | || [A.1] PIN_DB2   ||
        && (OMNI_CAP_BUS_BATON_MASK == 0x07U)                                                                        // | || [A.1] PIN_DB3   ||
        && (OMNI_CAPABILITIES_BUS_SEALED == 1U),                                                                     // | || [A.1] PIN_DB4   ||
    c_cap_leaf2_baton_pin,                                                                                           // | || [A.1] PIN_DU    ||
    "Floor 4A Leaf 2 uniform 4-macro baton must lock 0x04->0x07 and SEALED=1"                                        // | || [A.1] PIN_DC    ||
);                                                                                                                 // ==| || [A.1] PIN_DE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_EA    ||
    (sizeof(omnicode_body_capabilities_t) == (size_t)OMNI_C_CAP_EXP_BODY_BYTES)                                      // | || [A.1] PIN_EB1   ||
        && (OMNI_ALIGNOF(omnicode_body_capabilities_t) == (size_t)OMNI_C_CAP_EXP_BODY_ALIGN)                         // | || [A.1] PIN_EB2   ||
        && (offsetof(omnicode_body_capabilities_t, bus) == (size_t)0U)                                               // | || [A.1] PIN_EB3   ||
        && (offsetof(omnicode_body_capabilities_t, caps) == (size_t)64U)                                             // | || [A.1] PIN_EB4   ||
        && (offsetof(omnicode_body_capabilities_t, handoff_cap_word64) == (size_t)88U)                               // | || [A.1] PIN_EB5   ||
        && (offsetof(omnicode_body_capabilities_t, chassis) == (size_t)96U)                                          // | || [A.1] PIN_EB6   ||
        && (offsetof(omnicode_body_capabilities_t, envelope) == (size_t)108U)                                        // | || [A.1] PIN_EB7   ||
        && (offsetof(omnicode_body_capabilities_t, interface_rev) == (size_t)116U)                                   // | || [A.1] PIN_EB8   ||
        && (offsetof(omnicode_body_capabilities_t, reserved_pad) == (size_t)124U)                                    // | || [A.1] PIN_EB9   ||
        && (sizeof(omnicode_cap_probe_cfg_t) == (size_t)OMNI_C_CAP_EXP_PROBE_CFG_BYTES)                              // | || [A.1] PIN_EBA   ||
        && (sizeof(omnicode_cap_isa_profile_row_t) == (size_t)OMNI_C_CAP_EXP_ISA_ROW_BYTES)                          // | || [A.1] PIN_EBB   ||
        && (sizeof(omnicode_cap_probe_table_t) == (size_t)OMNI_C_CAP_EXP_PROBE_TBL_BYTES)                            // | || [A.1] PIN_EBC   ||
        && (sizeof(omnicode_cap_probe_flight_card_t) == (size_t)OMNI_C_CAP_EXP_FC_BYTES)                             // | || [A.1] PIN_EBD   ||
        && ((int)OMNI_CAP_PROBE_SRC_CONFIG_DATA == 3),                                                               // | || [A.1] PIN_EBE   ||
    c_cap_probe_pods_pin,                                                                                            // | || [A.1] PIN_EU    ||
    "Floor 4A Leaf 3 PODs (128B/12B/16B/120B/20B), offsets 0..124 & SRC_CONFIG_DATA==3 locked"                       // | || [A.1] PIN_EC    ||
);                                                                                                                 // ==| || [A.1] PIN_EE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_FA    ||
    (OMNI_CAP_PROBE_INTERFACE_REV == OMNI_C_CAP_TEST_REV)                                                            // | || [A.1] PIN_FB1   ||
        && (OMNI_CAP_ISA_PROFILE_COUNT == OMNI_C_CAP_EXP_ISA_COUNT)                                                  // | || [A.1] PIN_FB2   ||
        && (OMNI_CAP_HANDOFF_EXPORT_BYTES == OMNI_C_CAP_EXP_HND_BYTES)                                               // | || [A.1] PIN_FB3   ||
        && (OMNI_CAP_HANDOFF_OFFSET_BYTES == OMNI_C_CAP_EXP_HND_OFFSET)                                              // | || [A.1] PIN_FB4   ||
        && (OMNI_CAP_PROBE_CSR_RIGHTS_SLOT == (-8)) && (OMNI_CAP_PROBE_CSR_BUS_SLOT == (-7))                         // | || [A.1] PIN_FB5   ||
        && (OMNI_CAP_PROBE_CSR_DMA_SLOT == (-10)) && (OMNI_CAP_PROBE_CSR_VECTOR_SLOT == (-11))                       // | || [A.1] PIN_FB6A  ||
        && (OMNI_CAP_PROBE_CSR_SURFACE_SLOT == (-12)) && (OMNI_CAP_PROBE_CSR_POWER_SLOT == (-13))                    // | || [A.1] PIN_FB6B  ||
        && (OMNI_CAP_PROBE_CSR_BIND_COUNT == 6U) && (OMNI_CAP_CSR_BIND_CORE == 0x03U)                                // | || [A.1] PIN_FB7   ||
        && (OMNI_CAP_CSR_BIND_DMA == 0x20U) && (OMNI_CAP_CSR_BIND_FULL == 0x3FU)                                     // | || [A.1] PIN_FB8   ||
        && ((sizeof(omnicode_aligned_regbank_t) + (size_t)OMNI_CAP_HANDOFF_SECTOR_SLICE_BYTES                        // | || [A.1] PIN_FB9A  ||
             + sizeof(omnicode_hal_bus_descriptor_t) + sizeof(omnicode_body_capabilities_t))                         // | || [A.1] PIN_FB9B  ||
            == (size_t)OMNI_SECTOR_SIZE_BYTES),                                                                      // | || [A.1] PIN_FB9C  ||
    c_cap_probe_csrs_and_handoff_pin,                                                                                // | || [A.1] PIN_FU    ||
    "Floor 4A Leaf 3 locks Rev 5, 7 ISAs, 8B handoff, 6 CSRs (-8/-7/-10..-13) & 512B zero-page"                      // | || [A.1] PIN_FC    ||
);                                                                                                                 // ==| || [A.1] PIN_FE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_GA    ||
    (OMNI_CAP_PROBE_LEAF_BIT == 0x08U) && (OMNI_CAP_PROBE_BATON_BIT == 0x08U)                                        // | || [A.1] PIN_GB1   ||
        && (OMNI_CAP_PROBE_CUMULATIVE_MASK == 0x0FU)                                                                 // | || [A.1] PIN_GB2   ||
        && (OMNI_CAP_PROBE_BATON_MASK == 0x0FU)                                                                      // | || [A.1] PIN_GB3   ||
        && (OMNI_CAPABILITIES_PROBE_SEALED == 1U),                                                                   // | || [A.1] PIN_GB4   ||
    c_cap_leaf3_baton_pin,                                                                                           // | || [A.1] PIN_GU    ||
    "Floor 4A Leaf 3 uniform 4-macro baton must lock 0x08->0x0F and SEALED=1"                                        // | || [A.1] PIN_GC    ||
);                                                                                                                 // ==| || [A.1] PIN_GE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_HA    ||
    (OMNI_CCAP_S0_MASK == 0x00U) && (OMNI_CCAP_S0_TIP == 0x00U) && (OMNI_CCAP_S0_SEALED == 0U)                       // | || [A.1] PIN_HB0   ||
        && (OMNI_CCAP_S0_NO_H == 1U)                                                                                 // | || [A.1] PIN_HB0H  ||
        && (OMNI_CCAP_S1_MASK == 0x01U) && (OMNI_CCAP_S1_TIP == 0x01U)                                               // | || [A.1] PIN_HB1A  ||
        && (OMNI_CCAP_S1_SEALED == 0U)                                                                               // | || [A.1] PIN_HB1B  ||
        && (OMNI_CCAP_S2_MASK == 0x03U) && (OMNI_CCAP_S2_TIP == 0x02U)                                               // | || [A.1] PIN_HB2A  ||
        && (OMNI_CCAP_S2_SEALED == 0U)                                                                               // | || [A.1] PIN_HB2B  ||
        && (OMNI_CCAP_S3_MASK == 0x07U) && (OMNI_CCAP_S3_TIP == 0x04U)                                               // | || [A.1] PIN_HB3A  ||
        && (OMNI_CCAP_S3_SEALED == 0U)                                                                               // | || [A.1] PIN_HB3B  ||
        && (OMNI_CCAP_S4_MASK == 0x0FU) && (OMNI_CCAP_S4_TIP == 0x08U)                                               // | || [A.1] PIN_HB4A  ||
        && (OMNI_CCAP_S4_SEALED == 1U),                                                                              // | || [A.1] PIN_HB4B  ||
    c_cap_hub_5stage_dag_pin,                                                                                        // | || [A.1] PIN_HU    ||
    "Floor 4A Hub must stage 0x00->0x01->0x03->0x07->0x0F monotonically and seal strictly at 0x0F"                   // | || [A.1] PIN_HC    ||
);                                                                                                                 // ==| || [A.1] PIN_HE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_IA    ||
    (OMNI_CAPABILITIES_HUB_INTERFACE_REV == OMNI_C_CAP_TEST_REV)                                                     // | || [A.1] PIN_IB1   ||
        && (OMNI_CAPABILITIES_BEDROCK_LIMB_BIT == 0x0200U)                                                           // | || [A.1] PIN_IB2   ||
        && (sizeof(omnicode_capabilities_cfg_t) == (size_t)OMNI_CAPABILITIES_POD_CFG_BYTES)                          // | || [A.1] PIN_IB3   ||
        && (sizeof(omnicode_capabilities_flight_card_t) == (size_t)OMNI_CAPABILITIES_POD_FC_BYTES)                   // | || [A.1] PIN_IB4   ||
        && ((int)OMNI_CAPABILITIES_SRC_CONFIG_DATA == 3)                                                             // | || [A.1] PIN_IB5   ||
        && (OMNI_CAPABILITIES_SEALED == 1U),                                                                         // | || [A.1] PIN_IB6   ||
    c_cap_hub_pods_and_limb_pin,                                                                                     // | || [A.1] PIN_IU    ||
    "Floor 4A Hub 8B/20B PODs, Limb 0x40, SRC_CONFIG_DATA==3 & OMNI_CAPABILITIES_SEALED==1 locked"                   // | || [A.1] PIN_IC    ||
);                                                                                                                 // ==| || [A.1] PIN_IE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive 4-Suite Self-Audit) | Z=0 NEVER_FAIL ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies non-null identity ID, Leaf 0 seal latch, and all 4 standalone DAR suites cleanly.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures negative fault tests, canary locks, OS_SAVE_OK & Flight Cards pass before main() exits 0.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks OMNI_CAP_TYPES_HEADER_ID, OMNI_CAPABILITIES_TYPES_SEALED & B.1..B.4 with zero heap.          | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4 suites & header ID clear) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (audit false)      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Driver Self-Audit Predicate ]------------------------------------------------------ | || [A.2.1] SELF_AU ||
/** @brief Verify non-null Leaves 0..3 identity IDs, seal latches, and all 4 DAR suites. */                          // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_cap_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return (OMNI_CAP_TYPES_HEADER_ID[0] != '\0')                                                                       // | || [A.2] SA_HDR1   ||
      && (OMNI_CAPABILITIES_TYPES_SEALED == OMNI_U_CONST(1))                                                         // | || [A.2] SA_HDR2   ||
      && (OMNI_CAP_ENVELOPE_HEADER_ID[0] != '\0')                                                                    // | || [A.2] SA_HDR3   ||
      && (OMNI_CAPABILITIES_ENVELOPE_SEALED == OMNI_U_CONST(1))                                                      // | || [A.2] SA_HDR4   ||
      && (OMNI_CAP_BUS_HEADER_ID[0] != '\0')                                                                         // | || [A.2] SA_HDR5   ||
      && (OMNI_CAPABILITIES_BUS_SEALED == OMNI_U_CONST(1))                                                           // | || [A.2] SA_HDR6   ||
      && (OMNI_CAP_PROBE_HEADER_ID[0] != '\0')                                                                       // | || [A.2] SA_HDR7   ||
      && (OMNI_CAPABILITIES_PROBE_SEALED == OMNI_U_CONST(1))                                                         // | || [A.2] SA_HDR8   ||
      && (OMNI_CAPABILITIES_HEADER_ID[0] != '\0')                                                                    // | || [A.2] SA_HDR9   ||
      && (OMNI_CAPABILITIES_SEALED == OMNI_U_CONST(1))                                                               // | || [A.2] SA_HDRA   ||
      && (c_cap_sec1_always_pass() == OMNI_CCAP_PROCEED)                                                             // | || [A.2] SA_S1     ||
      && (c_cap_sec2_never_fail() == OMNI_CCAP_PROCEED)                                                              // | || [A.2] SA_S2     ||
      && (c_cap_sec3_invariants() == OMNI_CCAP_PROCEED)                                                              // | || [A.2] SA_S3     ||
      && (c_cap_sec4_emergence() == OMNI_CCAP_PROCEED);                                                            // ==| || [A.2] SA_S4     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 4A driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_CAPABILITIES_TYPES_SEALED == OMNI_U_CONST(1))                                                              // | || [A.3] WIRE_2A   ||
        && (OMNI_CAPABILITIES_ENVELOPE_SEALED == OMNI_U_CONST(1))                                                    // | || [A.3] WIRE_2B   ||
        && (OMNI_CAPABILITIES_BUS_SEALED == OMNI_U_CONST(1))                                                         // | || [A.3] WIRE_2C   ||
        && (OMNI_CAPABILITIES_PROBE_SEALED == OMNI_U_CONST(1))                                                       // | || [A.3] WIRE_2D   ||
        && (OMNI_CAPABILITIES_SEALED == OMNI_U_CONST(1))                                                             // | || [A.3] WIRE_2D2  ||
        && (OMNI_CAPABILITIES_ACTIVE_MASK == OMNI_U_CONST(0x0F))                                                     // | || [A.3] WIRE_2D3  ||
        && (OMNI_CAPABILITIES_BEDROCK_LIMB_BIT == OMNI_U_CONST(0x0200))                                              // | || [A.3] WIRE_2D4  ||
        && (OMNI_CAP_PROBE_BATON_MASK == OMNI_U_CONST(0x0F))                                                         // | || [A.3] WIRE_2E   ||
        && (OMNI_CAP_MASK_ALL == OMNI_U_CONST(0x0F)),                                                                // | || [A.3] WIRE_2F   ||
    c_cap_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C capabilities driver must lock Leaves 0..3 SEALED=1 and baton 0x0F"                       // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C capabilities verdict through 4-Signal Quad (+1, 0, -1, -2). */                                 // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_cap_triad_gate(enum omnicode_c_cap_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_cap_driver_self_audit(), (int)OMNI_CCAP_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CCAP_HALT, (int)OMNI_CCAP_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CCAP_ROLLBACK, (int)OMNI_CCAP_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CCAP_PROCEED, (int)OMNI_CCAP_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CCAP_AWAIT, (int)OMNI_CCAP_AWAIT, (int)OMNI_CCAP_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 4A Leaf 0 verdicts 1-layer-up toward envelope/bus/probe & publishes DAR_MAP 1..4.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Flight Card, OS_SAVE_OK, reserved-zero, or CapSet regressions straight to error_codes.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF9/0xF3) and 4 DAR_MAP entries covering A.1..A.4 cleanly.          | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Leaf 0 clean) | 0=AWAIT (W^X/fallback) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3 RSV)     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF9 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 RBK) | NULL:TRIPWIRE (0xF3 HALT)       | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/capabilities.toml) ]-------------------| || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=types..probe:O   | res=R20 | code=T0.F4A.TYPES.ERR_DISARMED_RSV_LOCK | 0xF3         | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=envelope.h:B.2   | res=R10 | code=T0.F4A.ENVELOPE.ERR_LOCK_OR_STRICT_TRAP | 0xF3    | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=bus.h:B.1..2     | res=R15 | code=T0.F4A.BUS.ERR_HAL_PTR_ALIGNMENT | 0xF8           | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=probe.h:B.2..3   | res=R5  | code=T0.F4A.PROBE.ERR_RESERVED_HI16_BREACH | 0xF3      | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, 48-bit slices, OS_SAVE_OK gating & 24B CapSet checks converge before exit 0.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_cap_test_is_ready().      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 4A capabilities, 48 flags & 24B CapSet pass across C/C++.    : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 4A DAR cell locking 18 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad gating & DAR_MAP across all 6 strict C99..C23 & C++20..23 compiler tiers.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=4 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=19 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_probe | role=test_driver | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [class]   c_probe      : Standalone Floor 4A polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_cap_test_is_ready() & main() emitting TRACK0_C_CAPABILITIES_OK rev=5 bits=48. | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_CAP_DRIVER_ID & OMNI_C_CAP_TEST_SEALED completion latch.          | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & ALGO-02 V2 Triadic 3rd Key.               | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_cap_test_is_ready() and main() gating all 4 suites + Leaf 0 readiness probes.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor4_capabilities one deterministic PASS/FAIL stdout witness token across compilers.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_cap_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.                | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 4A Leaves 0..3 baton 0x0F & readiness hold. */                           // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_cap_test_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1] FN_RDY    ||
  return (OMNI_CAP_TYPES_BATON_MASK == OMNI_CAP_BIT_TYPES)                                                           // | || [C.1] RDY_1     ||
      && (OMNI_CAPABILITIES_TYPES_SEALED == OMNI_U_CONST(1))                                                         // | || [C.1] RDY_2     ||
      && (OMNI_CAP_ENVELOPE_BATON_MASK == OMNI_CAP_MASK_ENVELOPE)                                                    // | || [C.1] RDY_3     ||
      && (OMNI_CAPABILITIES_ENVELOPE_SEALED == OMNI_U_CONST(1))                                                      // | || [C.1] RDY_4     ||
      && (OMNI_CAP_BUS_BATON_MASK == OMNI_CAP_MASK_BUS)                                                              // | || [C.1] RDY_5     ||
      && (OMNI_CAPABILITIES_BUS_SEALED == OMNI_U_CONST(1))                                                           // | || [C.1] RDY_6     ||
      && (OMNI_CAP_PROBE_BATON_MASK == OMNI_CAP_MASK_ALL)                                                            // | || [C.1] RDY_7     ||
      && (OMNI_CAPABILITIES_PROBE_SEALED == OMNI_U_CONST(1))                                                         // | || [C.1] RDY_8     ||
      && omni_cap_types_is_ready() && omni_capabilities_types_is_ready()                                             // | || [C.1] RDY_9     ||
      && omni_cap_envelope_is_ready() && omni_capabilities_envelope_is_ready()                                       // | || [C.1] RDY_A     ||
      && omni_cap_bus_is_ready() && omni_capabilities_bus_is_ready()                                                 // | || [C.1] RDY_B     ||
      && omni_cap_probe_is_ready() && omni_capabilities_probe_is_ready()                                             // | || [C.1] RDY_C     ||
      && omni_capabilities_is_ready() && omni_capabilities_all_stages_ready();                                     // ==| || [C.1] RDY_D     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 4A C/C++ Leaves 0..3 probe across all 4 DAR suites. */                           // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_cap_triad_gate(OMNI_CCAP_PROCEED) != (int)OMNI_CCAP_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_cap_test_is_ready()) {                                                                              // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_CAPABILITIES_FAIL gate=-2\n");                                                            // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_CAPABILITIES_OK rev=%u mask=0x%02X bits=%u domains=%u envs=%u surfs=%u isas=%u\n",                   // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_CAP_TYPES_INTERFACE_REV,                                                                        // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_CAP_PROBE_BATON_MASK,                                                                           // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_CAP_FEATURE_BITS,                                                                               // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_CAP_DOMAIN_COUNT,                                                                               // | || [C.1] OK_PRN6   ||
      (unsigned)OMNI_CAP_ENVELOPE_COUNT,                                                                             // | || [C.1] OK_PRN7   ||
      (unsigned)OMNI_HAL_SURFACE_COUNT,                                                                              // | || [C.1] OK_PRN8   ||
      (unsigned)OMNI_CAP_ISA_PROFILE_COUNT);                                                                         // | || [C.1] OK_PRN9   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes calm 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 48 bits, 6 domains, OS_SAVE_OK, 24B CapSet & 6 C/C++ probes exit 0 )            | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Fallback, narrowed mode, or W^X-required missing-NX holds calmly )              | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any dirty hi16, domain, CapSet, SIMD rung, or canary fault exits 1 cleanly )    | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, or RSV_LOCK/void self-audit breach exits non-0 )      | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaf 0.         | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor4_capabilities, capabilities.h]                            | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 4A capabilities probe identity matching Block 1 @id. */                           // | || [C.3] DOC_ID    ||
#define OMNI_C_CAP_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_capabilities"                                     // | || [C.3] SEAL_ID   ||
/** @brief Preserved identity alias matching OMNI_C_CAP_DRIVER_ID. */                                                // | || [C.3] DOC_LID   ||
#define OMNI_C_CAP_TEST_ID OMNI_C_CAP_DRIVER_ID                                                                      // | || [C.3] SEAL_LID  ||
/** @brief Compile-time standalone Floor 4A driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_CAP_TEST_SEALED OMNI_U_CONST(1)                                                                       // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x0F sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once all 48 flags, OS save locks & CapSet pass.     : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_CAPABILITIES_OK across 6 C/C++ compilers.    : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 48 flags, OS_SAVE_OK & 24B CapSet clear.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; fallback, narrow, or W^X-required hold rested calmly.    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; dirty hi16, domain, CapSet, SIMD, or canary exits 1 cleanly.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, or RSV_LOCK self-audit breach aborted run. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Corinthians 6:15 (open:WEB) [C119.5[---0+]]                                            : || [C.5] THIRD_REF ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
