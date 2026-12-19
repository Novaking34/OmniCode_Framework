// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2D Integrity Probe        | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x07 DAG, Leaves 0..2 & Hub Cards. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2D probe brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/integrity/c_integrity_test.c    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_integrity                                                   | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 2D Verification - Standalone C/C++ Staged 3-Leaf Integrity Substrate Gate          | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor2d_integrity_verification                                   | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 2D Standalone Driver     | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-16                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2D Integrity Substrate Probe                                              | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 2D integrity.h (0x00..0x07), FNV, CRC, SHA-256 & Seal V2   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 6 passes, 8 masks, Leaves 0..2 + Hub Cards, NIST SHA-256 & Seal V2 | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  FNV-1a 32/64b (0x01) -> IEEE/Castagnoli CRC-32 (0x03) -> SHA-256 + 88B Seal V2 POD (0x07)        | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3/0xFF | TRAP_BOUNDS=0xF9 | TRAP_PARITY=0xFB | 0x00..0x07 leaves | 0x01..0x07 baton | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests subsystem:c_integrity_probe subsystems:4 class:c_probe floor:2                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/integrity/integrity.h | out: CMake CTest floor2_integrity         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 2D Boundary: NEVER includes bedrock.h, registers.h, capabilities or readers. | || [M.6] INVAR 2   ||
// || |                3. Stages 6 passes 0x00..0x07 & exercises FNV-1a, CRC-32/32C, UEFI, SHA-256, CT & 88B Seal V2.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 3:18                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "I counsel thee to buy of me gold tried in the fire, that thou mayest be rich; and white raiment, that"     : || [Z:-1] ANCHOR   ||
// ||   :   "thou mayest be clothed, and that the shame of thy nakedness do not appear; and anoint thine eyes with"     : || [Z:-1] ANCHOR+  ||
// ||   :   "eyesalve, that thou mayest see."                                                                           : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Daniel 6:22                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "My God has sent his angel, and has shut the lions' mouths, and they have not hurt me; because as before"   : || [Z:-1] LIGHT    ||
// ||   :   "him innocence was found in me; and also before you, O king, have I done no hurt."                          : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C126.146[0+0-+]] (Revelation 3:18) | [C90.62[-+-++]] (Daniel 6:22) dual-witness anchor        : || [Z:-1] COORD    ||
// ||   : @principle     Prove staged 0x00..0x07 Floor 2D integrity parity across all six freestanding C and C++ builds : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:815ccd8050f81ca3f70d1d5d:00fe401390b9e9a5032f29e3b922ade8ff05b52a028c4d7b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves fast hashes, boot/disk CRC checks, NIST SHA-256 digests, constant-time        : || [M.8] HUMAN     ||
// ||   :     compares, and 88-char V2 scripture seals match across six C and C++ compilers without touching heap RAM.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging integrity.h across 6 passes (0x00..07) : || [M.8] ENGINE    ||
// ||   :     and verifying Leaves 0..2 + Hub 8B/20B Flight Cards, execute() gates, NIST vectors & 88B/48B V2 bridge.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=25 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 2D probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 2D Intakes 0x00..0x07| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2D Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 2D probe (prelude.h + integrity.h + <stdio.h>; zero readers).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    6-Pass Monotonic DAG    : Steps integrity.h 0x00->0x07 + bare + NEED_ALL, capturing MASK/TIP/SEALED. | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/regs.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric constants, lengths, vectors & canaries out of Block 3.  | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_int_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 6-Pass Monotonic Integrity Inclusion (0x00 -> 0x01 -> 0x03 -> 0x07 x3) | STAGING ]--------------+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps integrity.h across 6 passes and captures ACTIVE_MASK, TIP_MASK & SEALED at every single stage.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves re-entrant Floor 2D leaf loading advances single-tip frontier 0x00..0x04 and latches 0->1.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_SEAL, bare #include, and NEED_ALL idempotently.        | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_INTEGRITY_NEED_NONE 1                                                                                   // | || [O.1] NEED_NONE ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_00   ||
enum { OMNI_CINT_S0_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_00   ||
enum { OMNI_CINT_S0_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_00    ||
enum { OMNI_CINT_S0_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_00   ||
#define OMNI_INTEGRITY_NEED_FNV 1                                                                                    // | || [O.1] NEED_FNV  ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_01   ||
enum { OMNI_CINT_S1_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_01   ||
enum { OMNI_CINT_S1_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_01    ||
enum { OMNI_CINT_S1_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_01   ||
#define OMNI_INTEGRITY_NEED_CRC 1                                                                                    // | || [O.1] NEED_CRC  ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_03   ||
enum { OMNI_CINT_S2_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_03   ||
enum { OMNI_CINT_S2_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_03    ||
enum { OMNI_CINT_S2_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_03   ||
#define OMNI_INTEGRITY_NEED_SEAL 1                                                                                   // | || [O.1] NEED_SEL  ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_07   ||
enum { OMNI_CINT_S3_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_07   ||
enum { OMNI_CINT_S3_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_07    ||
enum { OMNI_CINT_S3_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_07   ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_BAR  ||
enum { OMNI_CINT_S4_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_BAR  ||
enum { OMNI_CINT_S4_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_BAR   ||
enum { OMNI_CINT_S4_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_BAR  ||
#define OMNI_INTEGRITY_NEED_ALL 1                                                                                    // | || [O.1] NEED_ALL  ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.1] PASS_ALL  ||
enum { OMNI_CINT_S5_MASK = (unsigned)OMNI_INTEGRITY_ACTIVE_MASK };                                                   // | || [O.1] CAPT_ALL  ||
enum { OMNI_CINT_S5_TIP = (unsigned)OMNI_INTEGRITY_TIP_MASK };                                                       // | || [O.1] TIP_ALL   ||
enum { OMNI_CINT_S5_SEALED = (unsigned)OMNI_INTEGRITY_SEALED };                                                      // | || [O.1] SEAL_ALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 6 staged integrity.h passes finish freestanding mount. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 2D headers 100% freestanding while letting CTest read TRACK0_C_INTEGRITY_OK cleanly.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports <stdio.h> inside test driver only; never includes bedrock.h, registers.h or readers.        | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO_H   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Standalone Floor 2D Expected Bounds, Vectors & Canary Pins | Z=0 AXIOMS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Hoists all numeric constants, lengths, byte offsets, vectors & canaries out of Block 3 completely.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals in Block 3 and keeps all 6 C/C++ compiler checks strictly self-documenting| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pins Rev 5, FNV/CRC/UEFI/SHA-256/Seal V2 vectors, lengths, offsets, bad sources & canary stamps.    | || [O.3] DOC_HOW   ||
/** @brief Standalone Floor 2D integrity driver ABI revision pin (Rev 5). */                                         // | || [O.3] DOC_REV   ||
#define OMNI_C_INT_TEST_REV OMNI_U_CONST(5)                                                                          // | || [PIN] REV=5     ||
/** @brief Invalid provenance enum probe value triggering -1:ROLLBACK across all leaves/hub. */                      // | || [O.3] DOC_BSRC  ||
#define OMNI_CINT_BAD_SRC_RAW ((int)99)                                                                              // | || [PIN] BAD_SRC   ||
/** @brief Canary revision stamps proving zero sink mutation on faulted calls. */                                    // | || [O.3] DOC_CNY   ||
#define OMNI_CINT_HUB_CANARY_REV ((uint16_t)OMNI_INTEGRITY_STALE_REV_HI)                                             // | || [PIN] HUB_CNY   ||
#define OMNI_CINT_LEAF_CANARY_REV ((uint16_t)OMNI_U_CONST(99))                                                       // | || [PIN] LF_CNY    ||
/** @brief FNV-1a test vector strings and byte lengths hoisted out of Block 3. */                                    // | || [O.3] DOC_FNV   ||
#define OMNI_CINT_STR_A "a"                                                                                          // | || [O.3] STR_A     ||
#define OMNI_CINT_STR_FOOBAR "foobar"                                                                                // | || [O.3] STR_FOO   ||
#define OMNI_CINT_STR_OMNI "OMNI05LM"                                                                                // | || [O.3] STR_OMN   ||
#define OMNI_CINT_LEN_FOOBAR ((size_t)6U)                                                                            // | || [O.3] LEN_FOO   ||
#define OMNI_CINT_LEN_FOO_P1 ((size_t)3U)                                                                            // | || [O.3] LEN_FP1   ||
#define OMNI_CINT_LEN_OMNI ((size_t)8U)                                                                              // | || [O.3] LEN_OMN   ||
#define OMNI_CINT_LEN_OMNI_P1 ((size_t)4U)                                                                           // | || [O.3] LEN_OP1   ||
#define OMNI_CINT_SPAN_CAP_128 ((uint32_t)OMNI_U_CONST(128))                                                         // | || [O.3] CAP_128   ||
#define OMNI_CINT_SPAN_CAP_64 ((uint32_t)OMNI_U_CONST(64))                                                           // | || [O.3] CAP_64    ||
#define OMNI_CINT_SPAN_OVF_65 ((size_t)65U)                                                                          // | || [O.3] OVF_65    ||
/** @brief CRC-32/32C "123456789" & synthetic 24B UEFI "IBI SYST" header constants. */                               // | || [O.3] DOC_CRC   ||
#define OMNI_CINT_CRC_STR "123456789"                                                                                // | || [O.3] CRC_STR   ||
#define OMNI_CINT_CRC_LEN ((size_t)9U)                                                                               // | || [O.3] CRC_LEN   ||
#define OMNI_CINT_CRC_CHUNK ((size_t)3U)                                                                             // | || [O.3] CRC_CHK   ||
#define OMNI_CINT_UEFI_BYTES ((size_t)24U)                                                                           // | || [O.3] UEF_24    ||
#define OMNI_CINT_UEFI_CRC_OFF ((size_t)16U)                                                                         // | || [O.3] UEF_16    ||
#define OMNI_CINT_UEFI_OOB_OFF ((size_t)21U)                                                                         // | || [O.3] UEF_21    ||
#define OMNI_CINT_UEFI_FLIP_IDX ((size_t)8U)                                                                         // | || [O.3] UEF_8     ||
#define OMNI_CINT_UEFI_REV_B0 ((uint8_t)0x00U)                                                                       // | || [O.3] UEF_R0    ||
#define OMNI_CINT_UEFI_REV_B1 ((uint8_t)0x02U)                                                                       // | || [O.3] UEF_R1    ||
#define OMNI_CINT_UEFI_SZ_B0 ((uint8_t)0x18U)                                                                        // | || [O.3] UEF_S0    ||
/** @brief SHA-256 boundary lengths (3B, 56B, 64B, 128B), CT flip indices & Seal V2 tokens. */                       // | || [O.3] DOC_SHA   ||
#define OMNI_CINT_SHA_STR_ABC "abc"                                                                                  // | || [O.3] SHA_ABC   ||
#define OMNI_CINT_SHA_LEN_ABC ((size_t)3U)                                                                           // | || [O.3] LEN_ABC   ||
#define OMNI_CINT_SHA_LEN_56 ((size_t)56U)                                                                           // | || [O.3] LEN_56    ||
#define OMNI_CINT_SHA_LEN_64 ((size_t)64U)                                                                           // | || [O.3] LEN_64    ||
#define OMNI_CINT_SHA_LEN_128 ((size_t)128U)                                                                         // | || [O.3] LEN_128   ||
#define OMNI_CINT_SHA_64A_HEX "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb"                     // | || [O.3] VEC_64A   ||
#define OMNI_CINT_SHA_BAD_HEX "BA7816BF8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"                     // | || [O.3] BAD_HEX   ||
#define OMNI_CINT_CT_MID_IDX ((size_t)15U)                                                                           // | || [O.3] CT_15     ||
#define OMNI_CINT_CT_END_IDX ((size_t)31U)                                                                           // | || [O.3] CT_31     ||
#define OMNI_CINT_V2_O_HI "OMNI-SEAL-V2:O:f81baa937c40f8af2bba0fc2:"                                                 // | || [O.3] V2_OH     ||
#define OMNI_CINT_V2_O_LO "6062f97a7ab3fb31c2821ee69460f7fd6948ed3b6d24f724"                                         // | || [O.3] V2_OL     ||
#define OMNI_CINT_V2_OPEN OMNI_CINT_V2_O_HI OMNI_CINT_V2_O_LO                                                        // | || [O.3] V2_OPN    ||
#define OMNI_CINT_V2_C_HI "OMNI-SEAL-V2:C:c87be2e6add23126466b5afd:"                                                 // | || [O.3] V2_CH     ||
#define OMNI_CINT_V2_C_LO "88e051894c391b03f61abb054f9e8e29cde36d8f0d2cc12f"                                         // | || [O.3] V2_CL     ||
#define OMNI_CINT_V2_CLOS OMNI_CINT_V2_C_HI OMNI_CINT_V2_C_LO                                                        // | || [O.3] V2_CLS    ||
#define OMNI_CINT_V2_Z_HI "OMNI-SEAL-V2:O:000000000000000000000000:"                                                 // | || [O.3] V2_ZH     ||
#define OMNI_CINT_V2_Z_LO "000000000000000000000000000000000000000000000000"                                         // | || [O.3] V2_ZL     ||
#define OMNI_CINT_V2_ZERO OMNI_CINT_V2_Z_HI OMNI_CINT_V2_Z_LO                                                        // | || [O.3] V2_ZRO    ||
#define OMNI_CINT_V2_U_HI "OMNI-SEAL-V2:O:F81BAA937C40F8AF2BBA0FC2:"                                                 // | || [O.3] V2_UH     ||
#define OMNI_CINT_V2_UPPR OMNI_CINT_V2_U_HI OMNI_CINT_V2_O_LO                                                        // | || [O.3] V2_UPP    ||
#define OMNI_CINT_V2_SHORT ((size_t)87U)                                                                             // | || [O.3] V2_87     ||
#define OMNI_CINT_V2_LONG ((size_t)89U)                                                                              // | || [O.3] V2_89     ||
#define OMNI_CINT_V2_CANARY_MAG ((uint32_t)0xCAFEBABEUL)                                                             // | || [O.3] V2_CNY    ||
#define OMNI_CINT_U32_SHIFT8 ((unsigned int)8U)                                                                      // | || [O.3] SH_8      ||
#define OMNI_CINT_U32_SHIFT16 ((unsigned int)16U)                                                                    // | || [O.3] SH_16     ||
#define OMNI_CINT_U32_SHIFT24 ((unsigned int)24U)                                                                    // | || [O.3] SH_24     ||
#define OMNI_CINT_BYTE_MASK ((uint32_t)0xFFUL)                                                                       // | || [O.3] BYT_MSK   ||
#define OMNI_CINT_PAT_BASE ((uint8_t)0x41U)                                                                          // | || [O.3] PAT_41    ||
#define OMNI_CINT_PAT_MOD ((size_t)26U)                                                                              // | || [O.3] PAT_26    ||
#define OMNI_CINT_UEFI_SIG_LEN ((size_t)8U)                                                                          // | || [O.3] SIG_8     ||
#define OMNI_CINT_UEFI_SIG_STR "IBI SYST"                                                                            // | || [O.3] SIG_STR   ||
#define OMNI_CINT_UEFI_REV_OFF ((size_t)8U)                                                                          // | || [O.3] REV_8     ||
#define OMNI_CINT_UEFI_SZ_OFF ((size_t)12U)                                                                          // | || [O.3] SZ_12     ||
#define OMNI_CINT_UEFI_O17 ((size_t)17U)                                                                             // | || [O.3] U_17      ||
#define OMNI_CINT_UEFI_O18 ((size_t)18U)                                                                             // | || [O.3] U_18      ||
#define OMNI_CINT_UEFI_O19 ((size_t)19U)                                                                             // | || [O.3] U_19      ||
#define OMNI_CINT_UEFI_O9 ((size_t)9U)                                                                               // | || [O.3] U_9       ||
#define OMNI_CINT_FNV_T32_LEN ((size_t)32U)                                                                          // | || [O.3] FT32_LEN  ||
#define OMNI_CINT_FNV_T64_LEN ((size_t)64U)                                                                          // | || [O.3] FT64_LEN  ||
#define OMNI_CINT_CRC_HP_P1 ((size_t)4U)                                                                             // | || [O.3] CHP_P1    ||
#define OMNI_CINT_CRC_HP_P2 ((size_t)5U)                                                                             // | || [O.3] CHP_P2    ||
#define OMNI_CINT_SHA_LEN_0 ((size_t)0U)                                                                             // | || [O.3] LEN_0     ||
#define OMNI_CINT_HMAC_KEY_LEN ((size_t)4U)                                                                          // | || [O.3] HMK_4     ||
#define OMNI_CINT_HMAC_MSG_LEN ((size_t)28U)                                                                         // | || [O.3] HMM_28    ||
#define OMNI_CINT_HMAC_T96_LEN ((size_t)12U)                                                                         // | || [O.3] HMT_12    ||
#define OMNI_CINT_HMAC_SHORT_CAP ((size_t)11U)                                                                       // | || [O.3] HMT_11    ||
#define OMNI_CINT_EXP_SPAN_64M ((uint32_t)OMNI_U_CONST(67108864))                                                    // | || [O.3] SPN_64M   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Test Quad-State T4 Verdict Enum | Z=0 ONTOLOGY ]--------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares quad-state omnicode_c_int_verdict (+1/0/-1/-2) shared across Block 3..5 driver gates.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CTest driver failures cleanly split into rollback (-1) vs critical tripwire halt (-2).        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Maps PROCEED=1, AWAIT=0, ROLLBACK=-1, HALT=-2 onto Block 4 4-Signal Quad triad_gate.                | || [O.4] DOC_HOW   ||
/** @brief Quad-state verdict codes for standalone C/C++ Floor 2D integrity test driver. */                          // | || [O.4] DOC_ENUM  ||
enum omnicode_c_int_verdict {                                                                                        // | || [O.4] EN_VERD   ||
  OMNI_CINT_PROCEED = 1,                                                                                             // | || [+1] PROCEED    ||
  OMNI_CINT_AWAIT = 0,                                                                                               // | || [0] AWAIT       ||
  OMNI_CINT_ROLLBACK = -1,                                                                                           // | || [-1] ROLLBACK   ||
  OMNI_CINT_HALT = -2                                                                                                // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] EN_CLOSE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Loads each Floor 2D integrity piece step by step, then proves hashes, CRCs, SHA-256,   : || [O.5] HUMAN     ||
// ||   :   constant-time checks, and 88-char V2 seals pass every golden vector and trap every corrupt or zero input.   : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Standalone hosted C/C++ probe capturing 6 staged integrity.h passes     : || [O.5] ENGINE    ||
// ||   :   and verifying 4/8 DAG coherence, Twin-Rail Flight Cards, canary safety & Leaves 0..2 cryptographic parity.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | zero_deps=false | zero_heap=true | freestanding=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144       : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Standalone Floor 2D probe intake settled; yielding cleanly across OPENING --> BODY.                           : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Four Floor 2D Integrity Test Suites       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Hub+DAG | [B.2] Leaf 0 FNV | [B.3] Leaf 1 CRC | [B.4] Leaf 2 Seal | [B.5] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Suite Map (class=c_probe | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]------------------------+ || [B.0] ORG CHART ||
// || | - [class]  c_probe    : Four zero-heap standalone suites covering Hub + Leaves 0..2 (zero bare literals).       | || [B.0] HOST_CLS  ||
// || | - [B.1]    [Square]   : 6 staged passes (0x00..0x07), 8-mask sweep, Hub 4-state Flight Card & canary safety.    | || [B.0] ITEM_1    ||
// || | - [B.2]    <Triangle> : Leaf 0 FNV-1a 32/64 IETF vectors, 16B streaming, finalized-reuse, span & provenance.    | || [B.0] ITEM_2    ||
// || | - [B.3]    {Circle}   : Leaf 1 IEEE/Castagnoli CRC-32/32C, chunked stream, non-mutating UEFI header & cards.    | || [B.0] ITEM_3    ||
// || | - [B.4]    {Circle}   : Leaf 2 FIPS SHA-256 (0/3/56/64/128B), CT 1-bit flip & 88B OMNI-SEAL-V2 <-> 48B POD.     | || [B.0] ITEM_4    ||
// || | - [B.5]    {Circle}   : Dual-Audience WHY & @body_contract yielding cleanly to Block 4 QA bench.                | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Suite 1 - Staged 6-Pass DAG Climb, 8-Mask Sweep & Hub Twin-Rail Cards | Z=0 HUB ]-------------+ || [B.1] HUB_SUITE ||
// || | DOC: WHAT - Verifies 6 staged passes, 4/8 DAG coherence, Hub execute_from(), provenance 0..3 & canary safety.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees monotonic Floor 2D climbs, HALT-over-Null-Sink dominance & zero mutation on fault.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks captured S0..S5 enums, sweeps masks 0..7 + OOB 8 & exercises all 4 T4 states on Hub cards.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Staged 0x00..0x07 Capture, 4/8 DAG Sweep & Hub Execute Gate ]-------------------------------------- | || [B.1.1] HUB_CHK ||
/** @brief Suite 1: verify 6 staged passes, 4/8 DAG masks, Hub Flight Cards & provenance 0..3. */                    // | || [B.1] DOC_S1    ||
OMNI_NODISCARD static inline bool c_int_test_staged_and_hub_(void) OMNI_NOEXCEPT {                                   // | || [B.1] FN_S1     ||
  const omnicode_integrity_cfg_t full = OMNI_INTEGRITY_DEFAULT_CFG;                                                  // | || [B.1] FULL      ||
  omnicode_integrity_cfg_t part = OMNI_INTEGRITY_DEFAULT_CFG;                                                        // | || [B.1] PART      ||
  omnicode_integrity_cfg_t void_c = OMNI_INTEGRITY_DEFAULT_CFG;                                                      // | || [B.1] VOID      ||
  omnicode_integrity_cfg_t bad_c = OMNI_INTEGRITY_DEFAULT_CFG;                                                       // | || [B.1] BAD       ||
  omnicode_integrity_cfg_t out_c = OMNI_INTEGRITY_DEFAULT_CFG;                                                       // | || [B.1] OUT_C     ||
  omnicode_integrity_hub_source_t out_s = OMNI_INTEGRITY_SRC_DATA;                                                   // | || [B.1] OUT_S     ||
  omnicode_integrity_flight_card_t card;                                                                             // | || [B.1] CARD      ||
  unsigned int m = 0U;                                                                                               // | || [B.1] M         ||
  unsigned int coh = 0U;                                                                                             // | || [B.1] COH       ||
  const volatile int bad_raw = OMNI_CINT_BAD_SRC_RAW;                                                                // | || [B.1] BAD_RAW   ||
  if ((OMNI_CINT_S0_MASK != OMNI_INTEGRITY_MASK_NONE)                                                                // | || [B.1] S0_1      ||
      || (OMNI_CINT_S0_TIP != OMNI_INTEGRITY_MASK_NONE) || (OMNI_CINT_S0_SEALED != 0U)                               // | || [B.1] S0_2      ||
      || (OMNI_CINT_S1_MASK != OMNI_INTEGRITY_MASK_FNV)                                                              // | || [B.1] S1_1      ||
      || (OMNI_CINT_S1_TIP != OMNI_INTEGRITY_BIT_FNV) || (OMNI_CINT_S1_SEALED != 0U)                                 // | || [B.1] S1_2      ||
      || (OMNI_CINT_S2_MASK != OMNI_INTEGRITY_MASK_CRC)                                                              // | || [B.1] S2_1      ||
      || (OMNI_CINT_S2_TIP != OMNI_INTEGRITY_BIT_CRC) || (OMNI_CINT_S2_SEALED != 0U)                                 // | || [B.1] S2_2      ||
      || (OMNI_CINT_S3_MASK != OMNI_INTEGRITY_MASK_ALL)                                                              // | || [B.1] S3_1      ||
      || (OMNI_CINT_S3_TIP != OMNI_INTEGRITY_BIT_SEAL) || (OMNI_CINT_S3_SEALED != 1U)                                // | || [B.1] S3_2      ||
      || (OMNI_CINT_S4_MASK != OMNI_INTEGRITY_MASK_ALL) || (OMNI_CINT_S4_SEALED != 1U)                               // | || [B.1] S4_1      ||
      || (OMNI_CINT_S5_MASK != OMNI_INTEGRITY_MASK_ALL) || (OMNI_CINT_S5_SEALED != 1U)) {                            // | || [B.1] S5_1      ||
    return false;                                                                                                    // | || [B.1] STG_ERR   ||
  }                                                                                                                  // | || [B.1] ESTG      ||
  if (!omni_integrity_all_stages_ready() || !omni_integrity_self_audit()                                             // | || [B.1] RDY_1     ||
      || (omni_integrity_active_leaf_count() != (uint8_t)OMNI_INTEGRITY_LEAF_COUNT)                                  // | || [B.1] RDY_2     ||
      || ((uint32_t)OMNI_FNV_SPAN_DEFAULT_ABS != OMNI_CINT_EXP_SPAN_64M)                                             // | || [B.1] RDY_3     ||
      || ((uint32_t)OMNI_CRC_SPAN_DEFAULT_ABS != OMNI_CINT_EXP_SPAN_64M)) {                                          // | || [B.1] RDY_4     ||
    return false;                                                                                                    // | || [B.1] RDY_ERR   ||
  }                                                                                                                  // | || [B.1] ERDY      ||
  for (m = 0U; m < (unsigned int)OMNI_INTEGRITY_MASK_SPACE; ++m) {                                                   // | || [B.1] LP_M      ||
    if (omni_integrity_mask_is_coherent(m)) { ++coh; }                                                               // | || [B.1] INC_C     ||
  }                                                                                                                  // | || [B.1] ELP_M     ||
  if ((coh != (unsigned int)OMNI_INTEGRITY_COHERENT_STATES)                                                          // | || [B.1] COH_CK    ||
      || omni_integrity_mask_is_coherent((unsigned int)OMNI_INTEGRITY_BAD_MASK_OOB)                                  // | || [B.1] OOB_CK    ||
      || (omni_integrity_orch_triad_gate(OMNI_INTEGRITY_MASK_ALL) != 1)                                              // | || [B.1] GT_07     ||
      || (omni_integrity_orch_triad_gate(OMNI_INTEGRITY_MASK_CRC) != 0)                                              // | || [B.1] GT_03     ||
      || (omni_integrity_orch_triad_gate((unsigned int)OMNI_INTEGRITY_BAD_NO_FNV) != -1)) {                          // | || [B.1] GT_B06    ||
    return false;                                                                                                    // | || [B.1] DAG_ERR   ||
  }                                                                                                                  // | || [B.1] EDAG      ||
  if ((omni_integrity_execute_from(&full, OMNI_INTEGRITY_SRC_DATA, &out_c, &out_s, &card)                            // | || [B.1] EX_P1     ||
       != OMNI_INTEGRITY_HUB_PROCEED)                                                                                // | || [B.1] EX_P2     ||
      || (out_s != OMNI_INTEGRITY_SRC_DATA) || (card.commit_ok != 1U)                                                // | || [B.1] EX_P3     ||
      || (card.baton_mask != (uint8_t)OMNI_INTEGRITY_MASK_ALL)) {                                                    // | || [B.1] EX_P4     ||
    return false;                                                                                                    // | || [B.1] EX_PERR   ||
  }                                                                                                                  // | || [B.1] EEXP      ||
  if ((omni_integrity_execute_from(&full, OMNI_INTEGRITY_SRC_CONFIG, &out_c, &out_s, &card)                          // | || [B.1] EX_C1     ||
       != OMNI_INTEGRITY_HUB_AWAIT)                                                                                  // | || [B.1] EX_C2     ||
      || (out_s != OMNI_INTEGRITY_SRC_CONFIG)                                                                        // | || [B.1] EX_C3     ||
      || (omni_integrity_execute_from(&full, OMNI_INTEGRITY_SRC_CONFIG_DATA, &out_c, &out_s, &card)                  // | || [B.1] EX_CD1    ||
          != OMNI_INTEGRITY_HUB_AWAIT)                                                                               // | || [B.1] EX_CD2    ||
      || (out_s != OMNI_INTEGRITY_SRC_CONFIG_DATA)) {                                                                // | || [B.1] EX_CD3    ||
    return false;                                                                                                    // | || [B.1] EX_CERR   ||
  }                                                                                                                  // | || [B.1] EEXC      ||
  part.def_mask = (uint8_t)OMNI_INTEGRITY_MASK_CRC;                                                                  // | || [B.1] PT_SET    ||
  if ((omni_integrity_execute(&part, &out_c, &out_s, &card) != OMNI_INTEGRITY_HUB_AWAIT)                             // | || [B.1] PT_EX     ||
      || (omni_integrity_execute((const omnicode_integrity_cfg_t *)OMNI_NULL, &out_c, &out_s, &card)                 // | || [B.1] NL_EX     ||
          != OMNI_INTEGRITY_HUB_AWAIT)) {                                                                            // | || [B.1] NL_EQ     ||
    return false;                                                                                                    // | || [B.1] PT_ERR    ||
  }                                                                                                                  // | || [B.1] EPT       ||
  void_c.interface_rev = (uint16_t)OMNI_INTEGRITY_VOID_REV;                                                          // | || [B.1] VD_SET    ||
  bad_c.def_mask = (uint8_t)OMNI_INTEGRITY_BAD_CRC_ONLY;                                                             // | || [B.1] BD_SET    ||
  out_c.interface_rev = OMNI_CINT_HUB_CANARY_REV;                                                                    // | || [B.1] CNY_C     ||
  out_s = OMNI_INTEGRITY_SRC_DATA;                                                                                   // | || [B.1] CNY_S     ||
  if ((omni_integrity_execute(&void_c, &out_c, &out_s, &card) != OMNI_INTEGRITY_HUB_HALT)                            // | || [B.1] HLT_1     ||
      || (card.commit_ok != 0U) || (card.baton_mask != 0U)                                                           // | || [B.1] HLT_2     ||
      || (omni_integrity_execute(                                                                                    // | || [B.1] HLT_NL1   ||
              &void_c, (omnicode_integrity_cfg_t *)OMNI_NULL, &out_s, &card)                                         // | || [B.1] HLT_NL2   ||
          != OMNI_INTEGRITY_HUB_HALT)                                                                                // | || [B.1] HLT_NL3   ||
      || (omni_integrity_execute(&bad_c, &out_c, &out_s, &card) != OMNI_INTEGRITY_HUB_ROLLBACK)                      // | || [B.1] RBK_1     ||
      || (omni_integrity_execute_from(                                                                               // | || [B.1] BSR_1     ||
              &full, (omnicode_integrity_hub_source_t)bad_raw, &out_c, &out_s, &card)                                // | || [B.1] BSR_2     ||
          != OMNI_INTEGRITY_HUB_ROLLBACK)                                                                            // | || [B.1] BSR_3     ||
      || (out_c.interface_rev != OMNI_CINT_HUB_CANARY_REV) || (out_s != OMNI_INTEGRITY_SRC_DATA)) {                  // | || [B.1] CNY_CK    ||
    return false;                                                                                                    // | || [B.1] FLT_ERR   ||
  }                                                                                                                  // | || [B.1] EFLT      ||
  {                                                                                                                  // | || [B.1] TBL_OPN   ||
    omnicode_integrity_spec_table_t stbl;                                                                            // | || [B.1] STBL      ||
    omnicode_integrity_spec_table_t bad_t;                                                                           // | || [B.1] BTBL      ||
    omnicode_integrity_spec_table_t z_t;                                                                             // | || [B.1] ZTBL      ||
    uint64_t f0 = 0U;                                                                                                // | || [B.1] TF0       ||
    if ((omni_integrity_table_fallback(&stbl) != OMNI_INTEGRITY_HUB_PROCEED)                                         // | || [B.1] TF_OK     ||
        || (omni_integrity_table_validate(&stbl) != OMNI_INTEGRITY_HUB_PROCEED)                                      // | || [B.1] TV_OK     ||
        || (omni_integrity_table_fallback((omnicode_integrity_spec_table_t *)OMNI_NULL)                              // | || [B.1] TF_NL1    ||
            != OMNI_INTEGRITY_HUB_ROLLBACK)                                                                          // | || [B.1] TF_NL2    ||
        || (omni_integrity_table_validate((const omnicode_integrity_spec_table_t *)OMNI_NULL)                        // | || [B.1] TV_NL1    ||
            != OMNI_INTEGRITY_HUB_ROLLBACK)) {                                                                       // | || [B.1] TV_NL2    ||
      return false;                                                                                                  // | || [B.1] T_ER1     ||
    }                                                                                                                // | || [B.1] ET_1      ||
    f0 = omni_integrity_table_fnv1a64(&stbl);                                                                        // | || [B.1] T_FNV     ||
    bad_t = stbl;                                                                                                    // | || [B.1] T_CP1     ||
    bad_t.crc32c_cast_check ^= 1U;                                                                                   // | || [B.1] T_FLP     ||
    z_t = stbl;                                                                                                      // | || [B.1] T_CP2     ||
    omni_zero_bytes(z_t.sha256_vec_abc, sizeof(z_t.sha256_vec_abc));                                                 // | || [B.1] T_ZRO     ||
    if ((f0 == 0U) || (f0 == omni_integrity_table_fnv1a64(&bad_t))                                                   // | || [B.1] T_FCK     ||
        || (omni_integrity_table_validate(&bad_t) != OMNI_INTEGRITY_HUB_ROLLBACK)                                    // | || [B.1] T_BRB     ||
        || (omni_integrity_table_validate(&z_t) != OMNI_INTEGRITY_HUB_HALT)                                          // | || [B.1] T_ZHL     ||
        || (omni_integrity_table_eval_from(                                                                          // | || [B.1] T_EV1A    ||
                &stbl, OMNI_INTEGRITY_SRC_DATA, &full, OMNI_INTEGRITY_SRC_DATA, &out_c, &out_s)                      // | || [B.1] T_EV1B    ||
            != OMNI_INTEGRITY_HUB_PROCEED)                                                                           // | || [B.1] T_EV1C    ||
        || (out_s != OMNI_INTEGRITY_SRC_DATA)                                                                        // | || [B.1] T_EV1D    ||
        || (omni_integrity_table_eval_from(                                                                          // | || [B.1] T_EV2A    ||
                &stbl, OMNI_INTEGRITY_SRC_DATA, &full, OMNI_INTEGRITY_SRC_CONFIG, &out_c, &out_s)                    // | || [B.1] T_EV2B    ||
            != OMNI_INTEGRITY_HUB_AWAIT)                                                                             // | || [B.1] T_EV2C    ||
        || (out_s != OMNI_INTEGRITY_SRC_CONFIG_DATA)                                                                 // | || [B.1] T_EV2D    ||
        || (omni_integrity_table_eval_from(                                                                          // | || [B.1] T_EV3A    ||
                (const omnicode_integrity_spec_table_t *)OMNI_NULL, OMNI_INTEGRITY_SRC_FALLBACK,                     // | || [B.1] T_EV3B    ||
                &full, OMNI_INTEGRITY_SRC_DATA, &out_c, &out_s) != OMNI_INTEGRITY_HUB_AWAIT)                         // | || [B.1] T_EV3C    ||
        || (omni_integrity_table_eval_from(                                                                          // | || [B.1] T_EV4A    ||
                &z_t, OMNI_INTEGRITY_SRC_DATA, &full, OMNI_INTEGRITY_SRC_DATA, &out_c, &out_s)                       // | || [B.1] T_EV4B    ||
            != OMNI_INTEGRITY_HUB_HALT)                                                                              // | || [B.1] T_EV4C    ||
        || (omni_integrity_table_eval_from(                                                                          // | || [B.1] T_EV5A    ||
                &stbl, (omnicode_integrity_hub_source_t)bad_raw, &full, OMNI_INTEGRITY_SRC_DATA,                     // | || [B.1] T_EV5B    ||
                &out_c, &out_s) != OMNI_INTEGRITY_HUB_ROLLBACK)) {                                                   // | || [B.1] T_EV5C    ||
      return false;                                                                                                  // | || [B.1] T_ER2     ||
    }                                                                                                                // | || [B.1] ET_2      ||
  }                                                                                                                  // | || [B.1] TBL_CLS   ||
  return true;                                                                                                     // ==| || [B.1] S1_OK     ||
}                                                                                                                    // | || [B.1] END_S1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Suite 2 - Leaf 0 FNV-1a 32/64 Vectors, Streaming & Policy Cards | Z=0 FNV ]-----------------+ || [B.2] FNV_SUITE ||
// || | DOC: WHAT - Verifies FNV-1a 32/64 "", "a", "foobar", "OMNI05LM", 16B state, finalized-reuse & Leaf 0 cards.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms exact IETF basis/prime parity, streaming chunk invariance & 0-mutation HALT/ROLLBACK traps.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Runs single-shot, chunked state & execute_from() provenance/canary probes on fnv.h.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Leaf 0 FNV-1a IETF Vectors, 16B Streaming & Policy Card Gate ]------------------------------------- | || [B.2.1] FNV_CHK ||
/** @brief Suite 2: verify Leaf 0 FNV-1a 32/64 vectors, streaming state & Leaf 0 Flight Cards. */                    // | || [B.2] DOC_S2    ||
OMNI_NODISCARD static inline bool c_int_test_leaf0_fnv_(void) OMNI_NOEXCEPT {                                        // | || [B.2] FN_S2     ||
  static const char k_foo[] = OMNI_CINT_STR_FOOBAR;                                                                  // | || [B.2] K_FOO     ||
  static const char k_omn[] = OMNI_CINT_STR_OMNI;                                                                    // | || [B.2] K_OMN     ||
  const omnicode_fnv_cfg_t full = OMNI_FNV_DEFAULT_CFG;                                                              // | || [B.2] FULL      ||
  omnicode_fnv_cfg_t void_c = OMNI_FNV_DEFAULT_CFG;                                                                  // | || [B.2] VOID      ||
  omnicode_fnv_cfg_t out_c = OMNI_FNV_DEFAULT_CFG;                                                                   // | || [B.2] OUT_C     ||
  omnicode_fnv_source_t out_s = OMNI_FNV_SRC_DATA;                                                                   // | || [B.2] OUT_S     ||
  omnicode_fnv_flight_card_t card;                                                                                   // | || [B.2] CARD      ||
  omnicode_fnv_state_t st;                                                                                           // | || [B.2] ST        ||
  uint64_t h64 = 0U;                                                                                                 // | || [B.2] H64       ||
  uint32_t h32 = 0U;                                                                                                 // | || [B.2] H32       ||
  uint8_t dummy[OMNI_CINT_SPAN_OVF_65];                                                                              // | || [B.2] DUMMY     ||
  size_t i = 0U;                                                                                                     // | || [B.2] I         ||
  for (i = 0U; i < OMNI_CINT_SPAN_OVF_65; ++i) { dummy[i] = (uint8_t)i; }                                            // | || [B.2] INIT_D    ||
  if ((omni_fnv1a32_bytes("", 0U) != (uint32_t)OMNI_FNV32_OFFSET_BASIS)                                              // | || [B.2] V32_0     ||
      || (omni_fnv1a32_bytes(OMNI_CINT_STR_A, 1U) != OMNI_FNV_VEC32_A)                                               // | || [B.2] V32_A     ||
      || (omni_fnv1a32_bytes(k_foo, OMNI_CINT_LEN_FOOBAR) != OMNI_FNV_VEC32_FOOBAR)                                  // | || [B.2] V32_F     ||
      || (omni_fnv1a64_bytes("", 0U) != (uint64_t)OMNI_FNV64_OFFSET_BASIS)                                           // | || [B.2] V64_0     ||
      || (omni_fnv1a64_bytes(OMNI_CINT_STR_A, 1U) != OMNI_FNV_VEC64_A)                                               // | || [B.2] V64_A     ||
      || (omni_fnv1a64_bytes(k_foo, OMNI_CINT_LEN_FOOBAR) != OMNI_FNV_VEC64_FOOBAR)) {                               // | || [B.2] V64_F     ||
    return false;                                                                                                    // | || [B.2] VEC_ERR   ||
  }                                                                                                                  // | || [B.2] EVEC      ||
  if ((omni_fnv_state_init(&st) != OMNI_FNV_PROCEED)                                                                 // | || [B.2] ST_I      ||
      || (omni_fnv_state_update(                                                                                     // | || [B.2] ST_U1A    ||
              &st, k_omn, OMNI_CINT_LEN_OMNI_P1, OMNI_CINT_SPAN_CAP_128) != OMNI_FNV_PROCEED)                        // | || [B.2] ST_U1B    ||
      || (omni_fnv_state_update(                                                                                     // | || [B.2] ST_U2A    ||
              &st, k_omn + OMNI_CINT_LEN_OMNI_P1, OMNI_CINT_LEN_OMNI_P1, OMNI_CINT_SPAN_CAP_128)                     // | || [B.2] ST_U2B    ||
          != OMNI_FNV_PROCEED)                                                                                       // | || [B.2] ST_U2C    ||
      || (st.hash64 != omni_fnv1a64_bytes(k_omn, OMNI_CINT_LEN_OMNI))                                                // | || [B.2] ST_EQ64   ||
      || (st.hash32 != omni_fnv1a32_bytes(k_omn, OMNI_CINT_LEN_OMNI))                                                // | || [B.2] ST_EQ32   ||
      || (st.bytes_fed != (uint32_t)OMNI_CINT_LEN_OMNI)) {                                                           // | || [B.2] ST_LEN    ||
    return false;                                                                                                    // | || [B.2] ST_ERR    ||
  }                                                                                                                  // | || [B.2] EST       ||
  if ((omni_fnv_state_init(&st) != OMNI_FNV_PROCEED)                                                                 // | || [B.2] S3_I      ||
      || (omni_fnv_state_update(                                                                                     // | || [B.2] S3_OA     ||
              &st, dummy, OMNI_CINT_SPAN_OVF_65, OMNI_CINT_SPAN_CAP_64) != OMNI_FNV_ROLLBACK)                        // | || [B.2] S3_OB     ||
      || (omni_fnv_state_update(                                                                                     // | || [B.2] S3_U1A    ||
              &st, k_foo, OMNI_CINT_LEN_FOO_P1, OMNI_CINT_SPAN_CAP_64) != OMNI_FNV_PROCEED)                          // | || [B.2] S3_U1B    ||
      || (omni_fnv_state_update(                                                                                     // | || [B.2] S3_U2A    ||
              &st, k_foo + OMNI_CINT_LEN_FOO_P1, OMNI_CINT_LEN_FOO_P1, OMNI_CINT_SPAN_CAP_64)                        // | || [B.2] S3_U2B    ||
          != OMNI_FNV_PROCEED)                                                                                       // | || [B.2] S3_U2C    ||
      || (omni_fnv1a32_checked(                                                                                      // | || [B.2] S3_C32A   ||
              k_foo, OMNI_CINT_LEN_FOOBAR, OMNI_CINT_SPAN_CAP_64, &h32) != OMNI_FNV_PROCEED)                         // | || [B.2] S3_C32B   ||
      || (omni_fnv1a64_checked(                                                                                      // | || [B.2] S3_C64A   ||
              k_foo, OMNI_CINT_LEN_FOOBAR, OMNI_CINT_SPAN_CAP_64, &h64) != OMNI_FNV_PROCEED)                         // | || [B.2] S3_C64B   ||
      || (omni_fnv1a64_checked(                                                                                      // | || [B.2] S3_OV1    ||
              dummy, OMNI_CINT_SPAN_OVF_65, OMNI_CINT_SPAN_CAP_64, &h64) != OMNI_FNV_ROLLBACK)) {                    // | || [B.2] S3_OV2    ||
    return false;                                                                                                    // | || [B.2] S3_ERR    ||
  }                                                                                                                  // | || [B.2] ES3       ||
  if ((st.hash32 != OMNI_FNV_VEC32_FOOBAR) || (h32 != OMNI_FNV_VEC32_FOOBAR)                                         // | || [B.2] CHK32     ||
      || (h64 != OMNI_FNV_VEC64_FOOBAR) || (omni_fnv_fold64_to_32(h64) == 0U)                                        // | || [B.2] CHK64     ||
      || (omni_fnv_fold32_to_16(h32) == 0U)) {                                                                       // | || [B.2] CHKF      ||
    return false;                                                                                                    // | || [B.2] CHK_ERR   ||
  }                                                                                                                  // | || [B.2] ECHK      ||
  void_c.mode_mask = OMNI_FNV_POISON_NO_NULL_LOCK;                                                                   // | || [B.2] NLK_OFF   ||
  out_c.interface_rev = OMNI_CINT_LEAF_CANARY_REV;                                                                   // | || [B.2] CNY_C     ||
  if ((omni_fnv_execute_from(&full, OMNI_FNV_SRC_DATA, &out_c, &out_s, &card) != OMNI_FNV_PROCEED)                   // | || [B.2] EX_OK     ||
      || (card.baton_mask != (uint8_t)OMNI_FNV_CUMULATIVE_MASK)                                                      // | || [B.2] EX_BTN    ||
      || (omni_fnv_execute_from(                                                                                     // | || [B.2] EX_CD1    ||
              &full, OMNI_FNV_SRC_CONFIG_DATA, &out_c, &out_s, &card) != OMNI_FNV_AWAIT)) {                          // | || [B.2] EX_CD2    ||
    return false;                                                                                                    // | || [B.2] EX_ERR    ||
  }                                                                                                                  // | || [B.2] EEX       ||
  out_c.interface_rev = OMNI_CINT_LEAF_CANARY_REV;                                                                   // | || [B.2] CNY_C2    ||
  out_s = OMNI_FNV_SRC_DATA;                                                                                         // | || [B.2] CNY_S2    ||
  if ((omni_fnv_execute(&void_c, &out_c, &out_s, &card) != OMNI_FNV_HALT)                                            // | || [B.2] HLT_1     ||
      || (omni_fnv_execute(                                                                                          // | || [B.2] HLT_NL1   ||
              &void_c, (omnicode_fnv_cfg_t *)OMNI_NULL, &out_s, &card) != OMNI_FNV_HALT)                             // | || [B.2] HLT_NL2   ||
      || (out_c.interface_rev != OMNI_CINT_LEAF_CANARY_REV) || (out_s != OMNI_FNV_SRC_DATA)) {                       // | || [B.2] CNY_CK    ||
    return false;                                                                                                    // | || [B.2] HLT_ERR   ||
  }                                                                                                                  // | || [B.2] EHLT      ||
  {                                                                                                                  // | || [B.2] TRL_OPN   ||
    uint8_t t32[OMNI_CINT_FNV_T32_LEN];                                                                              // | || [B.2] T32_B     ||
    uint8_t t64[OMNI_CINT_FNV_T64_LEN];                                                                              // | || [B.2] T64_B     ||
    const volatile int f_bad = OMNI_CINT_BAD_SRC_RAW;                                                                // | || [B.2] F_BAD     ||
    for (i = 0U; i < OMNI_CINT_FNV_T32_LEN; ++i) { t32[i] = (uint8_t)i; }                                            // | || [B.2] T32_IN    ||
    for (i = 0U; i < OMNI_CINT_FNV_T64_LEN; ++i) { t64[i] = (uint8_t)i; }                                            // | || [B.2] T64_IN    ||
    if ((omni_fnv1a32_seal_trailing(t32, sizeof(t32)) != OMNI_FNV_PROCEED)                                           // | || [B.2] T32_S     ||
        || (omni_fnv1a32_verify_trailing(t32, sizeof(t32)) != OMNI_FNV_PROCEED)                                      // | || [B.2] T32_V     ||
        || (omni_fnv1a64_seal_trailing(t64, sizeof(t64)) != OMNI_FNV_PROCEED)                                        // | || [B.2] T64_S     ||
        || (omni_fnv1a64_verify_trailing(t64, sizeof(t64)) != OMNI_FNV_PROCEED)                                      // | || [B.2] T64_V     ||
        || (omni_fnv_execute_from(&full, OMNI_FNV_SRC_CONFIG, &out_c, &out_s, &card)                                 // | || [B.2] F_CFG     ||
            != OMNI_FNV_AWAIT)                                                                                       // | || [B.2] F_CFGB    ||
        || (out_s != OMNI_FNV_SRC_CONFIG)                                                                            // | || [B.2] F_CFGS    ||
        || (omni_fnv_execute_from(                                                                                   // | || [B.2] F_FLB1    ||
                (const omnicode_fnv_cfg_t *)OMNI_NULL, OMNI_FNV_SRC_FALLBACK, &out_c, &out_s, &card)                 // | || [B.2] F_FLB2    ||
            != OMNI_FNV_AWAIT)                                                                                       // | || [B.2] F_FLB3    ||
        || (omni_fnv_execute_from(                                                                                   // | || [B.2] F_BD1     ||
                &full, (omnicode_fnv_source_t)f_bad, &out_c, &out_s, &card) != OMNI_FNV_ROLLBACK)) {                 // | || [B.2] F_BD2     ||
      return false;                                                                                                  // | || [B.2] TRL_E1    ||
    }                                                                                                                // | || [B.2] ETRL1     ||
    t32[0] ^= 1U;                                                                                                    // | || [B.2] T32_F     ||
    t64[0] ^= 1U;                                                                                                    // | || [B.2] T64_F     ||
    if ((omni_fnv1a32_verify_trailing(t32, sizeof(t32)) != OMNI_FNV_ROLLBACK)                                        // | || [B.2] T32_FV    ||
        || (omni_fnv1a64_verify_trailing(t64, sizeof(t64)) != OMNI_FNV_ROLLBACK)) {                                  // | || [B.2] T64_FV    ||
      return false;                                                                                                  // | || [B.2] TRL_E2    ||
    }                                                                                                                // | || [B.2] ETRL2     ||
  }                                                                                                                  // | || [B.2] TRL_CLS   ||
  return true;                                                                                                     // ==| || [B.2] S2_OK     ||
}                                                                                                                    // | || [B.2] END_S2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Suite 3 - Leaf 1 IEEE/Castagnoli CRC-32/32C & Non-Mutating UEFI Header | Z=0 CRC ]------------+ || [B.3] CRC_SUITE ||
// || | DOC: WHAT - Verifies IEEE 0xCBF43926 & Castagnoli 0xE3069283, chunked streaming, UEFI check & Leaf 1 cards.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms 64B nibble LUT parity & proves UEFI zeroed-field check never mutates caller ROM buffers.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks "123456789" in 1 & 3 chunks, builds 24B "IBI SYST" header, flips 1 bit & probes Leaf 1 gate. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Leaf 1 IEEE/Castagnoli CRC, Non-Mutating UEFI Header & Policy Gate ]------------------------------- | || [B.3.1] CRC_CHK ||
/** @brief Suite 3: verify Leaf 1 IEEE/Castagnoli CRC, streaming, UEFI check & Flight Cards. */                      // | || [B.3] DOC_S3    ||
OMNI_NODISCARD static inline bool c_int_test_leaf1_crc_(void) OMNI_NOEXCEPT {                                        // | || [B.3] FN_S3     ||
  static const char k_v[] = OMNI_CINT_CRC_STR;                                                                       // | || [B.3] K_V       ||
  static const char k_sig[] = OMNI_CINT_UEFI_SIG_STR;                                                                // | || [B.3] K_SIG     ||
  const omnicode_crc_cfg_t full = OMNI_CRC_DEFAULT_CFG;                                                              // | || [B.3] FULL      ||
  omnicode_crc_cfg_t void_c = OMNI_CRC_DEFAULT_CFG;                                                                  // | || [B.3] VOID      ||
  omnicode_crc_cfg_t out_c = OMNI_CRC_DEFAULT_CFG;                                                                   // | || [B.3] OUT_C     ||
  omnicode_crc_source_t out_s = OMNI_CRC_SRC_DATA;                                                                   // | || [B.3] OUT_S     ||
  omnicode_crc_flight_card_t card;                                                                                   // | || [B.3] CARD      ||
  omnicode_crc_state_t st;                                                                                           // | || [B.3] ST        ||
  uint8_t uefi[OMNI_CINT_UEFI_BYTES];                                                                                // | || [B.3] UEFI      ||
  uint8_t snap[OMNI_CINT_UEFI_BYTES];                                                                                // | || [B.3] SNAP      ||
  uint32_t c_ie = 0U;                                                                                                // | || [B.3] C_IE      ||
  uint32_t c_cs = 0U;                                                                                                // | || [B.3] C_CS      ||
  uint32_t u_crc = 0U;                                                                                               // | || [B.3] U_CRC     ||
  size_t i = 0U;                                                                                                     // | || [B.3] I         ||
  c_ie = omni_crc32_ieee_update(0U, k_v, OMNI_CINT_CRC_CHUNK);                                                       // | || [B.3] IE_1      ||
  c_ie = omni_crc32_ieee_update(c_ie, k_v + OMNI_CINT_CRC_CHUNK, OMNI_CINT_CRC_CHUNK);                               // | || [B.3] IE_2      ||
  c_ie = omni_crc32_ieee_update(                                                                                     // | || [B.3] IE_3A     ||
      c_ie, k_v + OMNI_CINT_CRC_CHUNK + OMNI_CINT_CRC_CHUNK, OMNI_CINT_CRC_CHUNK);                                   // | || [B.3] IE_3B     ||
  c_cs = omni_crc32c_update(0U, k_v, OMNI_CINT_CRC_CHUNK);                                                           // | || [B.3] CS_1      ||
  c_cs = omni_crc32c_update(c_cs, k_v + OMNI_CINT_CRC_CHUNK, OMNI_CINT_CRC_CHUNK);                                   // | || [B.3] CS_2      ||
  c_cs = omni_crc32c_update(                                                                                         // | || [B.3] CS_3A     ||
      c_cs, k_v + OMNI_CINT_CRC_CHUNK + OMNI_CINT_CRC_CHUNK, OMNI_CINT_CRC_CHUNK);                                   // | || [B.3] CS_3B     ||
  if ((omni_crc32_ieee(k_v, OMNI_CINT_CRC_LEN) != OMNI_CRC32_IEEE_CHECK_123456789)                                   // | || [B.3] V_IE      ||
      || (c_ie != OMNI_CRC32_IEEE_CHECK_123456789)                                                                   // | || [B.3] V_IES     ||
      || (omni_crc32c(k_v, OMNI_CINT_CRC_LEN) != OMNI_CRC32C_CAST_CHECK_123456789)                                   // | || [B.3] V_CS      ||
      || (c_cs != OMNI_CRC32C_CAST_CHECK_123456789)) {                                                               // | || [B.3] V_CSS     ||
    return false;                                                                                                    // | || [B.3] V_ERR     ||
  }                                                                                                                  // | || [B.3] EV        ||
  if ((omni_crc_state_init(&st, OMNI_CRC_VAR_CASTAGNOLI) != OMNI_CRC_PROCEED)                                        // | || [B.3] ST_I      ||
      || (omni_crc_state_update(                                                                                     // | || [B.3] ST_UA     ||
              &st, k_v, OMNI_CINT_CRC_LEN, OMNI_CINT_SPAN_CAP_128) != OMNI_CRC_PROCEED)                              // | || [B.3] ST_UB     ||
      || (omni_crc_state_finalize(&st, &c_cs) != OMNI_CRC_PROCEED)                                                   // | || [B.3] ST_F      ||
      || (c_cs != OMNI_CRC32C_CAST_CHECK_123456789)                                                                  // | || [B.3] ST_EQ     ||
      || (omni_crc_state_finalize(&st, &c_cs) != OMNI_CRC_ROLLBACK)) {                                               // | || [B.3] ST_DF     ||
    return false;                                                                                                    // | || [B.3] ST_ERR    ||
  }                                                                                                                  // | || [B.3] EST       ||
  for (i = 0U; i < OMNI_CINT_UEFI_BYTES; ++i) { uefi[i] = 0U; }                                                      // | || [B.3] U_CLR     ||
  for (i = 0U; i < OMNI_CINT_UEFI_SIG_LEN; ++i) { uefi[i] = (uint8_t)k_sig[i]; }                                     // | || [B.3] U_SIG     ||
  uefi[OMNI_CINT_UEFI_REV_OFF] = OMNI_CINT_UEFI_REV_B0;                                                              // | || [B.3] U_R0      ||
  uefi[OMNI_CINT_UEFI_O9] = OMNI_CINT_UEFI_REV_B1;                                                                   // | || [B.3] U_R1      ||
  uefi[OMNI_CINT_UEFI_SZ_OFF] = OMNI_CINT_UEFI_SZ_B0;                                                                // | || [B.3] U_S0      ||
  if (omni_crc32_zeroed_field(                                                                                       // | || [B.3] U_ZF1     ||
          uefi, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF, &u_crc) != OMNI_CRC_PROCEED) {                         // | || [B.3] U_ZF2     ||
    return false;                                                                                                    // | || [B.3] U_ZERR    ||
  }                                                                                                                  // | || [B.3] EU_ZFC    ||
  uefi[OMNI_CINT_UEFI_CRC_OFF] = (uint8_t)(u_crc & OMNI_CINT_BYTE_MASK);                                             // | || [B.3] U_B0      ||
  uefi[OMNI_CINT_UEFI_O17] = (uint8_t)((u_crc >> OMNI_CINT_U32_SHIFT8) & OMNI_CINT_BYTE_MASK);                       // | || [B.3] U_B1      ||
  uefi[OMNI_CINT_UEFI_O18] = (uint8_t)((u_crc >> OMNI_CINT_U32_SHIFT16) & OMNI_CINT_BYTE_MASK);                      // | || [B.3] U_B2      ||
  uefi[OMNI_CINT_UEFI_O19] = (uint8_t)((u_crc >> OMNI_CINT_U32_SHIFT24) & OMNI_CINT_BYTE_MASK);                      // | || [B.3] U_B3      ||
  for (i = 0U; i < OMNI_CINT_UEFI_BYTES; ++i) { snap[i] = uefi[i]; }                                                 // | || [B.3] U_SNP     ||
  if ((omni_crc32_verify_uefi_header(                                                                                // | || [B.3] U_OK1     ||
           uefi, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF) != OMNI_CRC_PROCEED)                                  // | || [B.3] U_OK2     ||
      || !omni_ct_memeq(uefi, snap, OMNI_CINT_UEFI_BYTES)                                                            // | || [B.3] U_NOMUT   ||
      || (omni_crc32_verify_uefi_header(                                                                             // | || [B.3] U_OOB1    ||
              uefi, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_OOB_OFF) != OMNI_CRC_ROLLBACK)) {                           // | || [B.3] U_OOB2    ||
    return false;                                                                                                    // | || [B.3] U_ERR     ||
  }                                                                                                                  // | || [B.3] EU_OK     ||
  uefi[OMNI_CINT_UEFI_FLIP_IDX] ^= 1U;                                                                               // | || [B.3] U_FLIP    ||
  if (omni_crc32_verify_uefi_header(                                                                                 // | || [B.3] U_BAD1    ||
          uefi, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF) != OMNI_CRC_ROLLBACK) {                                // | || [B.3] U_BAD2    ||
    return false;                                                                                                    // | || [B.3] U_BERR    ||
  }                                                                                                                  // | || [B.3] EU_BAD    ||
  void_c.mode_mask = OMNI_CRC_POISON_NO_NULL_LOCK;                                                                   // | || [B.3] NLK_OFF   ||
  if ((omni_crc_execute_from(&full, OMNI_CRC_SRC_DATA, &out_c, &out_s, &card) != OMNI_CRC_PROCEED)                   // | || [B.3] EX_OK     ||
      || (card.baton_mask != (uint8_t)OMNI_CRC_CUMULATIVE_MASK)                                                      // | || [B.3] EX_BTN    ||
      || (omni_crc_execute_from(                                                                                     // | || [B.3] EX_CF1    ||
              &full, OMNI_CRC_SRC_CONFIG, &out_c, &out_s, &card) != OMNI_CRC_AWAIT)) {                               // | || [B.3] EX_CF2    ||
    return false;                                                                                                    // | || [B.3] EX_ERR    ||
  }                                                                                                                  // | || [B.3] EEX       ||
  out_c.interface_rev = OMNI_CINT_LEAF_CANARY_REV;                                                                   // | || [B.3] CNY_C     ||
  out_s = OMNI_CRC_SRC_DATA;                                                                                         // | || [B.3] CNY_S     ||
  if ((omni_crc_execute(&void_c, &out_c, &out_s, &card) != OMNI_CRC_HALT)                                            // | || [B.3] HLT_1     ||
      || (omni_crc_execute(                                                                                          // | || [B.3] HLT_NL1   ||
              &void_c, (omnicode_crc_cfg_t *)OMNI_NULL, &out_s, &card) != OMNI_CRC_HALT)                             // | || [B.3] HLT_NL2   ||
      || (out_c.interface_rev != OMNI_CINT_LEAF_CANARY_REV) || (out_s != OMNI_CRC_SRC_DATA)) {                       // | || [B.3] CNY_CK    ||
    return false;                                                                                                    // | || [B.3] HLT_ERR   ||
  }                                                                                                                  // | || [B.3] EHLT      ||
  {                                                                                                                  // | || [B.3] C32C_OPN  ||
    uint32_t c_zf = 0U;                                                                                              // | || [B.3] CZF_V     ||
    uint32_t c_hp = 0U;                                                                                              // | || [B.3] CHP_V     ||
    const volatile int c_bad = OMNI_CINT_BAD_SRC_RAW;                                                                // | || [B.3] C_BAD     ||
    if ((omni_crc32c_zeroed_field(snap, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF, &c_zf)                         // | || [B.3] CZF_1     ||
         != OMNI_CRC_PROCEED)                                                                                        // | || [B.3] CZF_2     ||
        || (omni_crc32c_verify_zeroed_field(                                                                         // | || [B.3] CZV_1     ||
                snap, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF, c_zf) != OMNI_CRC_PROCEED)                       // | || [B.3] CZV_2     ||
        || (omni_crc32c_verify_zeroed_field(                                                                         // | || [B.3] CZV_3     ||
                snap, OMNI_CINT_UEFI_BYTES, OMNI_CINT_UEFI_CRC_OFF, c_zf ^ 1U) != OMNI_CRC_ROLLBACK)                 // | || [B.3] CZV_4     ||
        || (omni_crc32c_header_and_payload(                                                                          // | || [B.3] CHP_1     ||
                k_v, OMNI_CINT_CRC_HP_P1, k_v + OMNI_CINT_CRC_HP_P1, OMNI_CINT_CRC_HP_P2, &c_hp)                     // | || [B.3] CHP_2     ||
            != OMNI_CRC_PROCEED)                                                                                     // | || [B.3] CHP_3     ||
        || (c_hp != OMNI_CRC32C_CAST_CHECK_123456789)                                                                // | || [B.3] CHP_4     ||
        || (omni_crc_execute_from(&full, OMNI_CRC_SRC_CONFIG_DATA, &out_c, &out_s, &card)                            // | || [B.3] C_CD      ||
            != OMNI_CRC_AWAIT)                                                                                       // | || [B.3] C_CDB     ||
        || (out_s != OMNI_CRC_SRC_CONFIG_DATA)                                                                       // | || [B.3] C_CDS     ||
        || (omni_crc_execute_from(                                                                                   // | || [B.3] C_FLB1    ||
                (const omnicode_crc_cfg_t *)OMNI_NULL, OMNI_CRC_SRC_FALLBACK, &out_c, &out_s, &card)                 // | || [B.3] C_FLB2    ||
            != OMNI_CRC_AWAIT)                                                                                       // | || [B.3] C_FLB3    ||
        || (omni_crc_execute_from(                                                                                   // | || [B.3] C_BD1     ||
                &full, (omnicode_crc_source_t)c_bad, &out_c, &out_s, &card) != OMNI_CRC_ROLLBACK)) {                 // | || [B.3] C_BD2     ||
      return false;                                                                                                  // | || [B.3] C32C_ERR  ||
    }                                                                                                                // | || [B.3] EC32C     ||
  }                                                                                                                  // | || [B.3] C32C_CLS  ||
  return true;                                                                                                     // ==| || [B.3] S3_OK     ||
}                                                                                                                    // | || [B.3] END_S3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Suite 4 - Leaf 2 FIPS SHA-256, CT Compare & 88B OMNI-SEAL-V2 Bridge | Z=0 SEAL ]--------------+ || [B.4] SEAL_SUIT ||
// || | DOC: WHAT - Verifies SHA-256 0/3/56/64/128B vectors, 1B streaming, CT bit-flips & 88B/48B Seal V2 bridge.       | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees cryptographic parity, timing-safe bit checks, V2 CRC guard & fail-closed zero rejection. | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Runs NIST vectors, 1B-streamed 128B parity, O/C Seal V2 round-trips & Leaf 2 Flight Card checks.    | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Leaf 2 FIPS SHA-256, CT Bit-Flips, 88B Seal V2 & Policy Gate ]------------------------------------- | || [B.4.1] SEL_CHK ||
/** @brief Suite 4: verify Leaf 2 FIPS SHA-256, CT bit-flips, 88B Seal V2 & Flight Cards. */                         // | || [B.4] DOC_S4    ||
OMNI_NODISCARD static inline bool c_int_test_leaf2_seal_(void) OMNI_NOEXCEPT {                                       // | || [B.4] FN_S4     ||
  static const char k_v2_o[] = OMNI_CINT_V2_OPEN;                                                                    // | || [B.4] V2_O      ||
  static const char k_v2_c[] = OMNI_CINT_V2_CLOS;                                                                    // | || [B.4] V2_C      ||
  static const char k_v2_z[] = OMNI_CINT_V2_ZERO;                                                                    // | || [B.4] V2_Z      ||
  static const char k_v2_u[] = OMNI_CINT_V2_UPPR;                                                                    // | || [B.4] V2_U      ||
  const omnicode_seal_cfg_t full = OMNI_SEAL_DEFAULT_CFG;                                                            // | || [B.4] FULL      ||
  omnicode_seal_cfg_t void_c = OMNI_SEAL_DEFAULT_CFG;                                                                // | || [B.4] VOID      ||
  omnicode_seal_cfg_t out_c = OMNI_SEAL_DEFAULT_CFG;                                                                 // | || [B.4] OUT_C     ||
  omnicode_seal_source_t out_s = OMNI_SEAL_SRC_DATA;                                                                 // | || [B.4] OUT_S     ||
  omnicode_seal_flight_card_t card;                                                                                  // | || [B.4] CARD      ||
  omnicode_sha256_ctx_t ctx;                                                                                         // | || [B.4] CTX       ||
  omnicode_sha256_digest_t d64, exp64, d128_a, d128_b, flp;                                                          // | || [B.4] DIGS      ||
  omnicode_seal_v2_pod_t pod_o, pod_c, pod_cny;                                                                      // | || [B.4] PODS      ||
  uint8_t buf64[OMNI_CINT_SHA_LEN_64];                                                                               // | || [B.4] B64       ||
  uint8_t buf128[OMNI_CINT_SHA_LEN_128];                                                                             // | || [B.4] B128      ||
  char hex64[OMNI_SHA256_HEX_BYTES];                                                                                 // | || [B.4] H64       ||
  char asc88[OMNI_SEAL_V2_ASCII_BYTES];                                                                              // | || [B.4] A88       ||
  size_t i = 0U;                                                                                                     // | || [B.4] I         ||
  for (i = 0U; i < OMNI_CINT_SHA_LEN_64; ++i) { buf64[i] = (uint8_t)'a'; }                                           // | || [B.4] FIL_64    ||
  for (i = 0U; i < OMNI_CINT_SHA_LEN_128; ++i) {                                                                     // | || [B.4] FIL_128   ||
    buf128[i] = (uint8_t)((unsigned int)OMNI_CINT_PAT_BASE + (unsigned int)(i % OMNI_CINT_PAT_MOD));                 // | || [B.4] PAT_128   ||
  }                                                                                                                  // | || [B.4] EFIL      ||
  if ((omni_sha256_bytes(buf64, OMNI_CINT_SHA_LEN_64, &d64) != OMNI_SEAL_PROCEED)                                    // | || [B.4] S64_RUN   ||
      || (omni_sha256_from_hex64(                                                                                    // | || [B.4] S64_EX1   ||
              OMNI_CINT_SHA_64A_HEX, OMNI_SHA256_HEX_BYTES, &exp64) != OMNI_SEAL_PROCEED)                            // | || [B.4] S64_EX2   ||
      || !omni_sha256_ct_equal(&d64, &exp64)                                                                         // | || [B.4] S64_EQ    ||
      || (omni_sha256_to_hex64(&d64, hex64, sizeof(hex64)) != OMNI_SEAL_PROCEED)                                     // | || [B.4] S64_HEX   ||
      || !omni_ct_memeq(hex64, OMNI_CINT_SHA_64A_HEX, OMNI_SHA256_HEX_BYTES)                                         // | || [B.4] S64_HEQ   ||
      || (omni_sha256_from_hex64(                                                                                    // | || [B.4] S64_UP1   ||
              OMNI_CINT_SHA_BAD_HEX, OMNI_SHA256_HEX_BYTES, &exp64) != OMNI_SEAL_ROLLBACK)) {                        // | || [B.4] S64_UP2   ||
    return false;                                                                                                    // | || [B.4] S64_ERR   ||
  }                                                                                                                  // | || [B.4] ES64      ||
  if ((omni_sha256_bytes(buf128, OMNI_CINT_SHA_LEN_128, &d128_a) != OMNI_SEAL_PROCEED)                               // | || [B.4] S128_A    ||
      || (omni_sha256_init(&ctx) != OMNI_SEAL_PROCEED)) {                                                            // | || [B.4] S128_I    ||
    return false;                                                                                                    // | || [B.4] S128_ER   ||
  }                                                                                                                  // | || [B.4] ES128     ||
  for (i = 0U; i < OMNI_CINT_SHA_LEN_128; ++i) {                                                                     // | || [B.4] LP_1B     ||
    if (omni_sha256_update(&ctx, buf128 + i, 1U) != OMNI_SEAL_PROCEED) { return false; }                             // | || [B.4] UP_1B     ||
  }                                                                                                                  // | || [B.4] ELP_1B    ||
  if ((omni_sha256_finalize(&ctx, &d128_b) != OMNI_SEAL_PROCEED)                                                     // | || [B.4] FIN_1B    ||
      || !omni_sha256_ct_equal(&d128_a, &d128_b)                                                                     // | || [B.4] EQ_1B     ||
      || (omni_sha256_update(&ctx, buf128, 1U) != OMNI_SEAL_ROLLBACK)                                                // | || [B.4] FIN_RU    ||
      || (omni_sha256_finalize(&ctx, &d128_b) != OMNI_SEAL_ROLLBACK)) {                                              // | || [B.4] FIN_DF    ||
    return false;                                                                                                    // | || [B.4] STR_ERR   ||
  }                                                                                                                  // | || [B.4] ESTR      ||
  flp = d128_a;                                                                                                      // | || [B.4] FLP_0A    ||
  flp.bytes[0] ^= 1U;                                                                                                // | || [B.4] FLP_0B    ||
  if (omni_sha256_ct_equal(&d128_a, &flp)) { return false; }                                                         // | || [B.4] FLP_0C    ||
  flp = d128_a;                                                                                                      // | || [B.4] FLP_MA    ||
  flp.bytes[OMNI_CINT_CT_MID_IDX] ^= 1U;                                                                             // | || [B.4] FLP_MB    ||
  if (omni_sha256_ct_equal(&d128_a, &flp)) { return false; }                                                         // | || [B.4] FLP_MC    ||
  flp = d128_a;                                                                                                      // | || [B.4] FLP_EA    ||
  flp.bytes[OMNI_CINT_CT_END_IDX] ^= 1U;                                                                             // | || [B.4] FLP_EB    ||
  if (omni_sha256_ct_equal(&d128_a, &flp)) { return false; }                                                         // | || [B.4] FLP_EC    ||
  pod_cny.magic = OMNI_CINT_V2_CANARY_MAG;                                                                           // | || [B.4] V2_CNYS   ||
  if ((omni_seal_v2_parse(k_v2_o, OMNI_SEAL_V2_ASCII_BYTES, &pod_o) != OMNI_SEAL_PROCEED)                            // | || [B.4] V2_PO     ||
      || (pod_o.polarity != (uint8_t)OMNI_SEAL_V2_POL_OPEN)                                                          // | || [B.4] V2_PO_P   ||
      || (omni_seal_v2_format(&pod_o, asc88, sizeof(asc88)) != OMNI_SEAL_PROCEED)                                    // | || [B.4] V2_FO     ||
      || !omni_ct_memeq(asc88, k_v2_o, OMNI_SEAL_V2_ASCII_BYTES)                                                     // | || [B.4] V2_EO     ||
      || (omni_seal_v2_parse(k_v2_c, OMNI_SEAL_V2_ASCII_BYTES, &pod_c) != OMNI_SEAL_PROCEED)                         // | || [B.4] V2_PC     ||
      || (pod_c.polarity != (uint8_t)OMNI_SEAL_V2_POL_CLOSE)                                                         // | || [B.4] V2_PC_P   ||
      || (omni_seal_v2_format(&pod_c, asc88, sizeof(asc88)) != OMNI_SEAL_PROCEED)                                    // | || [B.4] V2_FC     ||
      || !omni_ct_memeq(asc88, k_v2_c, OMNI_SEAL_V2_ASCII_BYTES)                                                     // | || [B.4] V2_EC     ||
      || omni_seal_v2_ct_equal(&pod_o, &pod_c)                                                                       // | || [B.4] V2_NEQ    ||
      || (omni_seal_v2_parse(k_v2_o, OMNI_CINT_V2_SHORT, &pod_cny) != OMNI_SEAL_ROLLBACK)                            // | || [B.4] V2_SHRT   ||
      || (omni_seal_v2_parse(k_v2_o, OMNI_CINT_V2_LONG, &pod_cny) != OMNI_SEAL_ROLLBACK)                             // | || [B.4] V2_LONG   ||
      || (omni_seal_v2_parse(k_v2_u, OMNI_SEAL_V2_ASCII_BYTES, &pod_cny) != OMNI_SEAL_ROLLBACK)                      // | || [B.4] V2_UPP    ||
      || (omni_seal_v2_parse(k_v2_z, OMNI_SEAL_V2_ASCII_BYTES, &pod_cny) != OMNI_SEAL_HALT)                          // | || [B.4] V2_ZRO    ||
      || (pod_cny.magic != OMNI_CINT_V2_CANARY_MAG)) {                                                               // | || [B.4] V2_CNYC   ||
    return false;                                                                                                    // | || [B.4] V2_ERR    ||
  }                                                                                                                  // | || [B.4] EV2       ||
  pod_c.witness[0] ^= 1U;                                                                                            // | || [B.4] V2_TMP    ||
  if (omni_seal_v2_verify_pod(&pod_c, true) != OMNI_SEAL_ROLLBACK) { return false; }                                 // | || [B.4] V2_TCK    ||
  void_c.mode_mask = OMNI_SEAL_POISON_NO_NULL_LOCK;                                                                  // | || [B.4] NLK_OFF   ||
  if ((omni_seal_execute_from(                                                                                       // | || [B.4] EX_OK1    ||
           &full, OMNI_SEAL_SRC_DATA, &out_c, &out_s, &card) != OMNI_SEAL_PROCEED)                                   // | || [B.4] EX_OK2    ||
      || (card.baton_mask != (uint8_t)OMNI_SEAL_CUMULATIVE_MASK)                                                     // | || [B.4] EX_BTN    ||
      || (omni_seal_execute_from(                                                                                    // | || [B.4] EX_CD1    ||
              &full, OMNI_SEAL_SRC_CONFIG_DATA, &out_c, &out_s, &card) != OMNI_SEAL_AWAIT)) {                        // | || [B.4] EX_CD2    ||
    return false;                                                                                                    // | || [B.4] EX_ERR    ||
  }                                                                                                                  // | || [B.4] EEX       ||
  out_c.interface_rev = OMNI_CINT_LEAF_CANARY_REV;                                                                   // | || [B.4] CNY_C     ||
  out_s = OMNI_SEAL_SRC_DATA;                                                                                        // | || [B.4] CNY_S     ||
  if ((omni_seal_execute(&void_c, &out_c, &out_s, &card) != OMNI_SEAL_HALT)                                          // | || [B.4] HLT_1     ||
      || (omni_seal_execute(                                                                                         // | || [B.4] HLT_NL1   ||
              &void_c, (omnicode_seal_cfg_t *)OMNI_NULL, &out_s, &card) != OMNI_SEAL_HALT)                           // | || [B.4] HLT_NL2   ||
      || (out_c.interface_rev != OMNI_CINT_LEAF_CANARY_REV) || (out_s != OMNI_SEAL_SRC_DATA)) {                      // | || [B.4] CNY_CK    ||
    return false;                                                                                                    // | || [B.4] HLT_ERR   ||
  }                                                                                                                  // | || [B.4] EHLT      ||
  {                                                                                                                  // | || [B.4] EXT_OPN   ||
    omnicode_sha256_digest_t d0, e0, d3, e3, d56, e56, hm_d, hm_e;                                                   // | || [B.4] E_DIGS    ||
    omnicode_sha256_ctx_t sctx;                                                                                      // | || [B.4] E_CTX     ||
    omnicode_seal_cfg_t allow_z = OMNI_SEAL_DEFAULT_CFG;                                                             // | || [B.4] E_ALZ     ||
    omnicode_seal_v2_pod_t z_pod;                                                                                    // | || [B.4] E_ZPD     ||
    uint8_t t96[OMNI_CINT_HMAC_T96_LEN];                                                                             // | || [B.4] E_T96     ||
    const volatile int s_bad = OMNI_CINT_BAD_SRC_RAW;                                                                // | || [B.4] E_SBD     ||
    allow_z.reject_zero_digest = (uint8_t)OMNI_SEAL_FLAG_OFF;                                                        // | || [B.4] E_ZOFF    ||
    if ((omni_sha256_bytes("", OMNI_CINT_SHA_LEN_0, &d0) != OMNI_SEAL_PROCEED)                                       // | || [B.4] V0_RUN    ||
        || (omni_sha256_from_hex64(OMNI_SHA256_VEC_EMPTY, OMNI_SHA256_HEX_BYTES, &e0)                                // | || [B.4] V0_EXP    ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] V0_EXPB   ||
        || !omni_sha256_ct_equal(&d0, &e0)                                                                           // | || [B.4] V0_EQ     ||
        || (omni_sha256_bytes(OMNI_CINT_SHA_STR_ABC, OMNI_CINT_SHA_LEN_ABC, &d3)                                     // | || [B.4] V3_RUN    ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] V3_RUNB   ||
        || (omni_sha256_from_hex64(OMNI_SHA256_VEC_ABC, OMNI_SHA256_HEX_BYTES, &e3)                                  // | || [B.4] V3_EXP    ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] V3_EXPB   ||
        || !omni_sha256_ct_equal(&d3, &e3)                                                                           // | || [B.4] V3_EQ     ||
        || (omni_sha256_bytes(OMNI_SHA256_MSG_56B, OMNI_CINT_SHA_LEN_56, &d56) != OMNI_SEAL_PROCEED)                 // | || [B.4] V56_RUN   ||
        || (omni_sha256_from_hex64(OMNI_SHA256_VEC_56B, OMNI_SHA256_HEX_BYTES, &e56)                                 // | || [B.4] V56_EXP   ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] V56_EXPB  ||
        || !omni_sha256_ct_equal(&d56, &e56)) {                                                                      // | || [B.4] V56_EQ    ||
      return false;                                                                                                  // | || [B.4] E_V_ERR   ||
    }                                                                                                                // | || [B.4] EE_V      ||
    if ((omni_hmac_sha256(                                                                                           // | || [B.4] HM_1      ||
             OMNI_HMAC_SHA256_KEY_JEFE, OMNI_CINT_HMAC_KEY_LEN,                                                      // | || [B.4] HM_2      ||
             OMNI_HMAC_SHA256_MSG_JEFE, OMNI_CINT_HMAC_MSG_LEN, &hm_d) != OMNI_SEAL_PROCEED)                         // | || [B.4] HM_3      ||
        || (omni_sha256_from_hex64(OMNI_HMAC_SHA256_VEC_JEFE, OMNI_SHA256_HEX_BYTES, &hm_e)                          // | || [B.4] HM_4      ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] HM_5      ||
        || !omni_sha256_ct_equal(&hm_d, &hm_e)                                                                       // | || [B.4] HM_EQ     ||
        || (omni_hmac_sha256_trunc96(                                                                                // | || [B.4] H96_1     ||
                OMNI_HMAC_SHA256_KEY_JEFE, OMNI_CINT_HMAC_KEY_LEN,                                                   // | || [B.4] H96_2     ||
                OMNI_HMAC_SHA256_MSG_JEFE, OMNI_CINT_HMAC_MSG_LEN, t96, sizeof(t96))                                 // | || [B.4] H96_3     ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] H96_3B    ||
        || !omni_ct_memeq(t96, hm_d.bytes, OMNI_CINT_HMAC_T96_LEN)                                                   // | || [B.4] H96_EQ    ||
        || (omni_hmac_sha256_trunc96(                                                                                // | || [B.4] H96_S1    ||
                OMNI_HMAC_SHA256_KEY_JEFE, OMNI_CINT_HMAC_KEY_LEN,                                                   // | || [B.4] H96_S2    ||
                OMNI_HMAC_SHA256_MSG_JEFE, OMNI_CINT_HMAC_MSG_LEN, t96, OMNI_CINT_HMAC_SHORT_CAP)                    // | || [B.4] H96_S3    ||
            != OMNI_SEAL_ROLLBACK)) {                                                                                // | || [B.4] H96_S4    ||
      return false;                                                                                                  // | || [B.4] E_HM_ER   ||
    }                                                                                                                // | || [B.4] EE_HM     ||
    if ((omni_sha256_init(&sctx) != OMNI_SEAL_PROCEED)                                                               // | || [B.4] M_INI     ||
        || (sctx.magic != (uint16_t)OMNI_SHA256_CTX_MAGIC)                                                           // | || [B.4] M_CHK     ||
        || (omni_sha256_update(&sctx, OMNI_CINT_SHA_STR_ABC, OMNI_CINT_SHA_LEN_ABC)                                  // | || [B.4] M_UPD     ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] M_UPDB    ||
        || (omni_sha256_finalize(&sctx, &d3) != OMNI_SEAL_PROCEED)                                                   // | || [B.4] M_FIN     ||
        || (sctx.magic != 0U) || (sctx.finalized != 1U)                                                              // | || [B.4] M_SCR1    ||
        || !omni_ct_is_zero(sctx.block, sizeof(sctx.block))                                                          // | || [B.4] M_SCR2    ||
        || (omni_seal_v2_parse_with_cfg(k_v2_z, OMNI_SEAL_V2_ASCII_BYTES, &full, &z_pod)                             // | || [B.4] PWC_HL1   ||
            != OMNI_SEAL_HALT)                                                                                       // | || [B.4] PWC_HL2   ||
        || (omni_seal_v2_parse_with_cfg(k_v2_z, OMNI_SEAL_V2_ASCII_BYTES, &allow_z, &z_pod)                          // | || [B.4] PWC_OK1   ||
            != OMNI_SEAL_PROCEED)                                                                                    // | || [B.4] PWC_OK2   ||
        || (omni_seal_execute_from(&full, OMNI_SEAL_SRC_CONFIG, &out_c, &out_s, &card)                               // | || [B.4] S_CFG1    ||
            != OMNI_SEAL_AWAIT)                                                                                      // | || [B.4] S_CFG2    ||
        || (out_s != OMNI_SEAL_SRC_CONFIG)                                                                           // | || [B.4] S_CFGS    ||
        || (omni_seal_execute_from(                                                                                  // | || [B.4] S_FLB1    ||
                (const omnicode_seal_cfg_t *)OMNI_NULL, OMNI_SEAL_SRC_FALLBACK,                                      // | || [B.4] S_FLB2A   ||
                &out_c, &out_s, &card) != OMNI_SEAL_AWAIT)                                                           // | || [B.4] S_FLB3    ||
        || (omni_seal_execute_from(                                                                                  // | || [B.4] S_BD1     ||
                &full, (omnicode_seal_source_t)s_bad, &out_c, &out_s, &card)                                         // | || [B.4] S_BD2A    ||
            != OMNI_SEAL_ROLLBACK)) {                                                                                // | || [B.4] S_BD2B    ||
      return false;                                                                                                  // | || [B.4] E_P_ERR   ||
    }                                                                                                                // | || [B.4] EE_P      ||
  }                                                                                                                  // | || [B.4] EXT_CLS   ||
  return true;                                                                                                     // ==| || [B.4] S4_OK     ||
}                                                                                                                    // | || [B.4] END_S4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Exercises every Floor 2D integrity piece end-to-end -- staged climbs, fast hashes,     : || [B.5] HUMAN     ||
// ||   :   disk/UEFI CRCs, NIST SHA-256 digests, constant-time checks, and 88-char V2 scripture seals without heap.    : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure zero-literal Block 3 suites validating 0x00..0x07 DAG closure,     : || [B.5] ENGINE    ||
// ||   :   Leaves 0..2 + Hub Flight Cards, HALT-over-Null-Sink dominance, 1B SHA-256 streaming & 88B/48B Seal V2 PODs. : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | domain=tests | archetype=operational | subsystems=4 | no_leak=true             : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 2D Probe 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2D Probe 4x4 Bench (class=c_probe | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static ABI calipers over Leaves 0..2 + Hub PODs & Rev 5 + 1 tripwire.      | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Live driver self-audit executing all 4 Floor 2D suites (B.1..B.4).            | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Compile-time sealed tripwire & live 4-Signal Quad c_int_triad_gate().         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x07 -> fs/vault/landmarks, 4-Signal Quad & DAR_MAP 1..4.       | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : VALID + SOUND convergence summary bound to Block 5 C.3 PROOF_CARD.            | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, self_audit=true).         | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static ABI Calipers Across Leaves 0..2 & Hub) | Z=0 VERIFY ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 static compile-time ABI calipers covering POD sizes, masks, 88B V2 & Rev 5 parity.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops any C99..C++23 struct padding or constant drift before the probe binary even links.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins matching data/abi/integrity/integrity.toml 1:1.                    | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 calipers pass) | 0=AWAIT (hold) | -1=ROLLBACK (n/a) | NULL=HALT (compile fail)      | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Floor 2D ABI Size & Mask Calipers ]----------------------------------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(OMNI_INTEGRITY_INTERFACE_REV == OMNI_C_INT_TEST_REV, cint_rev5, "Rev 5 lock");                    // | || [A.1] SA_01     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fnv_state_t) == OMNI_FNV_STATE_BYTES, cint_fnv16, "fnv 16B");                     // | || [A.1] SA_02     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_crc_state_t) == OMNI_CRC_STATE_BYTES, cint_crc16, "crc 16B");                     // | || [A.1] SA_03     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sha256_ctx_t) == OMNI_SHA256_CTX_BYTES, cint_s112, "sha 112B");                   // | || [A.1] SA_04     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sha256_digest_t) == OMNI_SHA256_DIGEST_BYTES, cint_d32, "32B");                   // | || [A.1] SA_05     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_seal_v2_pod_t) == OMNI_SEAL_V2_POD_BYTES, cint_v48, "v2 48B");                    // | || [A.1] SA_06     ||
OMNI_STATIC_ASSERT(sizeof(omnicode_integrity_cfg_t) == OMNI_INTEGRITY_POD_CFG_BYTES, cint_c8, "8B");                 // | || [A.1] SA_07     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_08A    ||
    sizeof(omnicode_integrity_flight_card_t) == OMNI_INTEGRITY_POD_FC_BYTES, cint_fc20, "fc 20B");                   // | || [A.1] SA_08     ||
OMNI_STATIC_ASSERT(OMNI_SEAL_V2_ASCII_BYTES == 88U, cint_a88, "Seal V2 ASCII must stay 88 bytes");                   // | || [A.1] SA_09     ||
OMNI_STATIC_ASSERT(OMNI_INTEGRITY_ACTIVE_MASK == OMNI_INTEGRITY_MASK_ALL, cint_m07, "mask 0x07");                    // | || [A.1] SA_10     ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA_11A    ||
    sizeof(omnicode_integrity_spec_table_t) == OMNI_INTEGRITY_SPEC_TABLE_BYTES,                                      // | || [A.1] SA_11B    ||
    cint_tbl128, "tbl 128B");                                                                                        // | || [A.1] SA_11     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Live 4-Suite Driver Self-Audit) | Z=0 VALIDATE ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs all four Floor 2D suites (B.1 Hub/DAG, B.2 FNV, B.3 CRC/UEFI, B.4 SHA-256/CT/Seal V2).         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies one authoritative live SOUND witness consumed by A.3 triad gate and Block 5 main().        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Executes B.1..B.4 in monotonic bottom-up order and returns true strictly if every suite passes.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4/4 suites pass) | 0=AWAIT (hold) | -1=ROLLBACK (suite err) | NULL=HALT (sa false)     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Bottom-Up Four-Suite Live Driver Self-Audit ]------------------------------------------------------ | || [A.2.1] SELF_AD ||
/** @brief Live driver self-audit executing all 4 Floor 2D suites (Hub + Leaves 0..2). */                            // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_int_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return c_int_test_staged_and_hub_() && c_int_test_leaf0_fnv_()                                                     // | || [A.2] SA_1      ||
      && c_int_test_leaf1_crc_() && c_int_test_leaf2_seal_();                                                      // ==| || [A.2] SA_2      ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 2D driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_INTEGRITY_SEALED == OMNI_U_CONST(1)) && (OMNI_INTEGRITY_MASK_ALL == OMNI_U_CONST(0x07)),                   // | || [A.3] WIRE_2    ||
    c_int_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C integrity driver must verify Floor 2D 0x07 mask & SEALED=1"                              // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C integrity verdict through 4-Signal Quad (+1, 0, -1, -2). */                                    // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_int_triad_gate(enum omnicode_c_int_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_int_driver_self_audit(), (int)OMNI_CINT_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CINT_HALT, (int)OMNI_CINT_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CINT_ROLLBACK, (int)OMNI_CINT_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CINT_PROCEED, (int)OMNI_CINT_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CINT_AWAIT, (int)OMNI_CINT_AWAIT, (int)OMNI_CINT_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 2D probe verdicts 1-layer-up to fs/vault/landmarks & publishes DAR_MAP 1..4 pointers.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes FNV, CRC, UEFI, SHA-256, CT, Seal V2 or Hub DAG regressions straight to exact shard codes.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3) and 4 DAR_MAP entries covering T0.F2D.* cleanly.          | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 2D->fs/vault clean) | 0=AWAIT (hold) | -1=ROLLBACK (0xFB) | NULL=HALT (0xF3/FF)  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9/0xFB RBK) | NULL:TRIPWIRE (0xF3/FF)    | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/integrity.toml T0.F2D.*) ]------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=integrity/fnv.h  | res=R20 | code=T0.F2D.FNV.ERR_DISARMED_NULL_LOCK | 0xF3          | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=integrity/crc.h  | res=R10 | code=T0.F2D.CRC.ERR_CHECKSUM_OR_REV_SKEW | 0xFB        | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=integrity/seal.h | res=R15 | code=T0.F2D.SEAL.ERR_VOID_REV_OR_ZERO_DIGEST | 0xFF    | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=integrity.h      | res=R5  | code=T0.F2D.INTEGRITY.ERR_FLOOR2D_SEAL_BREACH | 0xF3   | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaves 0..2 + Hub Flight Cards, vectors & DAR map converge before exit 0.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_integrity_test_is_ready().| || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone Floor 2D integrity checks pass across C and C++ compilers.         : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 2D DAR cell locking 10 static pins, 1 tripwire,    : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad gating & DAR_MAP across all 6 strict C99..C23 & C++20..23 compiler tiers.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=4 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=12 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]   c_probe      : Standalone Floor 2D polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS). | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_integrity_test_is_ready() & main() emitting TRACK0_C_INTEGRITY_OK rev=5 0x07. | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_INTEGRITY_DRIVER_ID & OMNI_C_INTEGRITY_TEST_SEALED latch.         | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (PENDING-MINT).           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_integrity_test_is_ready() & main() gating all 4 suites + Leaves 0..2 & Hub readiness.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest floor2_integrity one deterministic PASS/FAIL stdout witness token across 6 dialects.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_int_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.                | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 2D 0x07 mask, SEALED=1, Hub & Leaves 0..2 are ready. */                  // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_integrity_test_is_ready(void) OMNI_NOEXCEPT {                               // | || [C.1] FN_RDY    ||
  return (OMNI_INTEGRITY_ACTIVE_MASK == OMNI_INTEGRITY_MASK_ALL)                                                     // | || [C.1] RDY_1     ||
      && (OMNI_INTEGRITY_SEALED == OMNI_U_CONST(1))                                                                  // | || [C.1] RDY_2     ||
      && omni_fnv_is_ready() && omni_crc_is_ready()                                                                  // | || [C.1] RDY_3     ||
      && omni_seal_is_ready() && omni_integrity_is_ready();                                                        // ==| || [C.1] RDY_4     ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 2D C/C++ integrity probe across 6 passes & 4 DAR suites. */                      // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_int_triad_gate(OMNI_CINT_PROCEED) != (int)OMNI_CINT_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_integrity_test_is_ready()) {                                                                        // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_INTEGRITY_FAIL gate=-2\n");                                                               // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_INTEGRITY_OK rev=%u mask=0x%02X tip=0x%02X\n",                                                       // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_INTEGRITY_INTERFACE_REV,                                                                        // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_INTEGRITY_ACTIVE_MASK,                                                                          // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_INTEGRITY_TIP_MASK);                                                                            // | || [C.1] OK_PRN5   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 6 staged passes 0x00..0x07, Leaves 0..2 + Hub Cards & 6 C/C++ probes exit 0 )   | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage {0x00..0x03} or fallback/narrowed policy holds calmly )           | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any FNV/CRC/UEFI/SHA-256/CT/Seal V2 tamper, canary drift or bad mask exits 1 )  | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, all-zero V2 payload or NULL_LOCK breach aborts run )  | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaves 0..2+Hub.| || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor2_integrity, verify/playtest_abi.rs, tests/system/bedrock] | || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 2D standalone integrity probe identity matching Block 1 @id. */                   // | || [C.3] DOC_ID    ||
#define OMNI_C_INTEGRITY_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_integrity"                                  // | || [C.3] SEAL_ID   ||
/** @brief Compile-time standalone Floor 2D driver Block 5 completion latch (1 = sealed). */                         // | || [C.3] DOC_SL    ||
#define OMNI_C_INTEGRITY_TEST_SEALED OMNI_U_CONST(1)                                                                 // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x07 sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once Floor 2D hashes, CRCs, SHA-256 & V2 seals pass.: || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_INTEGRITY_OK banner to CTest and Rust suites.: || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 6 passes & Leaves 0..2 + Hub Cards clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage or fallback policy held calmly.            : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; FNV/CRC/UEFI/SHA-256/CT/V2, canary or bad mask exits 1.     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, all-zero V2 or NULL_LOCK breach aborts.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Job 40:4 (open:WEB) [C57.20[--+-+]]                                                      : || [C.5] THIRD_REF ||
// ||   :   "Behold, I am of small account. What shall I answer you? I lay my hand on my mouth."                        : || [C.5] THIRD_L1  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
