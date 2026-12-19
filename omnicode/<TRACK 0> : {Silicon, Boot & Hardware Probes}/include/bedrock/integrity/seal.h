// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2D Leaf 2 SHA-256/Seal V2 | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, SHA-256, CT compare, Seal V2 & invariants| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 SHA-256/V2 brief.| || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/integrity/seal.h                   | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.integrity.seal.h                                                         | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2D Leaf 2 (FIPS 180-4 SHA-256, CT Compare & 88B OMNI-SEAL-V2 Bridge)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_integrity_leaf_2                                                         | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-16                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-17                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2D Integrity Substrate (Cryptographic Digest & Triadic Seal Wire Bridge)  | || [M.4] SYSTEM    ||
// || | @role          Compute FIPS 180-4 SHA-256, Constant-Time Equality & 88B OMNI-SEAL-V2 <-> 48B POD Verification   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2D Leaf 2 Cryptographic Seal Engine)    | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(n) 64B-block SHA-256 (112B ctx, scrubbed), O(n) CT cmp, 88B ASCII <-> 48B Seal V2 POD          | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_sha256_seal_v2 | asm_safe                                           | || [EXT] FORMAT    ||
// || | @width_ladder  64B msg block -> 32B SHA-256 digest / 64B lower-hex -> 88B OMNI-SEAL-V2 <-> 48B CRC-guarded POD  | || [EXT] LADDER    ||
// || | @envelope      CRYPTO-DIGEST | 112B ctx + 32B digest + 48B V2 POD | MODE=0x08..0x0F | BATON=0x04/0x07 | 02CD..D3| || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:integrity_seal subsystems:4 class:c_header floor:2 leaf:2               | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (bits/bytes), codes.h, integrity/{fnv,crc}.h (0x03) | out: integrity.h (0x07), fs/ | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Dogfoods prelude/bits.h & bytes.h; zero stack secrets left behind after finalize/compress.    | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed NULL_LOCK, all-zero digest/payload, CRC/CT mismatch & bad V2 tokens.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Daniel 6:17                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And a stone was brought, and laid upon the mouth of the den; and the king sealed it with his own signet,"  : || [Z:-1] ANCHOR   ||
// ||   :   "and with the signet of his lords; that the purpose might not be changed concerning Daniel."                : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Zechariah 13:9                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "I will bring the third part into the fire, and will refine them as silver is refined, and will test them"  : || [Z:-1] LIGHT    ||
// ||   :   "like gold is tested. They will call on my name, and I will hear them. I will say, 'It is my people;' and"  : || [Z:-1] LIGHT+   ||
// ||   :   "they will say, 'Yahweh is my God.'"                                                                        : || [Z:-1] LIGHT++  ||
// ||   :   Coordinates: [C90.52[-0++0]] (Daniel 6:17) | [C94.234[+++--]] (Zechariah 13:9) dual-witness anchor          : || [Z:-1] COORD    ||
// ||   : @principle     Seal every digest and V2 token with FIPS SHA-256, constant-time compare, and fail-closed checks: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c87be2e6add23126466b5afd:88e051894c391b03f61abb054f9e8e29cde36d8f0d2cc12f      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Creates tamper-evident SHA-256 fingerprints, compares secrets without timing leaks,  : || [M.8] HUMAN     ||
// ||   :     and parses OmniCode's 88-character V2 scripture seal strings into compact 48-byte binary structures.      : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2D Leaf 2 (0x04 -> 0x07) providing FIPS 180-4 SHA-256    : || [M.8] ENGINE    ||
// ||   :     over bits.h, CT equality over bytes.h, 88B OMNI-SEAL-V2 <-> 48B IEEE CRC-guarded PODs & 0x02CD..0x02D3.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, FIPS 180-4 SHA-256, CT equality, 88B Seal V2 bridge & V2 seal locked; yielding Static X -> Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | SHA-256 & Seal V2 Axioms & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2D Leaf 2 SHA-256/Seal V2 Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2D Leaf 2 engine.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2D Intake & C++   : Includes prelude, codes, fnv.h, crc.h (0x03) & opens extern "C".      | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, FIPS 180-4 IV/K[64], 88B/48B Seal V2 pins & 0x04/0x07 baton.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 112B/32B/48B/8B/20B zero-pad PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience seal model + verified class=c_header intake posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2D Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry across integrity.h/fs/vault while anchoring clangd to one SHA-256/Seal V2 root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_INTEGRITY_SEAL_H outside !__ASSEMBLER__ for full GAS .S parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2D Leaf 2 freestanding SHA-256, CT compare & Seal V2 ABI. */                          // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_INTEGRITY_SEAL_H                                                                     // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_INTEGRITY_SEAL_H                                                                   // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes, Leaf 0..1 Intake & Extern-C | Z=0 FIREWALL ]--------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (bits/bytes), codes.h & integrity/{fnv,crc}.h (0x03) and opens extern "C".          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 2 -> Leaf 1 -> Leaf 0 -> Floor 2A/0) with zero GAS .S leaks.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 4 ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5 & 0x07 baton pins.        | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] FNV       ||
#include "bedrock/integrity/crc.h"                                                                                   // | || [O.2] CRC       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, FIPS 180-4 SHA-256, 88B Seal V2 & Baton Axioms | Z=0 AXIOMS ]--------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, SHA-256 geometry/IV/K[64]/rotations, 88B/48B Seal V2 layout, modes & 0x04/0x07 baton.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across SHA-256 compression, hex codec, V2 wire parser & Block 4 benches.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 hoists FIPS 180-4 IV/K[64], shifts & NIST test probes.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, SHA-256, Seal V2 Wire/POD, Mode & Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2D Leaf 2 SHA-256/Seal V2 ABI interface revision pin (Rev 5). */                          // | || [O.3.1] DOC_REV ||
#define OMNI_SEAL_INTERFACE_REV OMNI_U_CONST(5)                                                                    // ==| || [PIN] REV=5     ||
#if (OMNI_INTEGRITY_INTERFACE_REV != OMNI_SEAL_INTERFACE_REV)                                                        // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_INTEGRITY_INTERFACE_REV diverged from OMNI_SEAL_INTERFACE_REV (5)"                                  // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief FIPS 180-4 SHA-256 input message block size in bytes (64 B). */                                           // | || [O.3.1] DOC_BLK ||
#define OMNI_SHA256_BLOCK_BYTES OMNI_U_CONST(64)                                                                   // ==| || [PIN] BLK_64    ||
/** @brief FIPS 180-4 SHA-256 output digest size in bytes (32 B / 256 bits). */                                      // | || [O.3.1] DOC_DIG ||
#define OMNI_SHA256_DIGEST_BYTES OMNI_U_CONST(32)                                                                  // ==| || [PIN] DIG_32    ||
/** @brief FIPS 180-4 SHA-256 internal state word count (8 x 32b = 32 B). */                                         // | || [O.3.1] DOC_STW ||
#define OMNI_SHA256_STATE_WORDS OMNI_U_CONST(8)                                                                      // | || [PIN] STW_8     ||
/** @brief FIPS 180-4 SHA-256 compression round count (64 rounds). */                                                // | || [O.3.1] DOC_RND ||
#define OMNI_SHA256_ROUNDS OMNI_U_CONST(64)                                                                          // | || [PIN] RND_64    ||
/** @brief Exact ABI byte size of streaming omnicode_sha256_ctx_t POD (112 B, 0 pad). */                             // | || [O.3.1] DOC_CTX ||
#define OMNI_SHA256_CTX_BYTES OMNI_U_CONST(112)                                                                    // ==| || [PIN] CTX_112   ||
/** @brief Context init magic tag ("SH" = 0x5348) guarding initialized SHA-256 contexts. */                          // | || [O.3.1] DOC_CMG ||
#define OMNI_SHA256_CTX_MAGIC OMNI_U_CONST(0x5348)                                                                 // ==| || [PIN] SH_MAG    ||
/** @brief FIPS 198-1 HMAC-SHA256 full tag byte width (32 B). */                                                     // | || [O.3.1] DOC_H32 ||
#define OMNI_HMAC_SHA256_TAG_BYTES OMNI_U_CONST(32)                                                                  // | || [PIN] HMAC_32   ||
/** @brief FIPS 198-1 HMAC-SHA256 truncated 96-bit witness tag byte width (12 B). */                                 // | || [O.3.1] DOC_H12 ||
#define OMNI_HMAC_SHA256_TRUNC96_BYTES OMNI_U_CONST(12)                                                              // | || [PIN] HMAC_12   ||
/** @brief FIPS 198-1 HMAC inner pad XOR octet constant (0x36). */                                                   // | || [O.3.1] DOC_IPD ||
#define OMNI_HMAC_SHA256_IPAD_BYTE OMNI_U_CONST(0x36)                                                                // | || [PIN] IPAD_36   ||
/** @brief FIPS 198-1 HMAC outer pad XOR octet constant (0x5C). */                                                   // | || [O.3.1] DOC_OPD ||
#define OMNI_HMAC_SHA256_OPAD_BYTE OMNI_U_CONST(0x5C)                                                                // | || [PIN] OPAD_5C   ||
/** @brief Canonical lowercase ASCII hex length for a 32-byte SHA-256 digest (64 chars). */                          // | || [O.3.1] DOC_HEX ||
#define OMNI_SHA256_HEX_BYTES OMNI_U_CONST(64)                                                                     // ==| || [PIN] HEX_64    ||
/** @brief Canonical ALGO-02 V2 ASCII seal wire length (OMNI-SEAL-V2:O:<24>:<48> = 88 B). */                         // | || [O.3.1] DOC_V2A ||
#define OMNI_SEAL_V2_ASCII_BYTES OMNI_U_CONST(88)                                                                  // ==| || [PIN] V2_88B    ||
/** @brief Fixed prefix length of "OMNI-SEAL-V2:" in bytes (13 B). */                                                // | || [O.3.1] DOC_PFX ||
#define OMNI_SEAL_V2_PREFIX_BYTES OMNI_U_CONST(13)                                                                   // | || [PIN] PFX_13B   ||
/** @brief Binary witness payload byte length inside OMNI-SEAL-V2 (12 B = 24 hex chars). */                          // | || [O.3.1] DOC_WIT ||
#define OMNI_SEAL_V2_WITNESS_BYTES OMNI_U_CONST(12)                                                                  // | || [PIN] WIT_12B   ||
/** @brief Binary HMAC96/cipher payload byte length inside OMNI-SEAL-V2 (24 B = 48 hex). */                          // | || [O.3.1] DOC_CIP ||
#define OMNI_SEAL_V2_CIPHER_BYTES OMNI_U_CONST(24)                                                                   // | || [PIN] CIP_24B   ||
/** @brief Combined CRC-guarded witness+cipher payload byte length (12 + 24 = 36 B). */                              // | || [O.3.1] DOC_PAY ||
#define OMNI_SEAL_V2_PAYLOAD_BYTES OMNI_U_CONST(36)                                                                  // | || [PIN] PAY_36B   ||
/** @brief Exact ABI byte size of binary omnicode_seal_v2_pod_t POD (48 B, 0 pad). */                                // | || [O.3.1] DOC_POD ||
#define OMNI_SEAL_V2_POD_BYTES OMNI_U_CONST(48)                                                                    // ==| || [PIN] POD_48B   ||
/** @brief Canonical magic tag ("SLV2" = 0x534C5632) locking binary Seal V2 PODs. */                                 // | || [O.3.1] DOC_MAG ||
#define OMNI_SEAL_V2_MAGIC OMNI_U_CONST(0x534C5632)                                                                // ==| || [PIN] MAG_SLV2  ||
/** @brief Canonical Seal V2 wire format version pin (2). */                                                         // | || [O.3.1] DOC_VER ||
#define OMNI_SEAL_V2_VERSION OMNI_U_CONST(2)                                                                         // | || [PIN] VER_2     ||
/** @brief Seal V2 polarity code for Open witness ('O' = 1). */                                                      // | || [O.3.1] DOC_OPN ||
#define OMNI_SEAL_V2_POL_OPEN OMNI_U_CONST(1)                                                                        // | || [PIN] POL_O     ||
/** @brief Seal V2 polarity code for Closed witness ('C' = 2). */                                                    // | || [O.3.1] DOC_CLS ||
#define OMNI_SEAL_V2_POL_CLOSE OMNI_U_CONST(2)                                                                       // | || [PIN] POL_C     ||
/** @brief Mode lane bit 0: FIPS 180-4 SHA-256 streaming & hex active (0x01). */                                     // | || [O.3.1] DOC_M0  ||
#define OMNI_SEAL_MODE_SHA256 OMNI_U_CONST(0x01)                                                                     // | || [PIN] MODE_SHA  ||
/** @brief Mode lane bit 1: constant-time equality compare active (0x02). */                                         // | || [O.3.1] DOC_M1  ||
#define OMNI_SEAL_MODE_CT_CMP OMNI_U_CONST(0x02)                                                                     // | || [PIN] MODE_CT   ||
/** @brief Mode lane bit 2: 88B OMNI-SEAL-V2 <-> 48B POD bridge active (0x04). */                                    // | || [O.3.1] DOC_M2  ||
#define OMNI_SEAL_MODE_SEAL_V2 OMNI_U_CONST(0x04)                                                                    // | || [PIN] MODE_V2   ||
/** @brief Mode lane bit 3: mandatory NULL_LOCK & zero-digest trap armed (0x08). */                                  // | || [O.3.1] DOC_M3  ||
#define OMNI_SEAL_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                                // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 2 SHA-256/CT/Seal V2 mode mask (0x0F). */                                                // | || [O.3.1] DOC_MAL ||
#define OMNI_SEAL_MODE_ALL OMNI_U_CONST(0x0F)                                                                      // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_SEAL_MODE_ALL (4). */                                            // | || [O.3.1] DOC_MCT ||
#define OMNI_SEAL_MODE_COUNT OMNI_U_CONST(4)                                                                         // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 2D Leaf 1 crc.h cumulative mask (0x03 = fnv|crc). */                              // | || [O.3.1] DOC_UPC ||
#define OMNI_SEAL_UPSTREAM_CRC_MASK OMNI_U_CONST(0x03)                                                               // | || [PIN] UP_CRC_03 ||
/** @brief Floor 2D Leaf 2 own DAG bit (0x04 = seal.h). */                                                           // | || [O.3.1] DOC_LBT ||
#define OMNI_SEAL_LEAF_BIT OMNI_U_CONST(0x04)                                                                        // | || [PIN] LEAF_04   ||
/** @brief Floor 2D Leaf 2 baton bit handed forward to integrity.h (0x04). */                                        // | || [O.3.1] DOC_BTB ||
#define OMNI_SEAL_BATON_BIT OMNI_SEAL_LEAF_BIT                                                                     // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 2D mask through Leaf 2 (fnv|crc|seal = 0x07). */                                         // | || [O.3.1] DOC_CMK ||
#define OMNI_SEAL_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                               // ==| || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x07). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_SEAL_BATON_MASK OMNI_SEAL_CUMULATIVE_MASK                                                               // | || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_seal_cfg_t POD (8 B, 0 pad). */                                    // | || [O.3.1] DOC_CFB ||
#define OMNI_SEAL_CFG_BYTES OMNI_U_CONST(8)                                                                          // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_seal_flight_card_t POD (20 B, 0 pad). */                           // | || [O.3.1] DOC_FCB ||
#define OMNI_SEAL_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                 // | || [PIN] FC_20B    ||
/** @brief Boolean valve bounds (0..1) for OMNI_SEAL_REJECT_ZERO_DIGEST. */                                          // | || [O.3.1] DOC_BLB ||
#define OMNI_SEAL_FLAG_OFF OMNI_U_CONST(0)                                                                           // | || [PIN] FLG_OFF   ||
#define OMNI_SEAL_FLAG_ON OMNI_U_CONST(1)                                                                            // | || [PIN] FLG_ON    ||
// || | ---[ O.3.2: FIPS 180-4 IV/K[64], Shift/Offset Axioms & Fault Probes (!__ASSEMBLER__) ]------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2D Leaf 2 axioms & shifts (0 bare literals). */                  // | || [O.3.2] DOC_AX  ||
enum omnicode_seal_axioms {                                                                                          // | || [O.3.2] EN_AX   ||
  OMNI_SEAL_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 2 ABI version pin. */                                  // | || [AX] REV=5      ||
  OMNI_SEAL_AXIOM_CTX_BYTES = 112,  /**< Fixed 112B streaming SHA-256 context POD size. */                           // | || [AX] CTX=112    ||
  OMNI_SEAL_AXIOM_DIGEST_BYTES = 32,/**< Fixed 32B binary SHA-256 digest POD size. */                                // | || [AX] DIG=32     ||
  OMNI_SEAL_AXIOM_POD_BYTES = 48,   /**< Fixed 48B binary Seal V2 POD size. */                                       // | || [AX] POD=48     ||
  OMNI_SEAL_AXIOM_ASCII_BYTES = 88, /**< Fixed 88B canonical OMNI-SEAL-V2 ASCII length. */                           // | || [AX] V2=88      ||
  OMNI_SEAL_AXIOM_CFG_BYTES = 8,    /**< Fixed 8B Leaf 2 policy POD size. */                                         // | || [AX] CFG=8      ||
  OMNI_SEAL_AXIOM_FC_BYTES = 20,    /**< Fixed 20B Leaf 2 Flight Card POD size. */                                   // | || [AX] FC=20      ||
  OMNI_SEAL_AXIOM_BATON = 0x04,     /**< Floor 2D Leaf 2 own baton bit (0x04). */                                    // | || [AX] BATON=0X04 ||
  OMNI_SEAL_AXIOM_CUMUL = 0x07,     /**< Cumulative Floor 2D mask (0x07). */                                         // | || [AX] CUMUL=0X07 ||
  OMNI_SHA256_MSG_WORDS = 16,       /**< 16 big-endian 32-bit words per 64B input block. */                          // | || [AX] MWORDS=16  ||
  OMNI_SHA256_WORD_BYTES = 4,       /**< 4 bytes per SHA-256 32-bit word. */                                         // | || [AX] WBYTES=4   ||
  OMNI_SHA256_PAD_TAIL = 56,        /**< Byte offset of 64-bit bit-length tail in block (56). */                     // | || [AX] TAIL=56    ||
  OMNI_SHA256_PAD_MARK = 0x80,      /**< FIPS 180-4 single-bit padding marker byte (0x80). */                        // | || [AX] MARK=0X80  ||
  OMNI_SHA256_BIT_SHIFT = 3,        /**< Byte-to-bit multiplier shift (bytes << 3). */                               // | || [AX] BSHIFT=3   ||
  OMNI_SHA256_ROT_S0A = 7,          /**< Schedule sigma0 first rotate right (7). */                                  // | || [AX] S0A=7      ||
  OMNI_SHA256_ROT_S0B = 18,         /**< Schedule sigma0 second rotate right (18). */                                // | || [AX] S0B=18     ||
  OMNI_SHA256_SHR_S0C = 3,          /**< Schedule sigma0 logical right shift (3). */                                 // | || [AX] S0C=3      ||
  OMNI_SHA256_ROT_S1A = 17,         /**< Schedule sigma1 first rotate right (17). */                                 // | || [AX] S1A=17     ||
  OMNI_SHA256_ROT_S1B = 19,         /**< Schedule sigma1 second rotate right (19). */                                // | || [AX] S1B=19     ||
  OMNI_SHA256_SHR_S1C = 10,         /**< Schedule sigma1 logical right shift (10). */                                // | || [AX] S1C=10     ||
  OMNI_SHA256_LAG_W16 = 16,         /**< Schedule lag index i - 16. */                                               // | || [AX] LAG16      ||
  OMNI_SHA256_LAG_W15 = 15,         /**< Schedule lag index i - 15. */                                               // | || [AX] LAG15      ||
  OMNI_SHA256_LAG_W07 = 7,          /**< Schedule lag index i - 7. */                                                // | || [AX] LAG7       ||
  OMNI_SHA256_LAG_W02 = 2,          /**< Schedule lag index i - 2. */                                                // | || [AX] LAG2       ||
  OMNI_SHA256_ROT_E0 = 6,           /**< Compression Sigma1 rotate right 6. */                                       // | || [AX] E0=6       ||
  OMNI_SHA256_ROT_E1 = 11,          /**< Compression Sigma1 rotate right 11. */                                      // | || [AX] E1=11      ||
  OMNI_SHA256_ROT_E2 = 25,          /**< Compression Sigma1 rotate right 25. */                                      // | || [AX] E2=25      ||
  OMNI_SHA256_ROT_A0 = 2,           /**< Compression Sigma0 rotate right 2. */                                       // | || [AX] A0=2       ||
  OMNI_SHA256_ROT_A1 = 13,          /**< Compression Sigma0 rotate right 13. */                                      // | || [AX] A1=13      ||
  OMNI_SHA256_ROT_A2 = 22,          /**< Compression Sigma0 rotate right 22. */                                      // | || [AX] A2=22      ||
  OMNI_SHA256_ST_IDX0 = 0,          /**< State word index a (0). */                                                  // | || [AX] IDX0       ||
  OMNI_SHA256_ST_IDX1 = 1,          /**< State word index b (1). */                                                  // | || [AX] IDX1       ||
  OMNI_SHA256_ST_IDX2 = 2,          /**< State word index c (2). */                                                  // | || [AX] IDX2       ||
  OMNI_SHA256_ST_IDX3 = 3,          /**< State word index d (3). */                                                  // | || [AX] IDX3       ||
  OMNI_SHA256_ST_IDX4 = 4,          /**< State word index e (4). */                                                  // | || [AX] IDX4       ||
  OMNI_SHA256_ST_IDX5 = 5,          /**< State word index f (5). */                                                  // | || [AX] IDX5       ||
  OMNI_SHA256_ST_IDX6 = 6,          /**< State word index g (6). */                                                  // | || [AX] IDX6       ||
  OMNI_SHA256_ST_IDX7 = 7,          /**< State word index h (7). */                                                  // | || [AX] IDX7       ||
  OMNI_SEAL_HEX_NIB_SHIFT = 4,      /**< Hex nibble bit shift (4). */                                                // | || [AX] HSH=4      ||
  OMNI_SEAL_HEX_NIB_MASK = 0x0F,    /**< Hex nibble bit mask (0x0F). */                                              // | || [AX] HMSK=0X0F  ||
  OMNI_SEAL_HEX_PAIR = 2,           /**< Two ASCII hex digits per encoded byte (2). */                               // | || [AX] HPAIR=2    ||
  OMNI_SEAL_HEX_BASE_ALPHA = 10,    /**< Decimal offset for lowercase hex 'a'..'f' (10). */                          // | || [AX] HALPHA=10  ||
  OMNI_SEAL_HEX_BAD = 0xFF,         /**< Sentinel nibble value for invalid ASCII hex char. */                        // | || [AX] HBAD=0XFF  ||
  OMNI_SEAL_V2_OFF_POL = 13,        /**< Offset of polarity char ('O'/'C') in 88B token (13). */                     // | || [AX] OFFPOL=13  ||
  OMNI_SEAL_V2_OFF_COL1 = 14,       /**< Offset of first ':' separator after polarity (14). */                       // | || [AX] OFFC1=14   ||
  OMNI_SEAL_V2_OFF_WIT = 15,        /**< Offset of 24-char lower-hex witness field (15). */                          // | || [AX] OFFW=15    ||
  OMNI_SEAL_V2_OFF_COL2 = 39,       /**< Offset of second ':' separator before cipher (39). */                       // | || [AX] OFFC2=39   ||
  OMNI_SEAL_V2_OFF_CIP = 40,        /**< Offset of 48-char lower-hex cipher field (40). */                           // | || [AX] OFFC=40    ||
  OMNI_SEAL_CT_SHIFT_8 = 8,         /**< Bit shift folding byte 1 of uint32_t diff (8). */                           // | || [AX] CTSH8=8    ||
  OMNI_SEAL_CT_SHIFT_16 = 16,       /**< Bit shift folding byte 2 of uint32_t diff (16). */                          // | || [AX] CTSH16=16  ||
  OMNI_SEAL_CT_SHIFT_24 = 24,       /**< Bit shift folding byte 3 of uint32_t diff (24). */                          // | || [AX] CTSH24=24  ||
  OMNI_SEAL_CT_MASK_FF = 0xFF       /**< Low octet mask extracting folded CT diff (0xFF). */                         // | || [AX] CTFF=0XFF  ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief FIPS 180-4 SHA-256 initial hash value H0[8] hoisted into Block 2 O.3.2. */                                // | || [O.3.2] DOC_H0  ||
#define OMNI_SHA256_H0_LO 0x6A09E667UL, 0xBB67AE85UL, 0x3C6EF372UL, 0xA54FF53AUL                                     // | || [O.3.2] H0_LO   ||
#define OMNI_SHA256_H0_HI 0x510E527FUL, 0x9B05688CUL, 0x1F83D9ABUL, 0x5BE0CD19UL                                     // | || [O.3.2] H0_HI   ||
#define OMNI_SHA256_H0_INIT {OMNI_SHA256_H0_LO, OMNI_SHA256_H0_HI}                                                 // ==| || [PIN] SHA_H0    ||
/** @brief FIPS 180-4 SHA-256 64 round constants K[0..63] hoisted cleanly into Block 2 O.3.2. */                     // | || [O.3.2] DOC_K   ||
#define OMNI_SHA256_K_R00 0x428A2F98UL, 0x71374491UL, 0xB5C0FBCFUL, 0xE9B5DBA5UL                                     // | || [O.3.2] K_R00   ||
#define OMNI_SHA256_K_R01 0x3956C25BUL, 0x59F111F1UL, 0x923F82A4UL, 0xAB1C5ED5UL                                     // | || [O.3.2] K_R01   ||
#define OMNI_SHA256_K_R02 0xD807AA98UL, 0x12835B01UL, 0x243185BEUL, 0x550C7DC3UL                                     // | || [O.3.2] K_R02   ||
#define OMNI_SHA256_K_R03 0x72BE5D74UL, 0x80DEB1FEUL, 0x9BDC06A7UL, 0xC19BF174UL                                     // | || [O.3.2] K_R03   ||
#define OMNI_SHA256_K_R04 0xE49B69C1UL, 0xEFBE4786UL, 0x0FC19DC6UL, 0x240CA1CCUL                                     // | || [O.3.2] K_R04   ||
#define OMNI_SHA256_K_R05 0x2DE92C6FUL, 0x4A7484AAUL, 0x5CB0A9DCUL, 0x76F988DAUL                                     // | || [O.3.2] K_R05   ||
#define OMNI_SHA256_K_R06 0x983E5152UL, 0xA831C66DUL, 0xB00327C8UL, 0xBF597FC7UL                                     // | || [O.3.2] K_R06   ||
#define OMNI_SHA256_K_R07 0xC6E00BF3UL, 0xD5A79147UL, 0x06CA6351UL, 0x14292967UL                                     // | || [O.3.2] K_R07   ||
#define OMNI_SHA256_K_R08 0x27B70A85UL, 0x2E1B2138UL, 0x4D2C6DFCUL, 0x53380D13UL                                     // | || [O.3.2] K_R08   ||
#define OMNI_SHA256_K_R09 0x650A7354UL, 0x766A0ABBUL, 0x81C2C92EUL, 0x92722C85UL                                     // | || [O.3.2] K_R09   ||
#define OMNI_SHA256_K_R10 0xA2BFE8A1UL, 0xA81A664BUL, 0xC24B8B70UL, 0xC76C51A3UL                                     // | || [O.3.2] K_R10   ||
#define OMNI_SHA256_K_R11 0xD192E819UL, 0xD6990624UL, 0xF40E3585UL, 0x106AA070UL                                     // | || [O.3.2] K_R11   ||
#define OMNI_SHA256_K_R12 0x19A4C116UL, 0x1E376C08UL, 0x2748774CUL, 0x34B0BCB5UL                                     // | || [O.3.2] K_R12   ||
#define OMNI_SHA256_K_R13 0x391C0CB3UL, 0x4ED8AA4AUL, 0x5B9CCA4FUL, 0x682E6FF3UL                                     // | || [O.3.2] K_R13   ||
#define OMNI_SHA256_K_R14 0x748F82EEUL, 0x78A5636FUL, 0x84C87814UL, 0x8CC70208UL                                     // | || [O.3.2] K_R14   ||
#define OMNI_SHA256_K_R15 0x90BEFFFAUL, 0xA4506CEBUL, 0xBEF9A3F7UL, 0xC67178F2UL                                     // | || [O.3.2] K_R15   ||
#define OMNI_SHA256_K_Q0 OMNI_SHA256_K_R00, OMNI_SHA256_K_R01, OMNI_SHA256_K_R02, OMNI_SHA256_K_R03                  // | || [O.3.2] K_Q0    ||
#define OMNI_SHA256_K_Q1 OMNI_SHA256_K_R04, OMNI_SHA256_K_R05, OMNI_SHA256_K_R06, OMNI_SHA256_K_R07                  // | || [O.3.2] K_Q1    ||
#define OMNI_SHA256_K_Q2 OMNI_SHA256_K_R08, OMNI_SHA256_K_R09, OMNI_SHA256_K_R10, OMNI_SHA256_K_R11                  // | || [O.3.2] K_Q2    ||
#define OMNI_SHA256_K_Q3 OMNI_SHA256_K_R12, OMNI_SHA256_K_R13, OMNI_SHA256_K_R14, OMNI_SHA256_K_R15                  // | || [O.3.2] K_Q3    ||
#define OMNI_SHA256_K_LO OMNI_SHA256_K_Q0, OMNI_SHA256_K_Q1                                                          // | || [O.3.2] K_LO    ||
#define OMNI_SHA256_K_HI OMNI_SHA256_K_Q2, OMNI_SHA256_K_Q3                                                          // | || [O.3.2] K_HI    ||
/** @brief Full 64-entry FIPS 180-4 SHA-256 round constant table initializer (hoisted O.3.2). */                     // | || [O.3.2] DOC_KI  ||
#define OMNI_SHA256_K_INIT {OMNI_SHA256_K_LO, OMNI_SHA256_K_HI}                                                    // ==| || [PIN] SHA_K64   ||
/** @brief Maximum SHA-256 byte length before 64-bit bit-counter shifts overflow (~2^61 - 1). */                     // | || [O.3.2] DOC_MXB ||
#define OMNI_SHA256_MAX_BYTES ((uint64_t)0x1FFFFFFFFFFFFFFFULL)                                                      // | || [PIN] MAX_B61   ||
/** @brief Canonical lowercase hex alphabet literal & Seal V2 prefix string hoisted into O.3.2. */                   // | || [O.3.2] DOC_STR ||
#define OMNI_SEAL_HEX_LOWER_DIGITS "0123456789abcdef"                                                                // | || [PIN] HEX_DIG   ||
#define OMNI_SEAL_V2_PREFIX_STR "OMNI-SEAL-V2:"                                                                      // | || [PIN] V2_PFX    ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x02CD). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_SEAL_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                        // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x02CD). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_SEAL_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                              // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x02D1). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_SEAL_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                             // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x02CE). */                            // | || [O.3.2] DOC_BNL ||
#define OMNI_SEAL_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                  // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x02D1). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_SEAL_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                     // | || [PIN] HI_MD_1F  ||
/** @brief Invalid reject_zero_digest boolean probe (2 > 1) -> -1:ROLLBACK (0x02D1). */                              // | || [O.3.2] DOC_BZ  ||
#define OMNI_SEAL_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                           // | || [PIN] BAD_BOOL  ||
/** @brief Narrowed valid mode mask (0x0B = SHA256|CT_CMP|NULL_LOCK) -> 0:AWAIT (0x02D3). */                         // | || [O.3.2] DOC_NRW ||
#define OMNI_SEAL_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                        // | || [PIN] NRW_0B    ||
/** @brief Canary sentinel tag (0x5EA1CA4AU) proving zero mutation on faulted sinks. */                              // | || [O.3.2] DOC_CNY ||
#define OMNI_SEAL_CANARY_TAG ((uint16_t)OMNI_U_CONST(0x5EA1))                                                        // | || [PIN] CANARY    ||
/** @brief NIST FIPS 180-4 SHA-256 empty "" check digest (64 lower-hex chars). */                                    // | || [O.3.2] DOC_V00 ||
#define OMNI_SHA256_VEC_EMPTY "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"                   // ==| || [PIN] VEC_EMP   ||
/** @brief NIST FIPS 180-4 SHA-256 "abc" check digest (64 lower-hex chars). */                                       // | || [O.3.2] DOC_VAB ||
#define OMNI_SHA256_VEC_ABC "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"                     // ==| || [PIN] VEC_ABC   ||
/** @brief NIST FIPS 180-4 SHA-256 56B two-block test input & expected digest. */                                    // | || [O.3.2] DOC_V56 ||
#define OMNI_SHA256_MSG_56B "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"                               // | || [PIN] MSG_56B   ||
#define OMNI_SHA256_VEC_56B "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"                     // ==| || [PIN] VEC_56B   ||
/** @brief RFC 4231 Test Case 2 HMAC-SHA256 key, message & expected 64-char hex digest. */                           // | || [O.3.2] DOC_HM2 ||
#define OMNI_HMAC_SHA256_KEY_JEFE "Jefe"                                                                             // | || [PIN] HM_KEY2   ||
#define OMNI_HMAC_SHA256_MSG_JEFE "what do ya want for nothing?"                                                     // | || [PIN] HM_MSG2   ||
#define OMNI_HMAC_SHA256_VEC_JEFE "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"               // ==| || [PIN] HM_VEC2   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Seal Policy Clamps & 112B/32B/48B/8B/20B Twin-Rail PODs | Z=0 FALLBACK ]------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 2 Leaf 2 valves & defines SHA-256, Seal V2 & Flight Card PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & reject_zero_digest tunable inside O.3 walls with zero-pad C/Rust ABI parity.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/zero-reject; O.4.3 emits enums, SHA-256/V2 & 8B/20B PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_SEAL_HAS_GEN_CONFIG 1                                                                                   // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SEAL_HAS_GEN_CONFIG                                                                                     // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_SEAL_HAS_GEN_CONFIG 0                                                                                   // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2D Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_SEAL_HAS_GEN_CONFIG                                                         // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_SEAL_DEF_MODE_MASK) && defined(OMNI_SEAL_DEF_MODE_HEX)                                             // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_SEAL_DEF_MODE_HEX to mode mask valve. */                       // | || [O.4.1] DOC_BHX ||
#define OMNI_SEAL_DEF_MODE_MASK OMNI_SEAL_DEF_MODE_HEX                                                               // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_SEAL_DEF_MODE_MASK) && defined(OMNI_SEAL_DEF_MODE)                                                 // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_SEAL_DEF_MODE into DEF_MODE_MASK valve. */                                     // | || [O.4.1] DOC_BRM ||
#define OMNI_SEAL_DEF_MODE_MASK OMNI_SEAL_DEF_MODE                                                                   // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_SEAL_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                              // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_SEAL_CFG_INJECTED 1                                                                                     // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SEAL_DEF_MODE_MASK) || defined(OMNI_SEAL_REJECT_ZERO_DIGEST)                                      // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or REJECT_ZERO_DIGEST was set. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_SEAL_CFG_INJECTED 1                                                                                     // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 Seal fallback defaults apply. */                       // | || [O.4.1] DOC_IN0 ||
#define OMNI_SEAL_CFG_INJECTED 0                                                                                     // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Seal Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_SEAL_DEF_MODE_MASK                                                                                      // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_SEAL_DEF_MODE_MASK OMNI_SEAL_MODE_ALL                                                                   // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_SEAL_DEF_MODE_MASK */                                                                                 // | || [O.4.2] END_MOD ||
#ifndef OMNI_SEAL_REJECT_ZERO_DIGEST                                                                                 // | || [O.4.2] IF_ZRO  ||
/** @brief Quarantined zero-digest/payload rejection latch (default 1 = fail-closed HALT). */                        // | || [O.4.2] DOC_ZRO ||
#define OMNI_SEAL_REJECT_ZERO_DIGEST OMNI_SEAL_FLAG_ON                                                               // | || [DFLT] ZRO=1    ||
#endif /* OMNI_SEAL_REJECT_ZERO_DIGEST */                                                                            // | || [O.4.2] END_ZRO ||
#if (OMNI_SEAL_DEF_MODE_MASK > OMNI_SEAL_MODE_ALL)                                                                   // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_SEAL_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                               // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_SEAL_DEF_MODE_MASK & OMNI_SEAL_MODE_NULL_LOCK) != OMNI_SEAL_MODE_NULL_LOCK)                               // | || [O.4.2] CLM_NLK ||
#error "O.4 OMNI_SEAL_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_SEAL_MODE_NULL_LOCK (0x08)"                        // | || [O.4.2] ERR_NLK ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if (OMNI_SEAL_REJECT_ZERO_DIGEST < OMNI_SEAL_FLAG_OFF)                                                              // | || [O.4.2] CLM_ZR0 ||
#error "O.4 OMNI_SEAL_REJECT_ZERO_DIGEST fell below O.3 floor (0)"                                                   // | || [O.4.2] ERR_ZR0 ||
#endif                                                                                                               // | || [O.4.2] END_CZ0 ||
#if (OMNI_SEAL_REJECT_ZERO_DIGEST > OMNI_SEAL_FLAG_ON)                                                               // | || [O.4.2] CLM_ZR1 ||
#error "O.4 OMNI_SEAL_REJECT_ZERO_DIGEST exceeded O.3 ceiling (1)"                                                   // | || [O.4.2] ERR_ZR1 ||
#endif                                                                                                               // | || [O.4.2] END_CZR ||
// || | ---[ O.4.3: Twin-Rail Enums, 112B SHA-256 Ctx, 32B Digest, 48B Seal V2 POD & 8B/20B Cards ]-------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_seal_source {                                                                                  // | || [O.4.3] EN_SRC  ||
  OMNI_SEAL_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                     // | || [O.4.3] SRC_FLB ||
  OMNI_SEAL_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                 // | || [O.4.3] SRC_CFG ||
  OMNI_SEAL_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                      // | || [O.4.3] SRC_DAT ||
  OMNI_SEAL_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                     // | || [O.4.3] SRC_CFD ||
} omnicode_seal_source_t;                                                                                            // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 2D Leaf 2 SHA-256 & Seal V2 (+1/0/-1/-2). */                      // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_seal_status {                                                                                  // | || [O.4.3] EN_ST   ||
  OMNI_SEAL_PROCEED = 1,   /**< +1:PROCEED: SHA-256/CT/Seal V2 verified & baton 0x07 ok. */                          // | || [+1] PROCEED    ||
  OMNI_SEAL_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x02D3). */                          // | || [0] AWAIT       ||
  OMNI_SEAL_ROLLBACK = -1, /**< -1:ROLLBACK: CRC/CT/format/cap/null-ptr reject (0x02CF..D2). */                      // | || [-1] ROLLBACK   ||
  OMNI_SEAL_HALT = -2      /**< NULL:HALT (-2): Void rev, zero payload or NULL_LOCK (02CD..CE). */                   // | || [NULL] HALT     ||
} omnicode_seal_status_t;                                                                                            // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_seal_cpi_signal {                                                                              // | || [O.4.3] EN_CPI  ||
  OMNI_SEAL_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 2 SHA-256 & Seal V2 ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_SEAL_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config or narrowed mode. */                     // | || [0] CPI_CATCH   ||
  OMNI_SEAL_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary throw on CRC/CT/format error. */                         // | || [-1] CPI_THROW  ||
  OMNI_SEAL_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/zero/seal breach. */                   // | || [NULL] CPI_TRIP ||
} omnicode_seal_cpi_signal_t;                                                                                        // | || [O.4.3] END_CPI ||
/** @brief Stack-only 112B POD streaming FIPS 180-4 SHA-256 context (8B align, 0 pad). */                            // | || [O.4.3] DOC_CTX ||
typedef struct omnicode_sha256_ctx {                                                                                 // | || [O.4.3] STR_CTX ||
  uint32_t state[OMNI_SHA256_STATE_WORDS];  /**< Running 8-word SHA-256 state (bytes 0..31). */                      // | || [POD] STATE_32B ||
  uint64_t total_bytes;                     /**< Cumulative input byte length (bytes 32..39). */                     // | || [POD] TOT_8B    ||
  uint8_t block[OMNI_SHA256_BLOCK_BYTES];   /**< Pending partial 64B input block (bytes 40..103). */                 // | || [POD] BLK_64B   ||
  uint8_t block_len;                        /**< Pending byte count [0..63] (byte 104). */                           // | || [POD] BLEN_1B   ||
  uint8_t finalized;                        /**< Finalized trap (0=open, 1=done, byte 105). */                       // | || [POD] FIN_1B    ||
  uint16_t magic;                           /**< Init magic 0x5348 (bytes 106..107). */                              // | || [POD] MAG_2B    ||
  uint32_t reserved;                        /**< Explicit zero-pad ABI tail (bytes 108..111). */                     // | || [POD] RSV_4B    ||
} omnicode_sha256_ctx_t;                                                                                           // ==| || [POD] END_CTX   ||
/** @brief Stack-only 32B POD binary FIPS 180-4 SHA-256 digest (1B align, 0 pad). */                                 // | || [O.4.3] DOC_DIG ||
typedef struct omnicode_sha256_digest {                                                                              // | || [O.4.3] STR_DIG ||
  uint8_t bytes[OMNI_SHA256_DIGEST_BYTES];  /**< Raw 32-byte big-endian SHA-256 digest (0..31). */                   // | || [POD] DIG_32B   ||
} omnicode_sha256_digest_t;                                                                                        // ==| || [POD] END_DIG   ||
/** @brief Stack-only 48B POD binary ALGO-02 OMNI-SEAL-V2 payload (4B align, 0 pad). */                              // | || [O.4.3] DOC_V2  ||
typedef struct omnicode_seal_v2_pod {                                                                                // | || [O.4.3] STR_V2  ||
  uint32_t magic;                               /**< Magic OMNI_SEAL_V2_MAGIC 0x534C5632 (0..3). */                  // | || [POD] V2_MAG    ||
  uint8_t polarity;                             /**< Polarity (1='O' open, 2='C' close, byte 4). */                  // | || [POD] V2_POL    ||
  uint8_t version;                              /**< Wire format version pinned at 2 (byte 5). */                    // | || [POD] V2_VER    ||
  uint16_t flags;                               /**< Reserved flags pinned at 0 (bytes 6..7). */                     // | || [POD] V2_FLG    ||
  uint8_t witness[OMNI_SEAL_V2_WITNESS_BYTES];  /**< 12B witness prefix (24 hex, bytes 8..19). */                    // | || [POD] V2_WIT    ||
  uint8_t cipher[OMNI_SEAL_V2_CIPHER_BYTES];    /**< 24-byte HMAC96/cipher body (48 hex, 20..43). */                 // | || [POD] V2_CIP    ||
  uint32_t crc32_guard;                         /**< IEEE CRC-32 over 36B payload (bytes 44..47). */                 // | || [POD] V2_CRC    ||
} omnicode_seal_v2_pod_t;                                                                                          // ==| || [POD] END_V2    ||
/** @brief Stack-only 8B POD Leaf 2 Seal policy card (2B align, 0 pad, #[repr(C)] ready). */                         // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_seal_cfg {                                                                                   // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;      /**< Interface rev pinned at REV=5 (bytes 0..1). */                                   // | || [POD] REV       ||
  uint8_t mode_mask;           /**< Mode lane mask (0x08..0x0F; bit 3 NULL_LOCK, byte 2). */                         // | || [POD] MODE_MSK  ||
  uint8_t reject_zero_digest;  /**< Reject all-zero digest/V2 payload (0|1; default 1, byte 3). */                   // | || [POD] REJ_ZRO   ||
  uint8_t seal_v2_len;         /**< Canonical V2 ASCII wire length pinned at 88 (byte 4). */                         // | || [POD] V2_LEN    ||
  uint8_t digest_bytes;        /**< Canonical SHA-256 digest width pinned at 32 (byte 5). */                         // | || [POD] DIG_B     ||
  uint8_t leaf_bit;            /**< Floor 2D Leaf 2 DAG bit pinned at 0x04 (byte 6). */                              // | || [POD] LEAF_BT   ||
  uint8_t reserved_pad;        /**< Zero-initialized ABI pad byte (must stay 0, byte 7). */                          // | || [POD] PAD_ZERO  ||
} omnicode_seal_cfg_t;                                                                                             // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 SHA-256/Seal V2 posture & 0x07 baton. */                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_seal_flight_card {                                                                           // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;      /**< Interface rev (OMNI_SEAL_INTERFACE_REV=5, bytes 0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t mode_mask;          /**< Resolved operational lane mask (0x08..0x0F, bytes 4..5). */                      // | || [FC] MODE_MSK   ||
  uint8_t reject_zero_digest;  /**< Resolved reject_zero_digest flag (0/1, byte 6). */                               // | || [FC] REJ_ZRO    ||
  uint8_t seal_v2_len;         /**< Verified V2 ASCII wire length (88, byte 7). */                                   // | || [FC] V2_LEN     ||
  uint8_t source;              /**< Provenance omnicode_seal_source_t (0..3, byte 8). */                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;           /**< Commit latch (1=pass_on/rest, 0=refused/locked, byte 9). */                      // | || [FC] COMMIT_OK  ||
  uint8_t reserved_pad0;       /**< Explicit ABI pad byte 0 (must stay 0, byte 10). */                               // | || [FC] PAD_0      ||
  uint8_t reserved_pad1;       /**< Explicit ABI pad byte 1 (must stay 0, byte 11). */                               // | || [FC] PAD_1      ||
  int8_t sec1_verify;          /**< Block 4 A.1 static & crc.h (0x03) verdict {-2,+1} (byte 12). */                  // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;        /**< Block 4 A.2 NIST SHA-256/CT/V2 & fault verdict (byte 13). */                     // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;           /**< Block 4 A.3 4-Signal Quad triad gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;          /**< Block 4 A.4 baton 0x07 emergence verdict (byte 15). */                           // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;            /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                   // | || [FC] MACRO_CPI  ||
  int8_t micro_si;             /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                      // | || [FC] MICRO_SI   ||
  int8_t final_t4;             /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                 // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;          /**< Cumulative Floor 2D baton (0x07 on commit_ok=1, byte 19). */                     // | || [FC] BATON_MSK  ||
} omnicode_seal_flight_card_t;                                                                                     // ==| || [FC] END_FC     ||
/** @brief Default compiled 8B Leaf 2 policy card fields avoiding backslash continuations. */                        // | || [O.4.3] DOC_DF  ||
#define OMNI_SEAL_DF_HI ((uint16_t)OMNI_SEAL_INTERFACE_REV), ((uint8_t)OMNI_SEAL_DEF_MODE_MASK)                      // | || [O.4.3] DF_HI   ||
#define OMNI_SEAL_DF_MD ((uint8_t)OMNI_SEAL_REJECT_ZERO_DIGEST), ((uint8_t)OMNI_SEAL_V2_ASCII_BYTES)                 // | || [O.4.3] DF_MD   ||
#define OMNI_SEAL_DF_LO ((uint8_t)OMNI_SHA256_DIGEST_BYTES), ((uint8_t)OMNI_SEAL_LEAF_BIT), 0U                       // | || [O.4.3] DF_LO   ||
/** @brief Compiled active Leaf 2 Seal policy POD initializer (O.4.1/O.4.2). */                                      // | || [O.4.3] DOC_DC  ||
#define OMNI_SEAL_DEFAULT_CFG {OMNI_SEAL_DF_HI, OMNI_SEAL_DF_MD, OMNI_SEAL_DF_LO}                                    // | || [O.4.3] DFLT_CF ||
/** @brief Pure baseline survival fallback Leaf 2 policy card pinned directly to O.3 rails. */                       // | || [O.4.3] DOC_FB  ||
#define OMNI_SEAL_FB_HI ((uint16_t)OMNI_SEAL_INTERFACE_REV), ((uint8_t)OMNI_SEAL_MODE_ALL)                           // | || [O.4.3] FB_HI   ||
#define OMNI_SEAL_FB_MD ((uint8_t)OMNI_SEAL_FLAG_ON), ((uint8_t)OMNI_SEAL_V2_ASCII_BYTES)                            // | || [O.4.3] FB_MD   ||
#define OMNI_SEAL_FALLBACK_CFG {OMNI_SEAL_FB_HI, OMNI_SEAL_FB_MD, OMNI_SEAL_DF_LO}                                   // | || [O.4.3] FLBK_CF ||
/** @brief Return active compiled 8B Leaf 2 Seal policy card. */                                                     // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_seal_cfg_t omni_seal_default_cfg(void) OMNI_NOEXCEPT {                         // | || [O.4.3] FN_DCF  ||
  const omnicode_seal_cfg_t c = OMNI_SEAL_DEFAULT_CFG;                                                               // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure O.3 survival fallback 8B Leaf 2 Seal policy card. */                                          // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_seal_cfg_t omni_seal_fallback_cfg(void) OMNI_NOEXCEPT {                        // | || [O.4.3] FN_FCF  ||
  const omnicode_seal_cfg_t c = OMNI_SEAL_FALLBACK_CFG;                                                              // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SV  ||
omni_seal_source_is_valid(omnicode_seal_source_t src) OMNI_NOEXCEPT {                                                // | || [O.4.3] FN_SV   ||
  return (unsigned int)src <= (unsigned int)OMNI_SEAL_SRC_CONFIG_DATA;                                             // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SF  ||
omni_seal_source_is_fallback(omnicode_seal_source_t src) OMNI_NOEXCEPT {                                             // | || [O.4.3] FN_SF   ||
  return src == OMNI_SEAL_SRC_FALLBACK;                                                                            // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SC  ||
omni_seal_source_has_config(omnicode_seal_source_t src) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SC   ||
  return omni_seal_source_is_valid(src)                                                                              // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_SEAL_SRC_CONFIG) != 0U);                                         // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SD  ||
omni_seal_source_has_data(omnicode_seal_source_t src) OMNI_NOEXCEPT {                                                // | || [O.4.3] FN_SD   ||
  return omni_seal_source_is_valid(src)                                                                              // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_SEAL_SRC_DATA) != 0U);                                           // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns arbitrary bytes into FIPS SHA-256 digests, checks secrets without leaking timing,: || [O.5] HUMAN     ||
// ||   :   and converts Track 7's 88-char V2 scripture seals into compact CRC-protected 48-byte binary structures.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Hoists FIPS 180-4 IV/K[64] & shifts cleanly, mounts bits.h/bytes.h +    : || [O.5] ENGINE    ||
// ||   :   crc.h (0x03) upstream, and locks 112B ctx, 32B digest, 48B V2 POD, 8B cfg & 20B card for 0x07 completion.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Intake corridor settled (Floor 2D Leaf 2 SHA-256/CT/Seal V2); yielding across OPENING --> BODY.               : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | FIPS SHA-256, CT Compare & Seal V2 Engine | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] SHA-256 | [B.2] CT Compare | [B.3] 88B V2 Bridge | [B.4] Policy | [B.5] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Engine Cog Map (class=c_header | B.0 -> B.1..B.4 -> B.5) | Z=0 MAP ]------------------+ || [B.0] ORG CHART ||
// || | - [class]  c_header             : Pure freestanding inline SHA-256, CT equality & 88B Seal V2 bridge (0 heap).  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   SHA-256      : FIPS 180-4 compress, init/update/finalize, single-shot, hex64 & is_zero.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> CT Compare   : Constant-time memeq, digest & Seal V2 POD compare dogfooding bytes.h.         | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Seal V2 Wire : 88B OMNI-SEAL-V2 <-> 48B IEEE CRC-guarded POD parse/format/verify bridge.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Policy Core  : T4 meet-lattice, 0x02CD..0x02D3 validator & 1x provenance resolver.           | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   WHY/Contract : Dual-audience WHY & @body_contract yielding cleanly to Block 4 QA bench.      | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] FIPS 180-4 SHA-256 Compression, Streaming, Hex64 & Zero Check | Z=0 SHA256 ]------------------+ || [B.1] SHA256    ||
// || | DOC: WHAT - Implements FIPS 180-4 SHA-256 over prelude/bits.h & bytes.h with zero-scrubbed stack schedules.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 0 native cryptographic integrity without libc/OpenSSL and scrubs temp schedules clean.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 runs 64-round compression + streaming ctx; B.1.2 exports single-shot, lower-hex64 & is_zero.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: FIPS 180-4 Compression Kernel & Streaming Init/Update/Finalize ]----------------------------------- | || [B.1.1] CORE    ||
/** @brief Internal lowercase hex encoder dogfooding prelude/bytes.h omni_hex_encode_bytes_lower. */                 // | || [B.1.1] DOC_HE  ||
static inline void omni_seal_encode_hex_lower_(                                                                      // | || [B.1.1] FN_HE1  ||
    const uint8_t *src, size_t nbytes, char *dst) OMNI_NOEXCEPT {                                                    // | || [B.1.1] FN_HE2  ||
  if (omni_hex_encode_bytes_lower(src, nbytes, dst, nbytes * (size_t)OMNI_SEAL_HEX_PAIR)                             // | || [B.1.1] HE_WR1  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.1.1] HE_WR2  ||
    return;                                                                                                          // | || [B.1.1] HE_RET  ||
  }                                                                                                                  // | || [B.1.1] HE_EWR  ||
}                                                                                                                    // | || [B.1.1] END_HE  ||
/** @brief Internal strict lowercase hex decoder dogfooding prelude/bytes.h bulk CT decoder. */                      // | || [B.1.1] DOC_HD2 ||
OMNI_NODISCARD static inline bool omni_seal_decode_hex_lower_(                                                       // | || [B.1.1] FN_H2A  ||
    const char *src, size_t nbytes, uint8_t *dst) OMNI_NOEXCEPT {                                                    // | || [B.1.1] FN_H2B  ||
  return omni_hex_decode_bytes_lower(src, nbytes * (size_t)OMNI_SEAL_HEX_PAIR, dst, nbytes)                          // | || [B.1.1] H2_WR   ||
      == OMNI_BYTES_PROCEED;                                                                                       // ==| || [B.1.1] H2_OK   ||
}                                                                                                                    // | || [B.1.1] END_H2  ||
/** @brief Internal FIPS 180-4 SHA-256 64-round block compression with stack schedule zero-scrub. */                 // | || [B.1.1] DOC_CMP ||
static inline void omni_sha256_compress_(                                                                            // | || [B.1.1] FN_CMP1 ||
    uint32_t state[OMNI_SHA256_STATE_WORDS],                                                                         // | || [B.1.1] FN_CMP2 ||
    const uint8_t block[OMNI_SHA256_BLOCK_BYTES]) OMNI_NOEXCEPT {                                                    // | || [B.1.1] FN_CMP3 ||
  static const uint32_t k_rnd[OMNI_SHA256_ROUNDS] = OMNI_SHA256_K_INIT;                                              // | || [B.1.1] CMP_K   ||
  uint32_t w[OMNI_SHA256_ROUNDS];                                                                                    // | || [B.1.1] CMP_W   ||
  uint32_t a = state[OMNI_SHA256_ST_IDX0];                                                                           // | || [B.1.1] CMP_A   ||
  uint32_t b = state[OMNI_SHA256_ST_IDX1];                                                                           // | || [B.1.1] CMP_B   ||
  uint32_t c = state[OMNI_SHA256_ST_IDX2];                                                                           // | || [B.1.1] CMP_C   ||
  uint32_t d = state[OMNI_SHA256_ST_IDX3];                                                                           // | || [B.1.1] CMP_D   ||
  uint32_t e = state[OMNI_SHA256_ST_IDX4];                                                                           // | || [B.1.1] CMP_E   ||
  uint32_t f = state[OMNI_SHA256_ST_IDX5];                                                                           // | || [B.1.1] CMP_F   ||
  uint32_t g = state[OMNI_SHA256_ST_IDX6];                                                                           // | || [B.1.1] CMP_G   ||
  uint32_t h = state[OMNI_SHA256_ST_IDX7];                                                                           // | || [B.1.1] CMP_H   ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] CMP_I   ||
  for (i = 0U; i < (size_t)OMNI_SHA256_MSG_WORDS; ++i) {                                                             // | || [B.1.1] LD_LP   ||
    w[i] = omni_load_be32_unaligned(block + (i * (size_t)OMNI_SHA256_WORD_BYTES));                                   // | || [B.1.1] LD_W    ||
  }                                                                                                                  // | || [B.1.1] LD_ELP  ||
  for (i = (size_t)OMNI_SHA256_MSG_WORDS; i < (size_t)OMNI_SHA256_ROUNDS; ++i) {                                     // | || [B.1.1] EX_LP   ||
    const uint32_t w15 = w[i - (size_t)OMNI_SHA256_LAG_W15];                                                         // | || [B.1.1] EX_W15  ||
    const uint32_t w02 = w[i - (size_t)OMNI_SHA256_LAG_W02];                                                         // | || [B.1.1] EX_W02  ||
    const uint32_t s0 = omni_rotr32(w15, (uint8_t)OMNI_SHA256_ROT_S0A)                                               // | || [B.1.1] EX_S0A  ||
        ^ omni_rotr32(w15, (uint8_t)OMNI_SHA256_ROT_S0B) ^ (w15 >> (uint8_t)OMNI_SHA256_SHR_S0C);                    // | || [B.1.1] EX_S0B  ||
    const uint32_t s1 = omni_rotr32(w02, (uint8_t)OMNI_SHA256_ROT_S1A)                                               // | || [B.1.1] EX_S1A  ||
        ^ omni_rotr32(w02, (uint8_t)OMNI_SHA256_ROT_S1B) ^ (w02 >> (uint8_t)OMNI_SHA256_SHR_S1C);                    // | || [B.1.1] EX_S1B  ||
    w[i] = w[i - (size_t)OMNI_SHA256_LAG_W16] + s0 + w[i - (size_t)OMNI_SHA256_LAG_W07] + s1;                        // | || [B.1.1] EX_WR   ||
  }                                                                                                                  // | || [B.1.1] EX_ELP  ||
  for (i = 0U; i < (size_t)OMNI_SHA256_ROUNDS; ++i) {                                                                // | || [B.1.1] RN_LP   ||
    const size_t ri = omni_index_nospec(i, (size_t)OMNI_SHA256_ROUNDS);                                              // | || [B.1.1] RN_RI   ||
    const uint32_t big_s1 = omni_rotr32(e, (uint8_t)OMNI_SHA256_ROT_E0)                                              // | || [B.1.1] RN_S1A  ||
        ^ omni_rotr32(e, (uint8_t)OMNI_SHA256_ROT_E1) ^ omni_rotr32(e, (uint8_t)OMNI_SHA256_ROT_E2);                 // | || [B.1.1] RN_S1B  ||
    const uint32_t ch = (e & f) ^ ((~e) & g);                                                                        // | || [B.1.1] RN_CH   ||
    const uint32_t t1 = h + big_s1 + ch + k_rnd[ri] + w[ri];                                                         // | || [B.1.1] RN_T1   ||
    const uint32_t big_s0 = omni_rotr32(a, (uint8_t)OMNI_SHA256_ROT_A0)                                              // | || [B.1.1] RN_S0A  ||
        ^ omni_rotr32(a, (uint8_t)OMNI_SHA256_ROT_A1) ^ omni_rotr32(a, (uint8_t)OMNI_SHA256_ROT_A2);                 // | || [B.1.1] RN_S0B  ||
    const uint32_t maj = (a & b) ^ (a & c) ^ (b & c);                                                                // | || [B.1.1] RN_MAJ  ||
    const uint32_t t2 = big_s0 + maj;                                                                                // | || [B.1.1] RN_T2   ||
    h = g;                                                                                                           // | || [B.1.1] RN_H    ||
    g = f;                                                                                                           // | || [B.1.1] RN_G    ||
    f = e;                                                                                                           // | || [B.1.1] RN_F    ||
    e = d + t1;                                                                                                      // | || [B.1.1] RN_E    ||
    d = c;                                                                                                           // | || [B.1.1] RN_D    ||
    c = b;                                                                                                           // | || [B.1.1] RN_C    ||
    b = a;                                                                                                           // | || [B.1.1] RN_B    ||
    a = t1 + t2;                                                                                                     // | || [B.1.1] RN_A    ||
  }                                                                                                                  // | || [B.1.1] RN_ELP  ||
  state[OMNI_SHA256_ST_IDX0] += a;                                                                                   // | || [B.1.1] AD_0    ||
  state[OMNI_SHA256_ST_IDX1] += b;                                                                                   // | || [B.1.1] AD_1    ||
  state[OMNI_SHA256_ST_IDX2] += c;                                                                                   // | || [B.1.1] AD_2    ||
  state[OMNI_SHA256_ST_IDX3] += d;                                                                                   // | || [B.1.1] AD_3    ||
  state[OMNI_SHA256_ST_IDX4] += e;                                                                                   // | || [B.1.1] AD_4    ||
  state[OMNI_SHA256_ST_IDX5] += f;                                                                                   // | || [B.1.1] AD_5    ||
  state[OMNI_SHA256_ST_IDX6] += g;                                                                                   // | || [B.1.1] AD_6    ||
  state[OMNI_SHA256_ST_IDX7] += h;                                                                                   // | || [B.1.1] AD_7    ||
  omni_memzero_fixed(w, sizeof(w));                                                                                  // | || [B.1.1] SCRUB_W ||
}                                                                                                                    // | || [B.1.1] END_CMP ||
/** @brief Volatile-scrub an entire 112B SHA-256 context including state, buffer & magic. */                         // | || [B.1.1] DOC_SCR ||
static inline void omni_sha256_ctx_scrub(omnicode_sha256_ctx_t *ctx) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_SCR  ||
  if (ctx == OMNI_NULL) { return; }                                                                                  // | || [B.1.1] SCR_NUL ||
  omni_memzero_fixed(ctx, sizeof(*ctx));                                                                             // | || [B.1.1] SCR_ZRO ||
}                                                                                                                    // | || [B.1.1] END_SCR ||
/** @brief Initialize a 112B streaming SHA-256 context to FIPS 180-4 H0 IV & magic 0x5348. */                        // | || [B.1.1] DOC_INI ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_init(                                             // | || [B.1.1] FN_INI  ||
    omnicode_sha256_ctx_t *ctx) OMNI_NOEXCEPT {                                                                      // | || [B.1.1] ARG_INI ||
  static const uint32_t k_h0[OMNI_SHA256_STATE_WORDS] = OMNI_SHA256_H0_INIT;                                         // | || [B.1.1] INI_H0  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] INI_I   ||
  if (ctx == OMNI_NULL) {                                                                                            // | || [B.1.1] INI_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.1] INI_RBK ||
  }                                                                                                                  // | || [B.1.1] INI_ENL ||
  for (i = 0U; i < (size_t)OMNI_SHA256_STATE_WORDS; ++i) {                                                           // | || [B.1.1] INI_LP  ||
    const size_t hi = omni_index_nospec(i, (size_t)OMNI_SHA256_STATE_WORDS);                                         // | || [B.1.1] INI_HI  ||
    ctx->state[hi] = k_h0[hi];                                                                                       // | || [B.1.1] INI_ST  ||
  }                                                                                                                  // | || [B.1.1] INI_ELP ||
  ctx->total_bytes = 0U;                                                                                             // | || [B.1.1] INI_TOT ||
  omni_zero_bytes(ctx->block, sizeof(ctx->block));                                                                   // | || [B.1.1] INI_BLK ||
  ctx->block_len = 0U;                                                                                               // | || [B.1.1] INI_BLN ||
  ctx->finalized = 0U;                                                                                               // | || [B.1.1] INI_FIN ||
  ctx->magic = (uint16_t)OMNI_SHA256_CTX_MAGIC;                                                                      // | || [B.1.1] INI_MAG ||
  ctx->reserved = 0U;                                                                                                // | || [B.1.1] INI_RSV ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.1.1] INI_OK  ||
}                                                                                                                    // | || [B.1.1] END_INI ||
/** @brief Stream arbitrary byte slice into open 112B SHA-256 context (0x02D2 on uninit/fin). */                     // | || [B.1.1] DOC_UPD ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_update(                                           // | || [B.1.1] FN_UPD1 ||
    omnicode_sha256_ctx_t *ctx, const void *data, size_t len) OMNI_NOEXCEPT {                                        // | || [B.1.1] FN_UPD2 ||
  const uint8_t *p = (const uint8_t *)data;                                                                          // | || [B.1.1] UPD_P   ||
  uint64_t next_tot = 0U;                                                                                            // | || [B.1.1] UPD_NXT ||
  size_t rem = len;                                                                                                  // | || [B.1.1] UPD_REM ||
  if ((ctx == OMNI_NULL) || (ctx->magic != (uint16_t)OMNI_SHA256_CTX_MAGIC)                                          // | || [B.1.1] UPD_BD1 ||
      || (ctx->finalized != 0U) || (ctx->block_len >= (uint8_t)OMNI_SHA256_BLOCK_BYTES)) {                           // | || [B.1.1] UPD_BD2 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.1] UPD_BRB ||
  }                                                                                                                  // | || [B.1.1] UPD_EBD ||
  if ((len > 0U) && (p == OMNI_NULL)) {                                                                              // | || [B.1.1] UPD_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.1] UPD_NRB ||
  }                                                                                                                  // | || [B.1.1] UPD_ENL ||
  if ((omni_add_u64_checked(ctx->total_bytes, (uint64_t)len, &next_tot) != OMNI_BITS_PROCEED)                        // | || [B.1.1] UPD_OV1 ||
      || (next_tot > OMNI_SHA256_MAX_BYTES)) {                                                                       // | || [B.1.1] UPD_OV2 ||
    omni_sha256_ctx_scrub(ctx);                                                                                      // | || [B.1.1] UPD_SCR ||
    ctx->finalized = 1U;                                                                                             // | || [B.1.1] UPD_MRK ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.1] UPD_ORB ||
  }                                                                                                                  // | || [B.1.1] UPD_EOV ||
  ctx->total_bytes = next_tot;                                                                                       // | || [B.1.1] UPD_ADD ||
  while (rem > 0U) {                                                                                                 // | || [B.1.1] UPD_LP  ||
    if ((ctx->block_len == 0U) && (rem >= (size_t)OMNI_SHA256_BLOCK_BYTES)) {                                        // | || [B.1.1] UPD_FST ||
      omni_sha256_compress_(ctx->state, p);                                                                          // | || [B.1.1] UPD_FC  ||
      p += (size_t)OMNI_SHA256_BLOCK_BYTES;                                                                          // | || [B.1.1] UPD_FP  ||
      rem -= (size_t)OMNI_SHA256_BLOCK_BYTES;                                                                        // | || [B.1.1] UPD_FR  ||
    } else {                                                                                                         // | || [B.1.1] UPD_EL  ||
      const size_t space = (size_t)OMNI_SHA256_BLOCK_BYTES - (size_t)ctx->block_len;                                 // | || [B.1.1] UPD_SPC ||
      const size_t take = (rem < space) ? rem : space;                                                               // | || [B.1.1] UPD_TAK ||
      if (omni_memcpy_bytes(ctx->block + (size_t)ctx->block_len, p, take) != OMNI_BYTES_PROCEED) {                   // | || [B.1.1] UPD_CP  ||
        return OMNI_SEAL_ROLLBACK;                                                                                   // | || [B.1.1] UPD_CRB ||
      }                                                                                                              // | || [B.1.1] UPD_ECP ||
      ctx->block_len = (uint8_t)(ctx->block_len + (uint8_t)take);                                                    // | || [B.1.1] UPD_BI  ||
      p += take;                                                                                                     // | || [B.1.1] UPD_PI  ||
      rem -= take;                                                                                                   // | || [B.1.1] UPD_RI  ||
      if (ctx->block_len == (uint8_t)OMNI_SHA256_BLOCK_BYTES) {                                                      // | || [B.1.1] UPD_FL  ||
        omni_sha256_compress_(ctx->state, ctx->block);                                                               // | || [B.1.1] UPD_CM  ||
        ctx->block_len = 0U;                                                                                         // | || [B.1.1] UPD_Z0  ||
      }                                                                                                              // | || [B.1.1] UPD_EFL ||
    }                                                                                                                // | || [B.1.1] UPD_EIF ||
  }                                                                                                                  // | || [B.1.1] UPD_ELP ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.1.1] UPD_OK  ||
}                                                                                                                    // | || [B.1.1] END_UPD ||
/** @brief Finalize open 112B SHA-256 context once, emit 32B digest & volatile-scrub full ctx. */                    // | || [B.1.1] DOC_FIN ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_finalize(                                         // | || [B.1.1] FN_FIN1 ||
    omnicode_sha256_ctx_t *ctx, omnicode_sha256_digest_t *out_digest) OMNI_NOEXCEPT {                                // | || [B.1.1] FN_FIN2 ||
  uint64_t bit_len = 0U;                                                                                             // | || [B.1.1] FIN_BL  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] FIN_I   ||
  if ((ctx == OMNI_NULL) || (out_digest == OMNI_NULL)                                                                // | || [B.1.1] FIN_BD0 ||
      || (ctx->magic != (uint16_t)OMNI_SHA256_CTX_MAGIC)                                                             // | || [B.1.1] FIN_BD1 ||
      || (ctx->finalized != 0U) || (ctx->block_len >= (uint8_t)OMNI_SHA256_BLOCK_BYTES)) {                           // | || [B.1.1] FIN_BD2 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.1] FIN_RBK ||
  }                                                                                                                  // | || [B.1.1] FIN_EBD ||
  bit_len = ctx->total_bytes << (unsigned int)OMNI_SHA256_BIT_SHIFT;                                                 // | || [B.1.1] FIN_SH  ||
  ctx->block[ctx->block_len] = (uint8_t)OMNI_SHA256_PAD_MARK;                                                        // | || [B.1.1] FIN_80  ||
  ctx->block_len = (uint8_t)(ctx->block_len + 1U);                                                                   // | || [B.1.1] FIN_IN  ||
  if (ctx->block_len > (uint8_t)OMNI_SHA256_PAD_TAIL) {                                                              // | || [B.1.1] FIN_T1  ||
    omni_zero_bytes(ctx->block + (size_t)ctx->block_len,                                                             // | || [B.1.1] FIN_Z1A ||
        (size_t)OMNI_SHA256_BLOCK_BYTES - (size_t)ctx->block_len);                                                   // | || [B.1.1] FIN_Z1B ||
    omni_sha256_compress_(ctx->state, ctx->block);                                                                   // | || [B.1.1] FIN_C1  ||
    ctx->block_len = 0U;                                                                                             // | || [B.1.1] FIN_R0  ||
  }                                                                                                                  // | || [B.1.1] FIN_ET1 ||
  omni_zero_bytes(ctx->block + (size_t)ctx->block_len,                                                               // | || [B.1.1] FIN_Z2A ||
      (size_t)OMNI_SHA256_PAD_TAIL - (size_t)ctx->block_len);                                                        // | || [B.1.1] FIN_Z2B ||
  omni_store_be64_unaligned(ctx->block + (size_t)OMNI_SHA256_PAD_TAIL, bit_len);                                     // | || [B.1.1] FIN_LEN ||
  omni_sha256_compress_(ctx->state, ctx->block);                                                                     // | || [B.1.1] FIN_C2  ||
  for (i = 0U; i < (size_t)OMNI_SHA256_STATE_WORDS; ++i) {                                                           // | || [B.1.1] FIN_OUT ||
    omni_store_be32_unaligned(                                                                                       // | || [B.1.1] FIN_ST1 ||
        out_digest->bytes + (i * (size_t)OMNI_SHA256_WORD_BYTES), ctx->state[i]);                                    // | || [B.1.1] FIN_ST2 ||
  }                                                                                                                  // | || [B.1.1] FIN_EOU ||
  omni_sha256_ctx_scrub(ctx);                                                                                        // | || [B.1.1] FIN_SCR ||
  ctx->finalized = 1U;                                                                                               // | || [B.1.1] FIN_MRK ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.1.1] FIN_OK  ||
}                                                                                                                    // | || [B.1.1] END_FIN ||
// || | ---[ B.1.2: Single-Shot SHA-256, Lowercase Hex64 Codec & Constant-Time Zero Digest Check ]--------------------- | || [B.1.2] UTILITY ||
/** @brief Single-shot FIPS 180-4 SHA-256 digest with full stack context scrub before return. */                     // | || [B.1.2] DOC_BYT ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_bytes(                                            // | || [B.1.2] FN_BYT1 ||
    const void *data, size_t len, omnicode_sha256_digest_t *out_digest) OMNI_NOEXCEPT {                              // | || [B.1.2] FN_BYT2 ||
  omnicode_sha256_ctx_t ctx;                                                                                         // | || [B.1.2] BYT_CTX ||
  enum omnicode_seal_status st = OMNI_SEAL_ROLLBACK;                                                                 // | || [B.1.2] BYT_ST  ||
  if (out_digest == OMNI_NULL) {                                                                                     // | || [B.1.2] BYT_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] BYT_NRB ||
  }                                                                                                                  // | || [B.1.2] BYT_ENL ||
  st = omni_sha256_init(&ctx);                                                                                       // | || [B.1.2] BYT_INI ||
  if (st == OMNI_SEAL_PROCEED) {                                                                                     // | || [B.1.2] BYT_UIF ||
    st = omni_sha256_update(&ctx, data, len);                                                                        // | || [B.1.2] BYT_UPD ||
  }                                                                                                                  // | || [B.1.2] BYT_EUF ||
  if (st == OMNI_SEAL_PROCEED) {                                                                                     // | || [B.1.2] BYT_FIF ||
    st = omni_sha256_finalize(&ctx, out_digest);                                                                     // | || [B.1.2] BYT_FIN ||
  }                                                                                                                  // | || [B.1.2] BYT_EFF ||
  omni_memzero_fixed(&ctx, sizeof(ctx));                                                                             // | || [B.1.2] BYT_SCR ||
  return st;                                                                                                       // ==| || [B.1.2] BYT_RET ||
}                                                                                                                    // | || [B.1.2] END_BYT ||
/** @brief Encode 32B SHA-256 digest into 64 lowercase ASCII hex bytes (0x02D0 if cap < 64). */                      // | || [B.1.2] DOC_TOH ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_to_hex64(                                         // | || [B.1.2] FN_TOH1 ||
    const omnicode_sha256_digest_t *digest, char *out_hex, size_t out_cap) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_TOH2 ||
  if ((digest == OMNI_NULL) || (out_hex == OMNI_NULL)) {                                                             // | || [B.1.2] TOH_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] TOH_NRB ||
  }                                                                                                                  // | || [B.1.2] TOH_ENL ||
  if (out_cap < (size_t)OMNI_SHA256_HEX_BYTES) {                                                                     // | || [B.1.2] TOH_CAP ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] TOH_CRB ||
  }                                                                                                                  // | || [B.1.2] TOH_ECP ||
  omni_seal_encode_hex_lower_(digest->bytes, (size_t)OMNI_SHA256_DIGEST_BYTES, out_hex);                             // | || [B.1.2] TOH_ENC ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.1.2] TOH_OK  ||
}                                                                                                                    // | || [B.1.2] END_TOH ||
/** @brief Decode exact 64 lowercase ASCII hex bytes into 32B digest (rejects uppercase). */                         // | || [B.1.2] DOC_FRH ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_sha256_from_hex64(                                       // | || [B.1.2] FN_FRH1 ||
    const char *hex, size_t len, omnicode_sha256_digest_t *out_digest) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_FRH2 ||
  omnicode_sha256_digest_t tmp;                                                                                      // | || [B.1.2] FRH_TMP ||
  if ((hex == OMNI_NULL) || (out_digest == OMNI_NULL)) {                                                             // | || [B.1.2] FRH_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] FRH_NRB ||
  }                                                                                                                  // | || [B.1.2] FRH_ENL ||
  if (len != (size_t)OMNI_SHA256_HEX_BYTES) {                                                                        // | || [B.1.2] FRH_LEN ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] FRH_LRB ||
  }                                                                                                                  // | || [B.1.2] FRH_ELN ||
  if (!omni_seal_decode_hex_lower_(hex, (size_t)OMNI_SHA256_DIGEST_BYTES, tmp.bytes)) {                              // | || [B.1.2] FRH_DEC ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.1.2] FRH_SC1 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] FRH_DRB ||
  }                                                                                                                  // | || [B.1.2] FRH_EDC ||
  *out_digest = tmp;                                                                                                 // | || [B.1.2] FRH_WR  ||
  omni_memzero_fixed(&tmp, sizeof(tmp));                                                                             // | || [B.1.2] FRH_SC2 ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.1.2] FRH_OK  ||
}                                                                                                                    // | || [B.1.2] END_FRH ||
/** @brief Constant-time check returning true iff all 32B of digest are zero (bytes.h CT). */                        // | || [B.1.2] DOC_IZ  ||
OMNI_NODISCARD static inline bool omni_sha256_is_zero(                                                               // | || [B.1.2] FN_IZ   ||
    const omnicode_sha256_digest_t *digest) OMNI_NOEXCEPT {                                                          // | || [B.1.2] ARG_IZ  ||
  if (digest == OMNI_NULL) {                                                                                         // | || [B.1.2] IZ_NUL  ||
    return true;                                                                                                     // | || [B.1.2] IZ_NR   ||
  }                                                                                                                  // | || [B.1.2] IZ_ENL  ||
  return omni_ct_is_zero(digest->bytes, (size_t)OMNI_SHA256_DIGEST_BYTES);                                         // ==| || [B.1.2] IZ_RET  ||
}                                                                                                                    // | || [B.1.2] END_IZ  ||
/** @brief Stack-only FIPS 198-1 HMAC-SHA256 emitting 32B tag with full key/pad scrubbing. */                        // | || [B.1.2] DOC_HM  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_hmac_sha256(                                             // | || [B.1.2] FN_HM1  ||
    const void *key, size_t key_len, const void *msg, size_t msg_len,                                                // | || [B.1.2] FN_HM2  ||
    omnicode_sha256_digest_t *out_tag) OMNI_NOEXCEPT {                                                               // | || [B.1.2] FN_HM3  ||
  uint8_t k_pad[OMNI_SHA256_BLOCK_BYTES];                                                                            // | || [B.1.2] HM_KPAD ||
  uint8_t ipad[OMNI_SHA256_BLOCK_BYTES];                                                                             // | || [B.1.2] HM_IPAD ||
  uint8_t opad[OMNI_SHA256_BLOCK_BYTES];                                                                             // | || [B.1.2] HM_OPAD ||
  omnicode_sha256_digest_t inner;                                                                                    // | || [B.1.2] HM_INR  ||
  omnicode_sha256_ctx_t ctx;                                                                                         // | || [B.1.2] HM_CTX  ||
  enum omnicode_seal_status st = OMNI_SEAL_PROCEED;                                                                  // | || [B.1.2] HM_ST   ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] HM_I    ||
  if ((out_tag == OMNI_NULL) || ((key_len > 0U) && (key == OMNI_NULL))                                               // | || [B.1.2] HM_NL1  ||
      || ((msg_len > 0U) && (msg == OMNI_NULL))) {                                                                   // | || [B.1.2] HM_NL2  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] HM_NRB  ||
  }                                                                                                                  // | || [B.1.2] HM_ENL  ||
  omni_zero_bytes(k_pad, sizeof(k_pad));                                                                             // | || [B.1.2] HM_ZK   ||
  if (key_len > (size_t)OMNI_SHA256_BLOCK_BYTES) {                                                                   // | || [B.1.2] HM_KLG  ||
    st = omni_sha256_bytes(key, key_len, &inner);                                                                    // | || [B.1.2] HM_KHS  ||
    if (st == OMNI_SEAL_PROCEED) {                                                                                   // | || [B.1.2] HM_KCP  ||
      if (omni_memcpy_bytes(k_pad, inner.bytes, (size_t)OMNI_SHA256_DIGEST_BYTES)                                    // | || [B.1.2] HM_KWR  ||
          != OMNI_BYTES_PROCEED) {                                                                                   // | || [B.1.2] HM_KWB  ||
        st = OMNI_SEAL_ROLLBACK;                                                                                     // | || [B.1.2] HM_KRB  ||
      }                                                                                                              // | || [B.1.2] HM_EKW  ||
    }                                                                                                                // | || [B.1.2] HM_EKC  ||
  } else if (key_len > 0U) {                                                                                         // | || [B.1.2] HM_KSM  ||
    if (omni_memcpy_bytes(k_pad, key, key_len) != OMNI_BYTES_PROCEED) { st = OMNI_SEAL_ROLLBACK; }                   // | || [B.1.2] HM_KSC  ||
  }                                                                                                                  // | || [B.1.2] HM_EKL  ||
  if (st == OMNI_SEAL_PROCEED) {                                                                                     // | || [B.1.2] HM_GO   ||
    for (i = 0U; i < (size_t)OMNI_SHA256_BLOCK_BYTES; ++i) {                                                         // | || [B.1.2] HM_LP   ||
      ipad[i] = (uint8_t)(k_pad[i] ^ (uint8_t)OMNI_HMAC_SHA256_IPAD_BYTE);                                           // | || [B.1.2] HM_IP   ||
      opad[i] = (uint8_t)(k_pad[i] ^ (uint8_t)OMNI_HMAC_SHA256_OPAD_BYTE);                                           // | || [B.1.2] HM_OP   ||
    }                                                                                                                // | || [B.1.2] HM_ELP  ||
    st = omni_sha256_init(&ctx);                                                                                     // | || [B.1.2] HM_I1   ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_update(&ctx, ipad, sizeof(ipad)); }                              // | || [B.1.2] HM_I2   ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_update(&ctx, msg, msg_len); }                                    // | || [B.1.2] HM_I3   ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_finalize(&ctx, &inner); }                                        // | || [B.1.2] HM_I4   ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_init(&ctx); }                                                    // | || [B.1.2] HM_O1   ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_update(&ctx, opad, sizeof(opad)); }                              // | || [B.1.2] HM_O2   ||
    if (st == OMNI_SEAL_PROCEED) {                                                                                   // | || [B.1.2] HM_O3A  ||
      st = omni_sha256_update(&ctx, inner.bytes, (size_t)OMNI_SHA256_DIGEST_BYTES);                                  // | || [B.1.2] HM_O3B  ||
    }                                                                                                                // | || [B.1.2] HM_EO3  ||
    if (st == OMNI_SEAL_PROCEED) { st = omni_sha256_finalize(&ctx, out_tag); }                                       // | || [B.1.2] HM_O4   ||
  }                                                                                                                  // | || [B.1.2] HM_EGO  ||
  omni_memzero_fixed(k_pad, sizeof(k_pad));                                                                          // | || [B.1.2] HM_SC1  ||
  omni_memzero_fixed(ipad, sizeof(ipad));                                                                            // | || [B.1.2] HM_SC2  ||
  omni_memzero_fixed(opad, sizeof(opad));                                                                            // | || [B.1.2] HM_SC3  ||
  omni_memzero_fixed(&inner, sizeof(inner));                                                                         // | || [B.1.2] HM_SC4  ||
  omni_sha256_ctx_scrub(&ctx);                                                                                       // | || [B.1.2] HM_SC5  ||
  return st;                                                                                                       // ==| || [B.1.2] HM_RET  ||
}                                                                                                                    // | || [B.1.2] END_HM  ||
/** @brief Stack-only FIPS 198-1 HMAC-SHA256 truncated to 96 bits (12B ALGO-02 witness width). */                    // | || [B.1.2] DOC_H96 ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_hmac_sha256_trunc96(                                     // | || [B.1.2] FN_H96A ||
    const void *key, size_t key_len, const void *msg, size_t msg_len,                                                // | || [B.1.2] FN_H96B ||
    uint8_t *out_tag12, size_t out_cap) OMNI_NOEXCEPT {                                                              // | || [B.1.2] FN_H96C ||
  omnicode_sha256_digest_t full;                                                                                     // | || [B.1.2] H96_FUL ||
  enum omnicode_seal_status st = OMNI_SEAL_ROLLBACK;                                                                 // | || [B.1.2] H96_ST  ||
  if ((out_tag12 == OMNI_NULL) || (out_cap < (size_t)OMNI_HMAC_SHA256_TRUNC96_BYTES)) {                              // | || [B.1.2] H96_CHK ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] H96_RBK ||
  }                                                                                                                  // | || [B.1.2] H96_ECK ||
  st = omni_hmac_sha256(key, key_len, msg, msg_len, &full);                                                          // | || [B.1.2] H96_GO  ||
  if (st == OMNI_SEAL_PROCEED) {                                                                                     // | || [B.1.2] H96_IF  ||
    if (omni_memcpy_bytes(out_tag12, full.bytes, (size_t)OMNI_HMAC_SHA256_TRUNC96_BYTES)                             // | || [B.1.2] H96_CP1 ||
        != OMNI_BYTES_PROCEED) {                                                                                     // | || [B.1.2] H96_CP2 ||
      st = OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.1.2] H96_CRB ||
    }                                                                                                                // | || [B.1.2] H96_ECP ||
  }                                                                                                                  // | || [B.1.2] H96_EIF ||
  omni_memzero_fixed(&full, sizeof(full));                                                                           // | || [B.1.2] H96_SCR ||
  return st;                                                                                                       // ==| || [B.1.2] H96_RET ||
}                                                                                                                    // | || [B.1.2] END_H96 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Constant-Time Equality Over Floor 0 prelude/bytes.h | Z=0 CT_CMP ]--------------------------+ || [B.2] CT_CMP    ||
// || | DOC: WHAT - Exports constant-time byte, 32B digest & 48B Seal V2 POD equality dogfooding omni_ct_bytes_eq().    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents secret-dependent branch early-exit timing leaks when verifying digests or ALGO-02 ciphers. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates byte equality directly to Floor 0 prelude/bytes.h without duplicating CT bit-loops.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Constant-Time Byte Slice, SHA-256 Digest & Seal V2 POD Equality ]---------------------------------- | || [B.2.1] CT_FNS  ||
/** @brief Constant-time byte-slice equality over Floor 0 prelude/bytes.h omni_ct_bytes_eq(). */                     // | || [B.2.1] DOC_MEQ ||
OMNI_NODISCARD static inline bool omni_ct_memeq(                                                                     // | || [B.2.1] FN_MEQ1 ||
    const void *a, const void *b, size_t len) OMNI_NOEXCEPT {                                                        // | || [B.2.1] FN_MEQ2 ||
  if (len == 0U) {                                                                                                   // | || [B.2.1] MEQ_Z0  ||
    return true;                                                                                                     // | || [B.2.1] MEQ_ZR  ||
  }                                                                                                                  // | || [B.2.1] MEQ_EZ  ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.2.1] MEQ_NUL ||
    return false;                                                                                                    // | || [B.2.1] MEQ_NR  ||
  }                                                                                                                  // | || [B.2.1] MEQ_ENL ||
  return omni_ct_bytes_eq((const uint8_t *)a, (const uint8_t *)b, len);                                            // ==| || [B.2.1] MEQ_RET ||
}                                                                                                                    // | || [B.2.1] END_MEQ ||
/** @brief Constant-time equality over two 32-byte FIPS 180-4 SHA-256 digests. */                                    // | || [B.2.1] DOC_DEQ ||
OMNI_NODISCARD static inline bool omni_sha256_ct_equal(                                                              // | || [B.2.1] FN_DEQ1 ||
    const omnicode_sha256_digest_t *a, const omnicode_sha256_digest_t *b) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_DEQ2 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.2.1] DEQ_NUL ||
    return false;                                                                                                    // | || [B.2.1] DEQ_NR  ||
  }                                                                                                                  // | || [B.2.1] DEQ_ENL ||
  return omni_ct_bytes_eq(a->bytes, b->bytes, (size_t)OMNI_SHA256_DIGEST_BYTES);                                   // ==| || [B.2.1] DEQ_RET ||
}                                                                                                                    // | || [B.2.1] END_DEQ ||
/** @brief Branchless constant-time equality over two 48B binary OMNI-SEAL-V2 PODs. */                               // | || [B.2.1] DOC_PEQ ||
OMNI_NODISCARD static inline bool omni_seal_v2_ct_equal(                                                             // | || [B.2.1] FN_PEQ1 ||
    const omnicode_seal_v2_pod_t *a, const omnicode_seal_v2_pod_t *b) OMNI_NOEXCEPT {                                // | || [B.2.1] FN_PEQ2 ||
  uint32_t diff = 0U;                                                                                                // | || [B.2.1] PEQ_DF  ||
  uint8_t acc = 0U;                                                                                                  // | || [B.2.1] PEQ_AC  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] PEQ_I   ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.2.1] PEQ_NUL ||
    return false;                                                                                                    // | || [B.2.1] PEQ_NR  ||
  }                                                                                                                  // | || [B.2.1] PEQ_ENL ||
  diff |= (a->magic ^ b->magic);                                                                                     // | || [B.2.1] PEQ_MG  ||
  diff |= (uint32_t)(a->polarity ^ b->polarity);                                                                     // | || [B.2.1] PEQ_PL  ||
  diff |= (uint32_t)(a->version ^ b->version);                                                                       // | || [B.2.1] PEQ_VR  ||
  diff |= (uint32_t)(a->flags ^ b->flags);                                                                           // | || [B.2.1] PEQ_FL  ||
  diff |= (a->crc32_guard ^ b->crc32_guard);                                                                         // | || [B.2.1] PEQ_CR  ||
  acc = (uint8_t)((diff | (diff >> (unsigned int)OMNI_SEAL_CT_SHIFT_8)                                               // | || [B.2.1] PEQ_FD1 ||
      | (diff >> (unsigned int)OMNI_SEAL_CT_SHIFT_16)                                                                // | || [B.2.1] PEQ_FD2 ||
      | (diff >> (unsigned int)OMNI_SEAL_CT_SHIFT_24)) & (uint32_t)OMNI_SEAL_CT_MASK_FF);                            // | || [B.2.1] PEQ_FD3 ||
  for (i = 0U; i < (size_t)OMNI_SEAL_V2_WITNESS_BYTES; ++i) {                                                        // | || [B.2.1] PEQ_LW  ||
    const uint8_t wx = (uint8_t)(omni_read_once_u8(&a->witness[i])                                                   // | || [B.2.1] PEQ_WX1 ||
        ^ omni_read_once_u8(&b->witness[i]));                                                                        // | || [B.2.1] PEQ_WX  ||
    acc = (uint8_t)(acc | wx);                                                                                       // | || [B.2.1] PEQ_W   ||
  }                                                                                                                  // | || [B.2.1] PEQ_ELW ||
  for (i = 0U; i < (size_t)OMNI_SEAL_V2_CIPHER_BYTES; ++i) {                                                         // | || [B.2.1] PEQ_LC  ||
    const uint8_t cx = (uint8_t)(omni_read_once_u8(&a->cipher[i])                                                    // | || [B.2.1] PEQ_CX1 ||
        ^ omni_read_once_u8(&b->cipher[i]));                                                                         // | || [B.2.1] PEQ_CX  ||
    acc = (uint8_t)(acc | cx);                                                                                       // | || [B.2.1] PEQ_C   ||
  }                                                                                                                  // | || [B.2.1] PEQ_ELC ||
  acc = omni_order_launder_u8(acc);                                                                                  // | || [B.2.1] PEQ_LN  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] PEQ_BR  ||
  return acc == 0U;                                                                                                // ==| || [B.2.1] PEQ_RET ||
}                                                                                                                    // | || [B.2.1] END_PEQ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} 88B OMNI-SEAL-V2 ASCII <-> 48B IEEE CRC-Guarded POD Bridge | Z=0 SEAL_V2 ]--------------------+ || [B.3] SEAL_V2   ||
// || | DOC: WHAT - Parses, verifies & formats 88B OMNI-SEAL-V2 strings into 48B binary PODs guarded by IEEE CRC-32.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Bridges Track 7's triadic scripture seal text directly into freestanding Track 0 / VaultFS binary.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Enforces strict lowercase hex, O/C polarity, IEEE CRC over 36B payload & HALT on all-zero payload.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Seal V2 Internal CRC Guard, Zero Check, Parse, Verify & Format ]----------------------------------- | || [B.3.1] BRIDGE  ||
/** @brief Compute IEEE 802.3 CRC-32 guard over 36B [witness[12] || cipher[24]] via crc.h. */                        // | || [B.3.1] DOC_CRG ||
OMNI_NODISCARD static inline uint32_t omni_seal_v2_compute_crc_(                                                     // | || [B.3.1] FN_CRG  ||
    const omnicode_seal_v2_pod_t *pod) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_CRG ||
  uint32_t crc = omni_crc32_ieee_update(0U, pod->witness, (size_t)OMNI_SEAL_V2_WITNESS_BYTES);                       // | || [B.3.1] CRG_W   ||
  crc = omni_crc32_ieee_update(crc, pod->cipher, (size_t)OMNI_SEAL_V2_CIPHER_BYTES);                                 // | || [B.3.1] CRG_C   ||
  return crc;                                                                                                      // ==| || [B.3.1] CRG_RET ||
}                                                                                                                    // | || [B.3.1] END_CRG ||
/** @brief Constant-time check returning true iff all 36B of witness+cipher are zero. */                             // | || [B.3.1] DOC_PZ  ||
OMNI_NODISCARD static inline bool omni_seal_v2_payload_is_zero_(                                                     // | || [B.3.1] FN_PZ   ||
    const omnicode_seal_v2_pod_t *pod) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_PZ  ||
  const uint8_t wz = omni_ct_is_zero(pod->witness, (size_t)OMNI_SEAL_V2_WITNESS_BYTES) ? 1U : 0U;                    // | || [B.3.1] PZ_W    ||
  const uint8_t cz = omni_ct_is_zero(pod->cipher, (size_t)OMNI_SEAL_V2_CIPHER_BYTES) ? 1U : 0U;                      // | || [B.3.1] PZ_C    ||
  return ((uint8_t)(wz & cz)) != 0U;                                                                               // ==| || [B.3.1] PZ_RET  ||
}                                                                                                                    // | || [B.3.1] END_PZ  ||
/** @brief Verify 48B binary Seal V2 POD magic, version, polarity, zero-reject & IEEE CRC-32. */                     // | || [B.3.1] DOC_VFY ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_v2_verify_pod(                                      // | || [B.3.1] FN_VFY1 ||
    const omnicode_seal_v2_pod_t *pod, bool reject_zero_digest) OMNI_NOEXCEPT {                                      // | || [B.3.1] FN_VFY2 ||
  if (pod == OMNI_NULL) {                                                                                            // | || [B.3.1] VFY_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] VFY_NRB ||
  }                                                                                                                  // | || [B.3.1] VFY_ENL ||
  if ((pod->magic != (uint32_t)OMNI_SEAL_V2_MAGIC)                                                                   // | || [B.3.1] VFY_H0  ||
      || (pod->version != (uint8_t)OMNI_SEAL_V2_VERSION)                                                             // | || [B.3.1] VFY_H1  ||
      || (pod->flags != 0U)                                                                                          // | || [B.3.1] VFY_H2  ||
      || ((pod->polarity != (uint8_t)OMNI_SEAL_V2_POL_OPEN)                                                          // | || [B.3.1] VFY_H3  ||
          && (pod->polarity != (uint8_t)OMNI_SEAL_V2_POL_CLOSE))) {                                                  // | || [B.3.1] VFY_H4  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] VFY_HRB ||
  }                                                                                                                  // | || [B.3.1] VFY_EH  ||
  if (reject_zero_digest && omni_seal_v2_payload_is_zero_(pod)) {                                                    // | || [B.3.1] VFY_ZRO ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.3.1] VFY_ZHL ||
  }                                                                                                                  // | || [B.3.1] VFY_EZR ||
  if (pod->crc32_guard != omni_seal_v2_compute_crc_(pod)) {                                                          // | || [B.3.1] VFY_CRC ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] VFY_CRB ||
  }                                                                                                                  // | || [B.3.1] VFY_ECR ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.3.1] VFY_OK  ||
}                                                                                                                    // | || [B.3.1] END_VFY ||
/** @brief Parse 88B ASCII OMNI-SEAL-V2 into 48B POD using explicit policy cfg (scrubbed). */                        // | || [B.3.1] DOC_PWC ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_v2_parse_with_cfg(                                  // | || [B.3.1] FN_PWC1 ||
    const char *ascii, size_t len, const omnicode_seal_cfg_t *cfg,                                                   // | || [B.3.1] FN_PWC2 ||
    omnicode_seal_v2_pod_t *out_pod) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] FN_PWC3 ||
  static const char k_pfx[] = OMNI_SEAL_V2_PREFIX_STR;                                                               // | || [B.3.1] PRS_PFX ||
  omnicode_seal_v2_pod_t tmp;                                                                                        // | || [B.3.1] PRS_TMP ||
  const bool rej_zero = (cfg != OMNI_NULL) ? (cfg->reject_zero_digest != 0U)                                         // | || [B.3.1] PRS_RZ1 ||
                                           : (OMNI_SEAL_REJECT_ZERO_DIGEST != 0);                                    // | || [B.3.1] PRS_RZ2 ||
  char pol = '\0';                                                                                                   // | || [B.3.1] PRS_POL ||
  if ((ascii == OMNI_NULL) || (out_pod == OMNI_NULL)) {                                                              // | || [B.3.1] PRS_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_NRB ||
  }                                                                                                                  // | || [B.3.1] PRS_ENL ||
  if (len != (size_t)OMNI_SEAL_V2_ASCII_BYTES) {                                                                     // | || [B.3.1] PRS_LEN ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_LRB ||
  }                                                                                                                  // | || [B.3.1] PRS_ELN ||
  if (!omni_span_bytes_eq(ascii, k_pfx, (size_t)OMNI_SEAL_V2_PREFIX_BYTES)) {                                        // | || [B.3.1] PRS_PCK ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_PRB ||
  }                                                                                                                  // | || [B.3.1] PRS_EPC ||
  if ((ascii[OMNI_SEAL_V2_OFF_COL1] != ':') || (ascii[OMNI_SEAL_V2_OFF_COL2] != ':')) {                              // | || [B.3.1] PRS_COL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_CRB ||
  }                                                                                                                  // | || [B.3.1] PRS_ECL ||
  omni_zero_bytes(&tmp, sizeof(tmp));                                                                                // | || [B.3.1] PRS_ZT  ||
  pol = ascii[OMNI_SEAL_V2_OFF_POL];                                                                                 // | || [B.3.1] PRS_PLR ||
  if (pol == 'O') {                                                                                                  // | || [B.3.1] PRS_PO  ||
    tmp.polarity = (uint8_t)OMNI_SEAL_V2_POL_OPEN;                                                                   // | || [B.3.1] PRS_P1  ||
  } else if (pol == 'C') {                                                                                           // | || [B.3.1] PRS_PC  ||
    tmp.polarity = (uint8_t)OMNI_SEAL_V2_POL_CLOSE;                                                                  // | || [B.3.1] PRS_P2  ||
  } else {                                                                                                           // | || [B.3.1] PRS_PB  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_PR2 ||
  }                                                                                                                  // | || [B.3.1] PRS_EPL ||
  if (!omni_seal_decode_hex_lower_(                                                                                  // | || [B.3.1] PRS_DW1 ||
          ascii + (size_t)OMNI_SEAL_V2_OFF_WIT, (size_t)OMNI_SEAL_V2_WITNESS_BYTES, tmp.witness)) {                  // | || [B.3.1] PRS_DW2 ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.3.1] PRS_SC1 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_DWR ||
  }                                                                                                                  // | || [B.3.1] PRS_EDW ||
  if (!omni_seal_decode_hex_lower_(                                                                                  // | || [B.3.1] PRS_DC1 ||
          ascii + (size_t)OMNI_SEAL_V2_OFF_CIP, (size_t)OMNI_SEAL_V2_CIPHER_BYTES, tmp.cipher)) {                    // | || [B.3.1] PRS_DC2 ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.3.1] PRS_SC2 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] PRS_DCR ||
  }                                                                                                                  // | || [B.3.1] PRS_EDC ||
  tmp.magic = (uint32_t)OMNI_SEAL_V2_MAGIC;                                                                          // | || [B.3.1] PRS_MG  ||
  tmp.version = (uint8_t)OMNI_SEAL_V2_VERSION;                                                                       // | || [B.3.1] PRS_VR  ||
  tmp.flags = 0U;                                                                                                    // | || [B.3.1] PRS_FL  ||
  tmp.crc32_guard = omni_seal_v2_compute_crc_(&tmp);                                                                 // | || [B.3.1] PRS_CG  ||
  if (rej_zero && omni_seal_v2_payload_is_zero_(&tmp)) {                                                             // | || [B.3.1] PRS_ZR  ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.3.1] PRS_SC3 ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.3.1] PRS_ZHL ||
  }                                                                                                                  // | || [B.3.1] PRS_EZR ||
  *out_pod = tmp;                                                                                                    // | || [B.3.1] PRS_WR  ||
  omni_memzero_fixed(&tmp, sizeof(tmp));                                                                             // | || [B.3.1] PRS_SC4 ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.3.1] PRS_OK  ||
}                                                                                                                    // | || [B.3.1] END_PWC ||
/** @brief Parse 88B ASCII OMNI-SEAL-V2 token into CRC-guarded 48B POD (0 mutation on fault). */                     // | || [B.3.1] DOC_PRS ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_v2_parse(                                           // | || [B.3.1] FN_PRS1 ||
    const char *ascii, size_t len, omnicode_seal_v2_pod_t *out_pod) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_PRS2 ||
  return omni_seal_v2_parse_with_cfg(                                                                                // | || [B.3.1] PRS_DL1 ||
      ascii, len, (const omnicode_seal_cfg_t *)OMNI_NULL, out_pod);                                                // ==| || [B.3.1] PRS_DL2 ||
}                                                                                                                    // | || [B.3.1] END_PRS ||
/** @brief Format verified 48B binary Seal V2 POD back to canonical 88B ASCII (0 mutation). */                       // | || [B.3.1] DOC_FMT ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_v2_format(                                          // | || [B.3.1] FN_FMT1 ||
    const omnicode_seal_v2_pod_t *pod, char *out_ascii, size_t out_cap) OMNI_NOEXCEPT {                              // | || [B.3.1] FN_FMT2 ||
  static const char k_pfx[] = OMNI_SEAL_V2_PREFIX_STR;                                                               // | || [B.3.1] FMT_PFX ||
  enum omnicode_seal_status vst = OMNI_SEAL_ROLLBACK;                                                                // | || [B.3.1] FMT_VST ||
  if ((pod == OMNI_NULL) || (out_ascii == OMNI_NULL)) {                                                              // | || [B.3.1] FMT_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] FMT_NRB ||
  }                                                                                                                  // | || [B.3.1] FMT_ENL ||
  if (out_cap < (size_t)OMNI_SEAL_V2_ASCII_BYTES) {                                                                  // | || [B.3.1] FMT_CAP ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] FMT_CRB ||
  }                                                                                                                  // | || [B.3.1] FMT_ECP ||
  vst = omni_seal_v2_verify_pod(pod, OMNI_SEAL_REJECT_ZERO_DIGEST != 0);                                             // | || [B.3.1] FMT_VFY ||
  if (vst != OMNI_SEAL_PROCEED) {                                                                                    // | || [B.3.1] FMT_ERR ||
    return vst;                                                                                                      // | || [B.3.1] FMT_ER  ||
  }                                                                                                                  // | || [B.3.1] FMT_EER ||
  if (omni_memcpy_bytes(out_ascii, k_pfx, (size_t)OMNI_SEAL_V2_PREFIX_BYTES)                                         // | || [B.3.1] FMT_PW1 ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.3.1] FMT_PW  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] FMT_PRB ||
  }                                                                                                                  // | || [B.3.1] FMT_EPW ||
  out_ascii[OMNI_SEAL_V2_OFF_POL] = (pod->polarity == (uint8_t)OMNI_SEAL_V2_POL_OPEN) ? 'O' : 'C';                   // | || [B.3.1] FMT_POL ||
  out_ascii[OMNI_SEAL_V2_OFF_COL1] = ':';                                                                            // | || [B.3.1] FMT_C1  ||
  omni_seal_encode_hex_lower_(                                                                                       // | || [B.3.1] FMT_EW1 ||
      pod->witness, (size_t)OMNI_SEAL_V2_WITNESS_BYTES, out_ascii + (size_t)OMNI_SEAL_V2_OFF_WIT);                   // | || [B.3.1] FMT_EW2 ||
  out_ascii[OMNI_SEAL_V2_OFF_COL2] = ':';                                                                            // | || [B.3.1] FMT_C2  ||
  omni_seal_encode_hex_lower_(                                                                                       // | || [B.3.1] FMT_EC1 ||
      pod->cipher, (size_t)OMNI_SEAL_V2_CIPHER_BYTES, out_ascii + (size_t)OMNI_SEAL_V2_OFF_CIP);                     // | || [B.3.1] FMT_EC2 ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.3.1] FMT_OK  ||
}                                                                                                                    // | || [B.3.1] END_FMT ||
/** @brief True iff pod is non-null and carries Open polarity ('O' = 1). */                                          // | || [B.3.1] DOC_OP  ||
OMNI_NODISCARD static inline bool omni_seal_v2_is_open(                                                              // | || [B.3.1] FN_OP   ||
    const omnicode_seal_v2_pod_t *pod) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_OP  ||
  return (pod != OMNI_NULL) && (pod->polarity == (uint8_t)OMNI_SEAL_V2_POL_OPEN);                                  // ==| || [B.3.1] OP_RET  ||
}                                                                                                                    // | || [B.3.1] END_OP  ||
/** @brief True iff pod is non-null and carries Closed polarity ('C' = 2). */                                        // | || [B.3.1] DOC_CL  ||
OMNI_NODISCARD static inline bool omni_seal_v2_is_closed(                                                            // | || [B.3.1] FN_CL   ||
    const omnicode_seal_v2_pod_t *pod) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_CL  ||
  return (pod != OMNI_NULL) && (pod->polarity == (uint8_t)OMNI_SEAL_V2_POL_CLOSE);                                 // ==| || [B.3.1] CL_RET  ||
}                                                                                                                    // | || [B.3.1] END_CL  ||
/** @brief Return ASCII polarity glyph ('O', 'C', or '\\0' on invalid/NULL pod). */                                  // | || [B.3.1] DOC_PC  ||
OMNI_NODISCARD static inline char omni_seal_v2_polarity_char(                                                        // | || [B.3.1] FN_PC   ||
    const omnicode_seal_v2_pod_t *pod) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_PC  ||
  if (omni_seal_v2_is_open(pod)) { return 'O'; }                                                                     // | || [B.3.1] PC_O    ||
  if (omni_seal_v2_is_closed(pod)) { return 'C'; }                                                                   // | || [B.3.1] PC_C    ||
  return '\0';                                                                                                     // ==| || [B.3.1] PC_BAD  ||
}                                                                                                                    // | || [B.3.1] END_PC  ||
/** @brief Constant-time equality over the 12B witness fields of two Seal V2 PODs. */                                // | || [B.3.1] DOC_WEQ ||
OMNI_NODISCARD static inline bool omni_seal_v2_witness_ct_eq(                                                        // | || [B.3.1] FN_WEQ1 ||
    const omnicode_seal_v2_pod_t *a, const omnicode_seal_v2_pod_t *b) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_WEQ2 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) { return false; }                                                        // | || [B.3.1] WEQ_NL  ||
  return omni_ct_bytes_eq(a->witness, b->witness, (size_t)OMNI_SEAL_V2_WITNESS_BYTES);                             // ==| || [B.3.1] WEQ_RET ||
}                                                                                                                    // | || [B.3.1] END_WEQ ||
/** @brief Constant-time equality over the 24B cipher fields of two Seal V2 PODs. */                                 // | || [B.3.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_seal_v2_cipher_ct_eq(                                                         // | || [B.3.1] FN_CEQ1 ||
    const omnicode_seal_v2_pod_t *a, const omnicode_seal_v2_pod_t *b) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_CEQ2 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) { return false; }                                                        // | || [B.3.1] CEQ_NL  ||
  return omni_ct_bytes_eq(a->cipher, b->cipher, (size_t)OMNI_SEAL_V2_CIPHER_BYTES);                                // ==| || [B.3.1] CEQ_RET ||
}                                                                                                                    // | || [B.3.1] END_CEQ ||
/** @brief Construct and CRC-guard a 48B Seal V2 POD from polarity, 12B witness & 24B cipher. */                     // | || [B.3.1] DOC_IPD ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_v2_init_pod(                                        // | || [B.3.1] FN_IPD1 ||
    uint8_t polarity, const uint8_t *witness12, const uint8_t *cipher24,                                             // | || [B.3.1] FN_IPD2 ||
    bool reject_zero_digest, omnicode_seal_v2_pod_t *out_pod) OMNI_NOEXCEPT {                                        // | || [B.3.1] FN_IPD3 ||
  omnicode_seal_v2_pod_t tmp;                                                                                        // | || [B.3.1] IPD_TMP ||
  if ((witness12 == OMNI_NULL) || (cipher24 == OMNI_NULL) || (out_pod == OMNI_NULL)) {                               // | || [B.3.1] IPD_NUL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] IPD_NRB ||
  }                                                                                                                  // | || [B.3.1] IPD_ENL ||
  if ((polarity != (uint8_t)OMNI_SEAL_V2_POL_OPEN)                                                                   // | || [B.3.1] IPD_P1  ||
      && (polarity != (uint8_t)OMNI_SEAL_V2_POL_CLOSE)) {                                                            // | || [B.3.1] IPD_POL ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] IPD_PRB ||
  }                                                                                                                  // | || [B.3.1] IPD_EPL ||
  omni_zero_bytes(&tmp, sizeof(tmp));                                                                                // | || [B.3.1] IPD_ZT  ||
  tmp.magic = (uint32_t)OMNI_SEAL_V2_MAGIC;                                                                          // | || [B.3.1] IPD_MG  ||
  tmp.polarity = polarity;                                                                                           // | || [B.3.1] IPD_PL  ||
  tmp.version = (uint8_t)OMNI_SEAL_V2_VERSION;                                                                       // | || [B.3.1] IPD_VR  ||
  tmp.flags = 0U;                                                                                                    // | || [B.3.1] IPD_FL  ||
  if ((omni_memcpy_bytes(tmp.witness, witness12, (size_t)OMNI_SEAL_V2_WITNESS_BYTES)                                 // | || [B.3.1] IPD_CW  ||
       != OMNI_BYTES_PROCEED)                                                                                        // | || [B.3.1] IPD_CWB ||
      || (omni_memcpy_bytes(tmp.cipher, cipher24, (size_t)OMNI_SEAL_V2_CIPHER_BYTES)                                 // | || [B.3.1] IPD_CC  ||
          != OMNI_BYTES_PROCEED)) {                                                                                  // | || [B.3.1] IPD_CCB ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.3.1] IPD_SC0 ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.3.1] IPD_CRB ||
  }                                                                                                                  // | || [B.3.1] IPD_ECW ||
  tmp.crc32_guard = omni_seal_v2_compute_crc_(&tmp);                                                                 // | || [B.3.1] IPD_CG  ||
  if (reject_zero_digest && omni_seal_v2_payload_is_zero_(&tmp)) {                                                   // | || [B.3.1] IPD_ZR  ||
    omni_memzero_fixed(&tmp, sizeof(tmp));                                                                           // | || [B.3.1] IPD_SC1 ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.3.1] IPD_ZHL ||
  }                                                                                                                  // | || [B.3.1] IPD_EZR ||
  *out_pod = tmp;                                                                                                    // | || [B.3.1] IPD_WR  ||
  omni_memzero_fixed(&tmp, sizeof(tmp));                                                                             // | || [B.3.1] IPD_SC2 ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.3.1] IPD_OK  ||
}                                                                                                                    // | || [B.3.1] END_IPD ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} T4 Meet-Lattice, Policy Validation & 1x Resolver Core | Z=0 POLICY ]--------------------------+ || [B.4] POLICY    ||
// || | DOC: WHAT - Implements T4 meet-lattice, CPI<->SI maps, 0x02CD..0x02D3 cfg checks & single-pass resolver.        | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps HALT (-2) dominant over ROLLBACK (-1) and guarantees zero mutation of caller sinks on fault.  | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - B.4.1 maps T4 lattice; B.4.2 validates 8B cfg cards & resolves provenance in one core routine.      | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: T4 Meet-Lattice & Twin-Rail (CPI- <-> -SI) Converters ]-------------------------------------------- | || [B.4.1] T4_MAP  ||
/** @brief T4 meet-lattice returning minimum severity (HALT < ROLLBACK < AWAIT < PROCEED). */                        // | || [B.4.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_t4_meet(                                            // | || [B.4.1] FN_MT1  ||
    enum omnicode_seal_status a, enum omnicode_seal_status b) OMNI_NOEXCEPT {                                        // | || [B.4.1] FN_MT2  ||
  if ((a <= OMNI_SEAL_HALT) || (b <= OMNI_SEAL_HALT)) {                                                              // | || [B.4.1] MT_HLT  ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.4.1] MT_HR   ||
  }                                                                                                                  // | || [B.4.1] MT_HE   ||
  if ((a <= OMNI_SEAL_ROLLBACK) || (b <= OMNI_SEAL_ROLLBACK)) {                                                      // | || [B.4.1] MT_RBK  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.4.1] MT_RR   ||
  }                                                                                                                  // | || [B.4.1] MT_RE   ||
  if ((a <= OMNI_SEAL_AWAIT) || (b <= OMNI_SEAL_AWAIT)) {                                                            // | || [B.4.1] MT_AWT  ||
    return OMNI_SEAL_AWAIT;                                                                                          // | || [B.4.1] MT_AR   ||
  }                                                                                                                  // | || [B.4.1] MT_AE   ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.4.1] MT_RET  ||
}                                                                                                                    // | || [B.4.1] END_MT  ||
/** @brief Project CPI- perceptual rail (+1/0/-1/-2) onto -SI execution rail (+1/0/-1/-2). */                        // | || [B.4.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_cpi_to_si(                                          // | || [B.4.1] FN_C2S  ||
    enum omnicode_seal_cpi_signal sig) OMNI_NOEXCEPT {                                                               // | || [B.4.1] ARG_C2S ||
  if (sig == OMNI_SEAL_CPI_CLEAR) { return OMNI_SEAL_PROCEED; }                                                      // | || [B.4.1] C2S_P1  ||
  if (sig == OMNI_SEAL_CPI_CATCH) { return OMNI_SEAL_AWAIT; }                                                        // | || [B.4.1] C2S_0   ||
  if (sig == OMNI_SEAL_CPI_THROW) { return OMNI_SEAL_ROLLBACK; }                                                     // | || [B.4.1] C2S_N1  ||
  return OMNI_SEAL_HALT;                                                                                           // ==| || [B.4.1] C2S_NL  ||
}                                                                                                                    // | || [B.4.1] END_C2S ||
/** @brief Project -SI execution rail (+1/0/-1/-2) onto CPI- perceptual rail (+1/0/-1/-2). */                        // | || [B.4.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_seal_cpi_signal omni_seal_si_to_cpi(                                      // | || [B.4.1] FN_S2C  ||
    enum omnicode_seal_status st) OMNI_NOEXCEPT {                                                                    // | || [B.4.1] ARG_S2C ||
  if (st == OMNI_SEAL_PROCEED) { return OMNI_SEAL_CPI_CLEAR; }                                                       // | || [B.4.1] S2C_P1  ||
  if (st == OMNI_SEAL_AWAIT) { return OMNI_SEAL_CPI_CATCH; }                                                         // | || [B.4.1] S2C_0   ||
  if (st == OMNI_SEAL_ROLLBACK) { return OMNI_SEAL_CPI_THROW; }                                                      // | || [B.4.1] S2C_N1  ||
  return OMNI_SEAL_CPI_TRIP;                                                                                       // ==| || [B.4.1] S2C_NL  ||
}                                                                                                                    // | || [B.4.1] END_S2C ||
/** @brief Project ground status onto Macro CPI- rail (downgrading injected builds to CATCH). */                     // | || [B.4.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_seal_cpi_signal omni_seal_macro_from_ground(                              // | || [B.4.1] FN_MFG  ||
    enum omnicode_seal_status s_ground) OMNI_NOEXCEPT {                                                              // | || [B.4.1] ARG_MFG ||
  if ((s_ground == OMNI_SEAL_PROCEED) && (OMNI_SEAL_CFG_INJECTED > 0)) {                                             // | || [B.4.1] MFG_INJ ||
    return OMNI_SEAL_CPI_CATCH;                                                                                      // | || [B.4.1] MFG_CAT ||
  }                                                                                                                  // | || [B.4.1] MFG_EIF ||
  return omni_seal_si_to_cpi(s_ground);                                                                            // ==| || [B.4.1] MFG_RET ||
}                                                                                                                    // | || [B.4.1] END_MFG ||
// || | ---[ B.4.2: Policy Card Validator (0x02CD..0x02D3) & Single-Pass Provenance Resolver ]------------------------- | || [B.4.2] RESOLVE ||
/** @brief Validate an 8B Seal policy card strictly across all 7 Leaf 2 error branches. */                           // | || [B.4.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_validate_cfg(                                       // | || [B.4.2] FN_VAL  ||
    const omnicode_seal_cfg_t *cfg) OMNI_NOEXCEPT {                                                                  // | || [B.4.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.4.2] V_NUL   ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.4.2] V_NRB   ||
  }                                                                                                                  // | || [B.4.2] V_ENL   ||
  if ((cfg->interface_rev == OMNI_SEAL_VOID_REV0) || (cfg->interface_rev == OMNI_SEAL_VOID_REV16)                    // | || [B.4.2] V_VD1   ||
      || (cfg->reserved_pad == (uint8_t)OMNI_CODE_TRIT_NULL_SENTINEL)) {                                             // | || [B.4.2] V_VD2   ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.4.2] V_H02CD ||
  }                                                                                                                  // | || [B.4.2] V_EVD   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_SEAL_MODE_NULL_LOCK) != (uint8_t)OMNI_SEAL_MODE_NULL_LOCK) {                   // | || [B.4.2] V_NLK   ||
    return OMNI_SEAL_HALT;                                                                                           // | || [B.4.2] V_H02CE ||
  }                                                                                                                  // | || [B.4.2] V_ENK   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_SEAL_INTERFACE_REV)                                                      // | || [B.4.2] V_ST1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_SEAL_MODE_ALL)                                                              // | || [B.4.2] V_ST2   ||
      || (cfg->reject_zero_digest > (uint8_t)OMNI_SEAL_FLAG_ON)                                                      // | || [B.4.2] V_ST3   ||
      || (cfg->seal_v2_len != (uint8_t)OMNI_SEAL_V2_ASCII_BYTES)                                                     // | || [B.4.2] V_ST4   ||
      || (cfg->digest_bytes != (uint8_t)OMNI_SHA256_DIGEST_BYTES)                                                    // | || [B.4.2] V_ST5   ||
      || (cfg->leaf_bit != (uint8_t)OMNI_SEAL_LEAF_BIT) || (cfg->reserved_pad != 0U)) {                              // | || [B.4.2] V_ST6   ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.4.2] V_R02D1 ||
  }                                                                                                                  // | || [B.4.2] V_EST   ||
  if ((cfg->mode_mask != (uint8_t)OMNI_SEAL_MODE_ALL)                                                                // | || [B.4.2] V_NR1   ||
      || (cfg->reject_zero_digest != (uint8_t)OMNI_SEAL_FLAG_ON)) {                                                  // | || [B.4.2] V_NR2   ||
    return OMNI_SEAL_AWAIT;                                                                                          // | || [B.4.2] V_A02D3 ||
  }                                                                                                                  // | || [B.4.2] V_ENW   ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [B.4.2] V_OK    ||
}                                                                                                                    // | || [B.4.2] END_VAL ||
/** @brief Single-pass Leaf 2 policy & 2-bit provenance resolver (zero mutation on fault). */                        // | || [B.4.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_resolve_cfg_from(                                   // | || [B.4.2] FN_RSF1 ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [B.4.2] FN_RSF2 ||
    omnicode_seal_source_t caller_src,                                                                               // | || [B.4.2] FN_RSF3 ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [B.4.2] FN_RSF4 ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src                                                                    // | || [B.4.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.2] FN_RSF6 ||
  const bool injected = (OMNI_SEAL_CFG_INJECTED > 0);                                                                // | || [B.4.2] R_INJ   ||
  omnicode_seal_cfg_t eff = OMNI_SEAL_DEFAULT_CFG;                                                                   // | || [B.4.2] R_EFF   ||
  omnicode_seal_source_t src = injected ? OMNI_SEAL_SRC_CONFIG : OMNI_SEAL_SRC_FALLBACK;                             // | || [B.4.2] R_SRC   ||
  enum omnicode_seal_status st = OMNI_SEAL_AWAIT;                                                                    // | || [B.4.2] R_ST    ||
  if (!omni_seal_source_is_valid(caller_src)) {                                                                      // | || [B.4.2] R_BSRC  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [B.4.2] R_BRBK  ||
  }                                                                                                                  // | || [B.4.2] R_EBS   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.4.2] R_HAS   ||
    eff = *cfg;                                                                                                      // | || [B.4.2] R_CPY   ||
    src = omni_seal_source_is_fallback(caller_src) ? OMNI_SEAL_SRC_DATA : caller_src;                                // | || [B.4.2] R_CSRC  ||
    st = omni_seal_validate_cfg(&eff);                                                                               // | || [B.4.2] R_VAL   ||
    if ((st == OMNI_SEAL_PROCEED) && (src != OMNI_SEAL_SRC_DATA)) {                                                  // | || [B.4.2] R_HOLD  ||
      st = OMNI_SEAL_AWAIT;                                                                                          // | || [B.4.2] R_AWT   ||
    }                                                                                                                // | || [B.4.2] R_EHLD  ||
  } else {                                                                                                           // | || [B.4.2] R_ELSE  ||
    st = omni_seal_validate_cfg(&eff);                                                                               // | || [B.4.2] R_DVAL  ||
    if (st == OMNI_SEAL_PROCEED) {                                                                                   // | || [B.4.2] R_DHLD  ||
      st = OMNI_SEAL_AWAIT;                                                                                          // | || [B.4.2] R_DAWT  ||
    }                                                                                                                // | || [B.4.2] R_EDH   ||
  }                                                                                                                  // | || [B.4.2] R_EHAS  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.4.2] R_NUL   ||
    return omni_seal_t4_meet(st, OMNI_SEAL_ROLLBACK);                                                                // | || [B.4.2] R_NRB   ||
  }                                                                                                                  // | || [B.4.2] R_ENL   ||
  if (st < OMNI_SEAL_AWAIT) {                                                                                        // | || [B.4.2] R_FLT   ||
    return st;                                                                                                       // | || [B.4.2] R_FRET  ||
  }                                                                                                                  // | || [B.4.2] R_EFLT  ||
  *out_cfg = eff;                                                                                                    // | || [B.4.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.4.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.4.2] R_RET   ||
}                                                                                                                    // | || [B.4.2] END_RSF ||
/** @brief Resolve Leaf 2 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.4.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_resolve_cfg(                                        // | || [B.4.2] FN_RS1  ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [B.4.2] FN_RS2  ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [B.4.2] FN_RS3  ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src                                                                    // | || [B.4.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.2] FN_RS5  ||
  return omni_seal_resolve_cfg_from(cfg, OMNI_SEAL_SRC_DATA, out_cfg, out_src);                                    // ==| || [B.4.2] RS_RET  ||
}                                                                                                                    // | || [B.4.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.4] ASM_END   ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] WHY       ||
// ||   : For Everyday Builders: Computes cryptographic SHA-256 digests, checks secrets in constant time, and bridges   : || [B.5] HUMAN     ||
// ||   :   OmniCode's 88-character V2 scripture seal strings into compact 48-byte binary structures without heap RAM.  : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline FIPS 180-4 SHA-256 over bits.h, CT equality over bytes.h,   : || [B.5] ENGINE    ||
// ||   :   88B <-> 48B Seal V2 bridge over crc.h IEEE CRC-32, zero-scrubbed stack buffers & 0x02CD..0x02D3 fault core. : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=4 | no_leak=true          : || [B.5] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 Seal 4x4 Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2D Leaf 2 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + 1 tripwire + live crc.h (0x03) check.       | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : NIST SHA-256 "", "abc", 56B, CT 1-bit flip, 88B V2 round-trip & 0x02CD..D3.   | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x07 check for integrity.h/fs, 4-Signal Quad & DAR_MAP table.   | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity over crc.h (0x03), audit_verdict() & VALID+SOUND summary.  | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 112B ctx, 32B digest, 48B V2 POD, 8B cfg, 20B card, 88B ASCII, 0x07 baton & crc.h readiness.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, wire-width skew, or upstream crc.h (0x03) drift before runtime.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & crc.h 0x03 ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_SEAL_INTERFACE_REV == 5U, seal_rev5, "Leaf 2 Seal must lock Rev 5");                         // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_02A  ||
    (sizeof(omnicode_sha256_ctx_t) == OMNI_SHA256_CTX_BYTES) && (OMNI_SHA256_CTX_MAGIC == 0x5348U),                  // | || [A.1.1] SA_02B  ||
    seal_c112, "sha256_ctx must stay 112 B with 0x5348 magic");                                                      // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sha256_digest_t) == OMNI_SHA256_DIGEST_BYTES, seal_d32, "32B");                   // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_seal_v2_pod_t) == OMNI_SEAL_V2_POD_BYTES, seal_v48, "v2 48 B");                   // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_seal_cfg_t) == OMNI_SEAL_CFG_BYTES, seal_cfg8, "cfg 8 B");                        // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_06A  ||
    sizeof(omnicode_seal_flight_card_t) == OMNI_SEAL_FLIGHT_CARD_BYTES, seal_fc20, "fc 20 B");                       // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_SEAL_V2_ASCII_BYTES == 88U, seal_a88, "Seal V2 ASCII must be 88 bytes");                     // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_SEAL_MODE_ALL == 0x0FU, seal_m0f, "Seal mode mask must be 0x0F");                            // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_SEAL_CUMULATIVE_MASK == 0x07U, seal_c07, "Seal mask must be 0x07");                          // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_SEAL_SRC_CONFIG_DATA == 3, seal_src3, "Seal CONFIG_DATA must be 3");                         // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_CRC_CUMULATIVE_MASK == OMNI_SEAL_UPSTREAM_CRC_MASK, seal_up_crc, "crc 0x03 req");                 // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 2 default cfg, bounds & Leaf 1 crc.h readiness. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_sec1_always_pass(                                   // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_seal_cfg_t d = OMNI_SEAL_DEFAULT_CFG;                                                               // | || [A.1.2] S1_CFG  ||
  const enum omnicode_seal_status vst = omni_seal_validate_cfg(&d);                                                  // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_SEAL_CFG_INJECTED > 0);                                                                // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_CRC_SEALED != 0U)                                                               // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_CRC_CUMULATIVE_MASK == (uint32_t)OMNI_SEAL_UPSTREAM_CRC_MASK);                              // | || [A.1.2] S1_UP2  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SEAL_HALT);                                                                         // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_SEAL_AWAIT) { return vst; }                                                                         // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_SEAL_AWAIT)) {                                           // | || [A.1.2] S1_REQ  ||
    return OMNI_SEAL_AWAIT;                                                                                          // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (NIST Vectors, CT Flip, V2 Round-Trip & Faults) | Z=0 VALIDATE ]-----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies SHA-256 "", "abc", 56B, CT 1-bit flip, 88B V2 round-trip, tamper/zero & 0x02CD..0x02D3.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees bit-exact FIPS 180-4 math, constant-time compare, V2 CRC guard & fail-closed HALT traps. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs sec2_never_fail() + omni_seal_self_audit() + omni_seal_t4_self_audit() in zero heap.           | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all NIST/CT/V2/fault checks ok | 0:AWAIT hold | -1:ROLLBACK vector skew | NULL:HALT breach. | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Section 2 Never-Fail Validation & Self-Audit Bench ]------------------------------------------ | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 probe validating FIPS 180-4 vectors, CT flips, V2 tokens & faults. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_seal_status                                                               // | || [A.2.1] RET_S2  ||
omni_seal_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                      // | || [A.2.1] FN_S2   ||
  static const char k_v2_sample[] =                                                                                  // | || [A.2.1] S2_V2A  ||
      "OMNI-SEAL-V2:O:f81baa937c40f8af2bba0fc2:6062f97a7ab3fb31c2821ee69460f7fd6948ed3b6d24f724";                    // | || [A.2.1] S2_V2B  ||
  static const char k_v2_zero[] =                                                                                    // | || [A.2.1] S2_V0A  ||
      "OMNI-SEAL-V2:O:000000000000000000000000:000000000000000000000000000000000000000000000000";                    // | || [A.2.1] S2_V0B  ||
  static const char k_v2_upper[] =                                                                                   // | || [A.2.1] S2_VUA  ||
      "OMNI-SEAL-V2:O:F81BAA937C40F8AF2BBA0FC2:6062f97a7ab3fb31c2821ee69460f7fd6948ed3b6d24f724";                    // | || [A.2.1] S2_VUB  ||
  static const char k_abc[] = "abc";                                                                                 // | || [A.2.1] S2_ABC  ||
  static const char k_m56[] = OMNI_SHA256_MSG_56B;                                                                   // | || [A.2.1] S2_M56  ||
  omnicode_sha256_digest_t d0, d1, d2, exp0, exp1, exp2, flip;                                                       // | || [A.2.1] S2_DIGS ||
  char hex[OMNI_SHA256_HEX_BYTES];                                                                                   // | || [A.2.1] S2_HEX  ||
  omnicode_seal_v2_pod_t pod, pod2;                                                                                  // | || [A.2.1] S2_PODS ||
  char out_v2[OMNI_SEAL_V2_ASCII_BYTES];                                                                             // | || [A.2.1] S2_OV2  ||
  omnicode_seal_cfg_t bad = OMNI_SEAL_FALLBACK_CFG;                                                                  // | || [A.2.1] S2_BAD  ||
  const omnicode_seal_cfg_t flb_cfg = OMNI_SEAL_FALLBACK_CFG;                                                        // | || [A.2.1] S2_FLB  ||
  omnicode_seal_cfg_t sink = OMNI_SEAL_FALLBACK_CFG;                                                                 // | || [A.2.1] S2_SNK  ||
  omnicode_seal_source_t src = OMNI_SEAL_SRC_DATA;                                                                   // | || [A.2.1] S2_SRC  ||
  omnicode_sha256_digest_t hm_tag, hm_exp;                                                                           // | || [A.2.1] S2_HMD  ||
  uint8_t hm_t96[OMNI_HMAC_SHA256_TRUNC96_BYTES];                                                                    // | || [A.2.1] S2_H96  ||
  omnicode_sha256_ctx_t uninit_ctx;                                                                                  // | || [A.2.1] S2_UCTX ||
  bool sha_ok = false;                                                                                               // | || [A.2.1] S2_SHOK ||
  bool v2_ok = false;                                                                                                // | || [A.2.1] S2_V2OK ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] S2_FLOK ||
  sink.interface_rev = OMNI_SEAL_CANARY_TAG;                                                                         // | || [A.2.1] S2_CNY  ||
  omni_zero_bytes(&uninit_ctx, sizeof(uninit_ctx));                                                                  // | || [A.2.1] S2_ZUX  ||
  if ((omni_sha256_bytes("", 0U, &d0) != OMNI_SEAL_PROCEED)                                                          // | || [A.2.1] S2_D0   ||
      || (omni_sha256_bytes(k_abc, 3U, &d1) != OMNI_SEAL_PROCEED)                                                    // | || [A.2.1] S2_D1   ||
      || (omni_sha256_bytes(k_m56, 56U, &d2) != OMNI_SEAL_PROCEED)                                                   // | || [A.2.1] S2_D2   ||
      || (omni_sha256_from_hex64(OMNI_SHA256_VEC_EMPTY, 64U, &exp0) != OMNI_SEAL_PROCEED)                            // | || [A.2.1] S2_E0   ||
      || (omni_sha256_from_hex64(OMNI_SHA256_VEC_ABC, 64U, &exp1) != OMNI_SEAL_PROCEED)                              // | || [A.2.1] S2_E1   ||
      || (omni_sha256_from_hex64(OMNI_SHA256_VEC_56B, 64U, &exp2) != OMNI_SEAL_PROCEED)                              // | || [A.2.1] S2_E2   ||
      || (omni_sha256_to_hex64(&d1, hex, sizeof(hex)) != OMNI_SEAL_PROCEED)                                          // | || [A.2.1] S2_H1   ||
      || (omni_hmac_sha256(OMNI_HMAC_SHA256_KEY_JEFE, 4U, OMNI_HMAC_SHA256_MSG_JEFE, 28U, &hm_tag)                   // | || [A.2.1] S2_HM1  ||
          != OMNI_SEAL_PROCEED)                                                                                      // | || [A.2.1] S2_HM2  ||
      || (omni_sha256_from_hex64(OMNI_HMAC_SHA256_VEC_JEFE, 64U, &hm_exp) != OMNI_SEAL_PROCEED)                      // | || [A.2.1] S2_HM3  ||
      || (omni_hmac_sha256_trunc96(                                                                                  // | || [A.2.1] S2_H9A  ||
              OMNI_HMAC_SHA256_KEY_JEFE, 4U, OMNI_HMAC_SHA256_MSG_JEFE, 28U, hm_t96, sizeof(hm_t96))                 // | || [A.2.1] S2_H9B  ||
          != OMNI_SEAL_PROCEED)) {                                                                                   // | || [A.2.1] S2_H9C  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [A.2.1] S2_SRB  ||
  }                                                                                                                  // | || [A.2.1] S2_ESHA ||
  flip = d1;                                                                                                         // | || [A.2.1] S2_FLP1 ||
  flip.bytes[31] ^= 0x01U;                                                                                           // | || [A.2.1] S2_FLP2 ||
  sha_ok = omni_sha256_ct_equal(&d0, &exp0) && omni_sha256_ct_equal(&d1, &exp1)                                      // | || [A.2.1] S2_SK1  ||
      && omni_sha256_ct_equal(&d2, &exp2) && !omni_sha256_ct_equal(&d1, &flip)                                       // | || [A.2.1] S2_SK2  ||
      && omni_ct_memeq(hex, OMNI_SHA256_VEC_ABC, sizeof(hex)) && !omni_sha256_is_zero(&d1)                           // | || [A.2.1] S2_SK3  ||
      && omni_sha256_ct_equal(&hm_tag, &hm_exp)                                                                      // | || [A.2.1] S2_SK4  ||
      && omni_ct_memeq(hm_t96, hm_exp.bytes, sizeof(hm_t96))                                                         // | || [A.2.1] S2_SK5  ||
      && (omni_sha256_update(&uninit_ctx, k_abc, 3U) == OMNI_SEAL_ROLLBACK)                                          // | || [A.2.1] S2_SK6  ||
      && (omni_sha256_finalize(&uninit_ctx, &flip) == OMNI_SEAL_ROLLBACK);                                           // | || [A.2.1] S2_SK7  ||
  if (omni_seal_v2_parse_with_cfg(k_v2_sample, 88U, &flb_cfg, &pod) != OMNI_SEAL_PROCEED) {                          // | || [A.2.1] S2_VP1  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [A.2.1] S2_VP1R ||
  }                                                                                                                  // | || [A.2.1] S2_EVP1 ||
  if (omni_seal_v2_format(&pod, out_v2, sizeof(out_v2)) != OMNI_SEAL_PROCEED) {                                      // | || [A.2.1] S2_VF1  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [A.2.1] S2_VFR  ||
  }                                                                                                                  // | || [A.2.1] S2_EVF  ||
  if (omni_seal_v2_parse_with_cfg(out_v2, 88U, &flb_cfg, &pod2) != OMNI_SEAL_PROCEED) {                              // | || [A.2.1] S2_VP2  ||
    return OMNI_SEAL_ROLLBACK;                                                                                       // | || [A.2.1] S2_VP2R ||
  }                                                                                                                  // | || [A.2.1] S2_EVP2 ||
  pod2.cipher[0] ^= 0x01U;                                                                                           // | || [A.2.1] S2_TMP  ||
  v2_ok = omni_ct_memeq(out_v2, k_v2_sample, sizeof(out_v2))                                                         // | || [A.2.1] S2_VK1  ||
      && (omni_seal_v2_verify_pod(&pod, true) == OMNI_SEAL_PROCEED)                                                  // | || [A.2.1] S2_VK2  ||
      && (omni_seal_v2_verify_pod(&pod2, true) == OMNI_SEAL_ROLLBACK)                                                // | || [A.2.1] S2_VK3  ||
      && !omni_seal_v2_ct_equal(&pod, &pod2)                                                                         // | || [A.2.1] S2_VK4  ||
      && omni_seal_v2_is_open(&pod) && (omni_seal_v2_polarity_char(&pod) == 'O')                                     // | || [A.2.1] S2_VK4B ||
      && omni_seal_v2_witness_ct_eq(&pod, &pod2) && !omni_seal_v2_cipher_ct_eq(&pod, &pod2)                          // | || [A.2.1] S2_VK4C ||
      && (omni_seal_v2_parse_with_cfg(k_v2_upper, 88U, &flb_cfg, &pod2) == OMNI_SEAL_ROLLBACK)                       // | || [A.2.1] S2_VK5  ||
      && (omni_seal_v2_parse_with_cfg(k_v2_zero, 88U, &flb_cfg, &pod2) == OMNI_SEAL_HALT);                           // | || [A.2.1] S2_VK6  ||
  bad.interface_rev = OMNI_SEAL_VOID_REV0;                                                                           // | || [A.2.1] S2_B0   ||
  flt_ok = (omni_seal_resolve_cfg(&bad, &sink, &src) == OMNI_SEAL_HALT);                                             // | || [A.2.1] S2_F1   ||
  bad = flb_cfg;                                                                                                     // | || [A.2.1] S2_R1   ||
  bad.mode_mask = OMNI_SEAL_POISON_NO_NULL_LOCK;                                                                     // | || [A.2.1] S2_B1   ||
  flt_ok = flt_ok && (omni_seal_resolve_cfg(&bad, &sink, &src) == OMNI_SEAL_HALT)                                    // | || [A.2.1] S2_F2   ||
      && (omni_seal_resolve_cfg(&bad, (omnicode_seal_cfg_t *)OMNI_NULL, &src) == OMNI_SEAL_HALT);                    // | || [A.2.1] S2_F2N  ||
  bad = flb_cfg;                                                                                                     // | || [A.2.1] S2_R2   ||
  bad.interface_rev = OMNI_SEAL_STALE_REV4;                                                                          // | || [A.2.1] S2_B2   ||
  flt_ok = flt_ok && (omni_seal_resolve_cfg(&bad, &sink, &src) == OMNI_SEAL_ROLLBACK);                               // | || [A.2.1] S2_F3   ||
  bad = flb_cfg;                                                                                                     // | || [A.2.1] S2_R3   ||
  bad.reject_zero_digest = OMNI_SEAL_BAD_BOOL_FLAG;                                                                  // | || [A.2.1] S2_B3   ||
  flt_ok = flt_ok && (omni_seal_resolve_cfg(&bad, &sink, &src) == OMNI_SEAL_ROLLBACK);                               // | || [A.2.1] S2_F4   ||
  bad = flb_cfg;                                                                                                     // | || [A.2.1] S2_R4   ||
  bad.mode_mask = OMNI_SEAL_NARROWED_MODE;                                                                           // | || [A.2.1] S2_B4   ||
  flt_ok = flt_ok && (omni_seal_validate_cfg(&bad) == OMNI_SEAL_AWAIT)                                               // | || [A.2.1] S2_F5   ||
      && (sink.interface_rev == OMNI_SEAL_CANARY_TAG) && (src == OMNI_SEAL_SRC_DATA);                                // | || [A.2.1] S2_CNYC ||
  OMNI_TRIPWIRE_GATE(flt_ok, OMNI_SEAL_HALT);                                                                        // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(!(sha_ok && v2_ok), OMNI_SEAL_ROLLBACK);                                                             // | || [A.2.1] S2_THW  ||
  return OMNI_SEAL_PROCEED;                                                                                        // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 Leaf 2 self-audit joining Section 1 & Section 2 via T4 meet-lattice. */                     // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_t4_self_audit(void) OMNI_NOEXCEPT {                 // | || [A.2.1] FN_T4A  ||
  return omni_seal_t4_meet(omni_seal_sec1_always_pass(true), omni_seal_sec2_never_fail());                         // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Compat bool self-audit returning true iff Leaf 2 T4 self-audit reaches >= AWAIT. */                       // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_seal_self_audit(void) OMNI_NOEXCEPT {                                         // | || [A.2.1] FN_SA   ||
  return omni_seal_t4_self_audit() >= OMNI_SEAL_AWAIT;                                                             // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate & Provenance Assertions | Z=0 ASSERT ]--------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs active Clear/Catch/Throw/Tripwire triad gate over optional caller policy cards.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps disarmed NULL_LOCK, void rev, stale params or provenance drift before committing caller sinks.| || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ shares precomputed sec1/sec2 ground with C.1 Flight Card builder.      | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:CLEAR 0x0F+SRC_DATA | 0:CATCH fallback/narrow | -1:THROW bad param | NULL:TRIP void/zero/NULL_LOCK. | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass 4-Signal Quad Triad Gate Core & Public Wrapper ]--------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Leaf 2 triad-gate core reusing sec1/sec2 ground & returning cfg/src. */                       // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_triad_gate_core_(                                   // | || [A.3.1] FN_TGC1 ||
    const omnicode_seal_cfg_t *probe_cfg,                                                                            // | || [A.3.1] FN_TGC2 ||
    omnicode_seal_source_t caller_src,                                                                               // | || [A.3.1] FN_TGC3 ||
    bool sa_ok,                                                                                                      // | || [A.3.1] FN_TGC4 ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_res,                                                                      // | || [A.3.1] FN_TGC5 ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src                                                                    // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_seal_cfg_t res = OMNI_SEAL_DEFAULT_CFG;                                                                   // | || [A.3.1] TGC_RES ||
  omnicode_seal_source_t src = OMNI_SEAL_SRC_FALLBACK;                                                               // | || [A.3.1] TGC_SRC ||
  enum omnicode_seal_status st = OMNI_SEAL_ROLLBACK;                                                                 // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sa_ok, OMNI_SEAL_HALT);                                                                         // | || [A.3.1] TGC_SA  ||
  st = omni_seal_resolve_cfg_from(probe_cfg, caller_src, &res, &src);                                                // | || [A.3.1] TGC_GO  ||
  OMNI_TRIPWIRE_GATE(st != OMNI_SEAL_HALT, OMNI_SEAL_HALT);                                                          // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_SEAL_ROLLBACK, OMNI_SEAL_ROLLBACK);                                                       // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) { *out_res = res; }                                                                      // | || [A.3.1] TGC_WCF ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] TGC_WSR ||
  OMNI_CLEAR_IF(st == OMNI_SEAL_PROCEED, OMNI_SEAL_PROCEED);                                                         // | || [A.3.1] TGC_CLR ||
  return OMNI_SEAL_AWAIT;                                                                                          // ==| || [A.3.1] TGC_AWT ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public 4-Signal Quad triad gate verifying optional Leaf 2 Seal policy card. */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_triad_gate(                                         // | || [A.3.1] FN_TG   ||
    const omnicode_seal_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                                            // | || [A.3.1] ARG_TG  ||
  return omni_seal_triad_gate_core_(                                                                                 // | || [A.3.1] TG_G1   ||
      probe_cfg, OMNI_SEAL_SRC_DATA, omni_seal_self_audit(),                                                         // | || [A.3.1] TG_G2   ||
      (omnicode_seal_cfg_t *)OMNI_NULL, (omnicode_seal_source_t *)OMNI_NULL);                                      // ==| || [A.3.1] TG_G3   ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3] SIG_SUM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Baton 0x07 Emergence & DAR_MAP | Z=0 EMERGENCE ]-----------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies 0x04 -> 0x07 forward baton closure for integrity.h & maps DAR codes 0x02CD..0x02D3.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Seal V2 wire width or baton skew breaks integrity.h, VaultFS & boot measurement.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe_core_ + edge_probe(); A.4.2 publishes 4-Signal Quad & DAR_MAP table.          | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x07 baton + meet laws ok | 0:AWAIT hold | -1:ROLLBACK edge skew | NULL:HALT void breach.   | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Forward Baton 0x07 Closure & T4 Meet-Lattice Emergence Probe ]------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Single-pass 1-layer-up emergence core verifying baton 0x07 & T4 lattice laws. */                          // | || [A.4.1] DOC_EPC ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_edge_probe_core_(                                   // | || [A.4.1] FN_EPC  ||
    bool sa_ok) OMNI_NOEXCEPT {                                                                                      // | || [A.4.1] ARG_EPC ||
  const bool mask_ok = (((uint32_t)OMNI_CRC_CUMULATIVE_MASK | (uint32_t)OMNI_SEAL_LEAF_BIT)                          // | || [A.4.1] EP_M1   ||
                        == (uint32_t)OMNI_SEAL_CUMULATIVE_MASK)                                                      // | || [A.4.1] EP_M2   ||
      && (((uint32_t)OMNI_CRC_CUMULATIVE_MASK & (uint32_t)OMNI_SEAL_LEAF_BIT) == 0U);                                // | || [A.4.1] EP_M3   ||
  const bool meet_ok = (omni_seal_t4_meet(OMNI_SEAL_PROCEED, OMNI_SEAL_HALT) == OMNI_SEAL_HALT)                      // | || [A.4.1] EP_MT1  ||
      && (omni_seal_t4_meet(OMNI_SEAL_AWAIT, OMNI_SEAL_ROLLBACK) == OMNI_SEAL_ROLLBACK)                              // | || [A.4.1] EP_MT2  ||
      && (omni_seal_t4_meet(OMNI_SEAL_PROCEED, OMNI_SEAL_AWAIT) == OMNI_SEAL_AWAIT)                                  // | || [A.4.1] EP_MT3  ||
      && (omni_seal_t4_meet(OMNI_SEAL_PROCEED, OMNI_SEAL_PROCEED) == OMNI_SEAL_PROCEED);                             // | || [A.4.1] EP_MT4  ||
  OMNI_TRIPWIRE_GATE(sa_ok && mask_ok, OMNI_SEAL_HALT);                                                              // | || [A.4.1] EP_HLT  ||
  return OMNI_CATCH_OR(meet_ok, OMNI_SEAL_PROCEED, OMNI_SEAL_ROLLBACK);                                            // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EPC ||
/** @brief Public 1-layer-up emergence probe confirming 0x07 baton readiness for integrity.h. */                     // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_edge_probe(void) OMNI_NOEXCEPT {                    // | || [A.4.1] FN_EP   ||
  return omni_seal_edge_probe_core_(omni_seal_self_audit());                                                       // ==| || [A.4.1] EP_GO   ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | Floor 2D Leaf 2) ]---------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF4/F9/FB RBK) | NULL:TRIPWIRE (0xF3/FF)   | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=seal.h:O.3..O.4     | res=R20 | code=T0.F2D.SEAL.ERR_DISARMED_NULL_LOCK | 0xF3      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=seal.h:B.1..B.3     | res=R10 | code=T0.F2D.SEAL.ERR_VOID_REV_OR_ZERO_DIGEST | 0xFF | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=seal.h:B.3..B.4     | res=R15 | code=T0.F2D.SEAL.ERR_SEAL_CRC_OR_CT_MISMATCH | 0xFB | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=integrity.h+vaultfs | res=R5  | code=T0.F2D.SEAL.ERR_TOKEN_LEN_OR_CAP_OOB | 0xF9    | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Macro Clarity & Composite Audit Arbiter | Z=0 PROOF ]-------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes all 4 proof sections via t4_meet(), Macro CPI- clarity & VALID+SOUND Proof Sheet.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity distinct from Micro -SI request verdicts in one single pass.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Exports macro_clarity() and audit_verdict(cfg) over crc.h (0x03) without duplicate sweeps.          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Macro CPI- Ground Clarity & Composite Leaf 2 Audit Verdict ]--------------------------------------- | || [A.5.1] ARBITER ||
/** @brief Internal single-check intra-ladder upstream probe (Leaf 1 crc.h 0x03). */                                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_seal_upstreams_ready_(void) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_CRC_SEALED != 0U)                                                                           // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_CRC_CUMULATIVE_MASK == (uint32_t)OMNI_SEAL_UPSTREAM_CRC_MASK)                               // | || [A.5.1] UPR_2   ||
      && omni_crc_is_ready();                                                                                      // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro CPI- ground clarity across Leaf 2 sec1/sec2/edge in one single pass. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_seal_cpi_signal                                                           // | || [A.5.1] RET_MAC ||
omni_seal_macro_clarity(void) OMNI_NOEXCEPT {                                                                        // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_seal_upstreams_ready_();                                                                   // | || [A.5.1] MAC_UP  ||
  enum omnicode_seal_status s1;                                                                                      // | || [A.5.1] MAC_V1  ||
  enum omnicode_seal_status s2;                                                                                      // | || [A.5.1] MAC_V2  ||
  enum omnicode_seal_status s4;                                                                                      // | || [A.5.1] MAC_V4  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SEAL_CPI_TRIP);                                                                     // | || [A.5.1] MAC_TRP ||
  s1 = omni_seal_sec1_always_pass(true);                                                                             // | || [A.5.1] MAC_S1  ||
  s2 = omni_seal_sec2_never_fail();                                                                                  // | || [A.5.1] MAC_S2  ||
  s4 = omni_seal_edge_probe_core_(omni_seal_t4_meet(s1, s2) >= OMNI_SEAL_AWAIT);                                     // | || [A.5.1] MAC_S4A ||
  return omni_seal_macro_from_ground(omni_seal_t4_meet(s1, omni_seal_t4_meet(s2, s4)));                            // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 Leaf 2 proof sections & Twin-Rail ground via T4 meet-lattice in 1 pass. */                  // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_audit_verdict(                                      // | || [A.5.1] FN_VRD  ||
    const omnicode_seal_cfg_t *cfg) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_seal_upstreams_ready_();                                                                   // | || [A.5.1] VRD_UP  ||
  const enum omnicode_seal_status s1 = OMNI_CATCH_OR(                                                                // | || [A.5.1] VRD_S1A ||
      up_ok, omni_seal_sec1_always_pass(true), OMNI_SEAL_HALT);                                                      // | || [A.5.1] VRD_S1B ||
  const enum omnicode_seal_status s2 = omni_seal_sec2_never_fail();                                                  // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_seal_t4_meet(s1, s2) >= OMNI_SEAL_AWAIT);                                                 // | || [A.5.1] VRD_SA  ||
  const enum omnicode_seal_status s3 = omni_seal_triad_gate_core_(                                                   // | || [A.5.1] VRD_S3A ||
      cfg, OMNI_SEAL_SRC_DATA, sa_ok,                                                                                // | || [A.5.1] VRD_S3B ||
      (omnicode_seal_cfg_t *)OMNI_NULL, (omnicode_seal_source_t *)OMNI_NULL);                                        // | || [A.5.1] VRD_S3C ||
  const enum omnicode_seal_status s4 = omni_seal_edge_probe_core_(sa_ok);                                            // | || [A.5.1] VRD_S4  ||
  const enum omnicode_seal_cpi_signal mc = OMNI_CATCH_OR(                                                            // | || [A.5.1] VRD_MCA ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_MCB ||
      omni_seal_macro_from_ground(omni_seal_t4_meet(s1, omni_seal_t4_meet(s2, s4))),                                 // | || [A.5.1] VRD_MCC ||
      OMNI_SEAL_CPI_TRIP);                                                                                           // | || [A.5.1] VRD_MCD ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_seal_t4_meet(omni_seal_cpi_to_si(mc), s3),                                                                // | || [A.5.1] VRD_M3  ||
      OMNI_SEAL_HALT);                                                                                             // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves SHA-256 against official NIST test vectors, checks constant-time mismatch on a  : || [A.6] HUMAN     ||
// ||   :   single flipped bit, and tests 88-char V2 seal round-trips & tamper rejection before passing baton 0x07.     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE on crc.h (0x03),  : || [A.6] ENGINE    ||
// ||   :   NIST "", "abc", 56B checks, CT bit-flip, V2 CRC/uppercase/zero rejection, 1x triad core & DAR 0x02CD..D3.   : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=4 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | role=atomic_integrity_leaf_2 | AUDIT --> CLOSING) | Z=0 T4 PORT ]------+ || [C.0] INDEX     ||
// || | - [class]   c_header      : Floor 2D Leaf 2 SHA-256/CT/Seal V2 closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).| || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC] : 20B Flight Card, Sandwich-Effect omni_seal_execute() & omni_seal_is_ready().        | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]     : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail walk.            | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]      : PROOF_CARD, OMNI_SEAL_HEADER_ID, OMNI_SEAL_SEALED=1, extern "C" & once-guard close. | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]      : Commit Gate Law (pass_on/rest; zero-mutation fault) & @closing_contract.            | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]     : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (PENDING-MINT).          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Leaf 2 Flight Card, Sandwich-Effect Execution & Readiness | Z=0 PLAY ]---------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Builds 20B Leaf 2 Flight Card, enforces Sandwich-Effect execute() & exports omni_seal_is_ready().   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies crc.h (0x03) + NIST/CT/V2 self-audit in 1 pass before committing sinks & baton 0x07.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 mounts 1-pass execute/flight_card under !ASM; C.1.2 notes pure header-only TU posture.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Single-Pass 20B Flight Card, Sandwich-Effect execute() & omni_seal_is_ready() ]-------------------- | || [C.1.1] EXEC    ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
/** @brief Internal single-pass Leaf 2 Flight Card builder exporting resolved cfg & provenance. */                   // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_flight_card_resolved_(                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FCR2 ||
    omnicode_seal_source_t caller_src,                                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_res,                                                                      // | || [C.1.1] FN_FCR4 ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src,                                                                   // | || [C.1.1] FN_FCR5 ||
    omnicode_seal_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_FCR6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR7 ||
  omnicode_seal_cfg_t res_cfg = OMNI_SEAL_DEFAULT_CFG;                                                               // | || [C.1.1] RES_CF  ||
  omnicode_seal_source_t res_src = OMNI_SEAL_SRC_FALLBACK;                                                           // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_seal_upstreams_ready_();                                                                   // | || [C.1.1] UP_OK   ||
  const enum omnicode_seal_status s1 = OMNI_CATCH_OR(                                                                // | || [C.1.1] RUN_S1A ||
      up_ok, omni_seal_sec1_always_pass(true), OMNI_SEAL_HALT);                                                      // | || [C.1.1] RUN_S1B ||
  const enum omnicode_seal_status s2 = omni_seal_sec2_never_fail();                                                  // | || [C.1.1] RUN_S2  ||
  const bool sa_ok = (omni_seal_t4_meet(s1, s2) >= OMNI_SEAL_AWAIT);                                                 // | || [C.1.1] SA_OK   ||
  const enum omnicode_seal_status s3 =                                                                               // | || [C.1.1] RUN_S3A ||
      omni_seal_triad_gate_core_(cfg, caller_src, sa_ok, &res_cfg, &res_src);                                        // | || [C.1.1] RUN_S3B ||
  const enum omnicode_seal_status s4 = omni_seal_edge_probe_core_(sa_ok);                                            // | || [C.1.1] RUN_S4  ||
  const enum omnicode_seal_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                     // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_seal_macro_from_ground(omni_seal_t4_meet(s1, omni_seal_t4_meet(s2, s4))),                                 // | || [C.1.1] RUN_MC3 ||
      OMNI_SEAL_CPI_TRIP);                                                                                           // | || [C.1.1] RUN_MC4 ||
  const enum omnicode_seal_status final_st = OMNI_CATCH_OR(                                                          // | || [C.1.1] MT_A1   ||
      up_ok,                                                                                                         // | || [C.1.1] MT_A2   ||
      omni_seal_t4_meet(omni_seal_cpi_to_si(macro_cpi), s3),                                                         // | || [C.1.1] MT_A3   ||
      OMNI_SEAL_HALT);                                                                                               // | || [C.1.1] MT_A4   ||
  const uint8_t commit_ok = (final_st >= OMNI_SEAL_AWAIT) ? 1U : 0U;                                                 // | || [C.1.1] CMT_OK  ||
  const uint8_t baton_mask = (commit_ok != 0U) ? (uint8_t)OMNI_SEAL_CUMULATIVE_MASK : 0U;                            // | || [C.1.1] BTN_MK  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_seal_t4_meet(final_st, OMNI_SEAL_ROLLBACK);                                                          // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (commit_ok != 0U) {                                                                                             // | || [C.1.1] WRT_IF  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_CF   ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SR   ||
  }                                                                                                                  // | || [C.1.1] WRT_EN  ||
  out_card->interface_rev = (uint32_t)OMNI_SEAL_INTERFACE_REV;                                                       // | || [C.1.1] ST_REV  ||
  out_card->mode_mask = (uint16_t)res_cfg.mode_mask;                                                                 // | || [C.1.1] ST_MOD  ||
  out_card->reject_zero_digest = res_cfg.reject_zero_digest;                                                         // | || [C.1.1] ST_ZRO  ||
  out_card->seal_v2_len = res_cfg.seal_v2_len;                                                                       // | || [C.1.1] ST_LEN  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->reserved_pad0 = 0U;                                                                                      // | || [C.1.1] ST_P0   ||
  out_card->reserved_pad1 = 0U;                                                                                      // | || [C.1.1] ST_P1   ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Build 20B Leaf 2 Flight Card with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_flight_card_from(                                   // | || [C.1.1] FN_FCF1 ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FCF2 ||
    omnicode_seal_source_t caller_src,                                                                               // | || [C.1.1] FN_FCF3 ||
    omnicode_seal_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_seal_flight_card_resolved_(                                                                            // | || [C.1.1] FCF_G1  ||
      cfg, caller_src, (omnicode_seal_cfg_t *)OMNI_NULL,                                                             // | || [C.1.1] FCF_G2  ||
      (omnicode_seal_source_t *)OMNI_NULL, out_card);                                                              // ==| || [C.1.1] FCF_G3  ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Build 20B Leaf 2 Flight Card over crc.h (0x03) & Block 4 A.1..A.5 (baton 0x07). */                        // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_flight_card(                                        // | || [C.1.1] FN_FC1  ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_FC2  ||
    omnicode_seal_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_seal_flight_card_from(cfg, OMNI_SEAL_SRC_DATA, out_card);                                            // ==| || [C.1.1] FC_GO   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & zero-mutation fault law. */                 // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_execute_from(                                       // | || [C.1.1] FN_EXF1 ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_EXF2 ||
    omnicode_seal_source_t caller_src,                                                                               // | || [C.1.1] FN_EXF3 ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [C.1.1] FN_EXF4 ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src,                                                                   // | || [C.1.1] FN_EXF5 ||
    omnicode_seal_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_EXF6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF7 ||
  omnicode_seal_cfg_t res_cfg = OMNI_SEAL_DEFAULT_CFG;                                                               // | || [C.1.1] EX_RCF  ||
  omnicode_seal_source_t res_src = OMNI_SEAL_SRC_FALLBACK;                                                           // | || [C.1.1] EX_RSR  ||
  omnicode_seal_flight_card_t card;                                                                                  // | || [C.1.1] EX_CRD  ||
  const enum omnicode_seal_status card_st =                                                                          // | || [C.1.1] EX_BLD1 ||
      omni_seal_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                   // | || [C.1.1] EX_BLD2 ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_SEAL_HALT);                                                 // | || [C.1.1] EX_WHL  ||
    const enum omnicode_seal_status final_st = omni_seal_t4_meet(card_st, OMNI_SEAL_ROLLBACK);                       // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_SEAL_HALT, OMNI_SEAL_ROLLBACK);                             // | || [C.1.1] EX_NM   ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC   ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RF2  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_OC   ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect Leaf 2 closing gate routing through Block 4 Flight Card before commit. */                 // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_seal_status omni_seal_execute(                                            // | || [C.1.1] FN_EX1  ||
    const omnicode_seal_cfg_t *cfg,                                                                                  // | || [C.1.1] FN_EX2  ||
    omnicode_seal_cfg_t *OMNI_RESTRICT out_cfg,                                                                      // | || [C.1.1] FN_EX3  ||
    omnicode_seal_source_t *OMNI_RESTRICT out_src,                                                                   // | || [C.1.1] FN_EX4  ||
    omnicode_seal_flight_card_t *OMNI_RESTRICT out_card                                                              // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_seal_execute_from(cfg, OMNI_SEAL_SRC_DATA, out_cfg, out_src, out_card);                              // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 probe proving Leaf 2 SHA-256/CT/Seal V2 Flight Card commits baton 0x07. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_seal_is_ready(void) OMNI_NOEXCEPT {                                           // | || [C.1.1] FN_RDY  ||
  const omnicode_seal_cfg_t act = OMNI_SEAL_DEFAULT_CFG;                                                             // | || [C.1.1] RDY_CF  ||
  omnicode_seal_flight_card_t card;                                                                                  // | || [C.1.1] RDY_CD  ||
  const enum omnicode_seal_status st = omni_seal_flight_card(&act, &card);                                           // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_SEAL_AWAIT) && (card.commit_ok != 0U)                                                           // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_SEAL_CUMULATIVE_MASK);                                                  // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes & Downstream Baton Consumers ]-----------------------| || [C.1.2] OMITTED ||
// || | [OMITTED] Pure header-only Leaf 2 exports zero .c TUs; baton 0x07 -> integrity.h, vault/, fs/, landmarks/.      | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> SHA-256/CT/Seal V2 & crc.h ok; pass baton 0x07 )       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, config hold or narrowed mode 0x02D3 ) | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> CRC/CT/hex/len/null/finalized 0x02CF..D2 ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> void rev, zero digest/payload, disarmed NULL_LOCK 02CD..CE)| || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Completion Seal, and Guard Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports HEADER_ID/SEALED=1 & closes C++/once-guard.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets integrity.h, fs/ & vault/ verify Leaf 2 identity & 0x07 baton readiness cleanly across C/ASM.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes extern "C" & header guard.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Seal Latch ]---------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[integrity.h (0x07), vault/, fs/, landmarks/]        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2D Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SEAL_HEADER_ID "omnicode.track0.bedrock.integrity.seal.h"                                               // | || [C.3.1] SEAL_ID ||
/** @brief Floor 2D Leaf 2 completion seal latch proving 0x07 integrity frontier closed cleanly. */                  // | || [C.3.1] DOC_SL  ||
#define OMNI_SEAL_SEALED OMNI_U_CONST(1)                                                                           // ==| || [C.3.1] SEALED1 ||
// || | ---[ C.3.2: Extern-C Closure & Canonical Header Once-Guard Closure ]------------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Verifies SHA-256 digests, constant-time matches & 88-character V2 scripture seals in   : || [C.5] HUMAN     ||
// ||   :   zero heap memory before passing the full 0x07 Floor 2D integrity baton up to integrity.h and VaultFS.       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over crc.h (0x03) + NIST/CT/V2      : || [C.5] ENGINE    ||
// ||   :   proofs, exporting OMNI_SEAL_HEADER_ID & OMNI_SEAL_SEALED=1 and closing extern "C" & once-guard at EOF.      : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; NIST SHA-256, CT & Seal V2 clear, baton 0x07 passed cleanly. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/config hold or narrowed mode (0x02D3). : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; CRC/CT/hex/len/finalized/null sink (0x02CF..0x02D2).  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; void rev, all-zero digest/payload or disarmed NULL_LOCK locked.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Deuteronomy 1:11 (open:WEB) [C20.44[-00++]]                                              : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh, the God of your fathers, make you a thousand times as many as you are, and bless you, as he"       : || [C.5] 3RD_TXT   ||
// ||   :   "has promised you!"                                                                                         : || [C.5] 3RD_TX2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_INTEGRITY_SEAL_H */
