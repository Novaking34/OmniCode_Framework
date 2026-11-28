// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 1 Leaf 1 Viewport & Surface Targets (C/C++/ASM)         | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 1 Leaf 1 Terminal, Serial, VGA & Framebuffer Viewports ]======================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/view.h                     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.chassis.view.h                                                           | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 1 Leaf 1 (Terminal, Serial, VGA & Framebuffer Viewport Targeting)        | ||                 ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_1                                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          Elastic 80/100/121/143 Column Stepdown, Row Floors & Surface Mode Targeting                      | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 1 Leaf 1)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding                                              | ||                 ||
// || | @scale         O(1) branchless viewport clamping & deterministic console surface selection                      | ||                 ||
// || | @seams         in: bedrock/prelude.h | out: bedrock/chassis/probe.h, bedrock/chassis/chassis.h                  | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Depends strictly on Floor 0 prelude.h; zero <stdio.h>, <stdlib.h>, or <string.h>.             | ||                 ||
// || |                3. Cols ladder 80 < 100 < 121 < 143 (+1 LF = 144 B) & rows 24 < 25 < 40 < 60 hold identically.   | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 7:6                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "And he made a porch of pillars; the length thereof was fifty cubits, and the breadth thereof thirty        : ||                 ||
// ||   :    cubits: and the porch was before them: and the other pillars and the thick beam were before them."[C36.192]: ||                 ||
// ||   : @scripture_web Ezekiel 40:16                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "There were closed windows to the lodges, and to their posts within the gate round about, and likewise to   : ||                 ||
// ||   :    the arches; and windows were round about inward;" [C88.109]                                                : ||                 ||
// ||   :   Coordinates: [C36.192[+0-0-]] (1 Kings 7:6) | [C88.109[00--0]] (Ezekiel 40:16)                              : ||                 ||
// ||   : @principle     Operator viewports step cleanly across serial, VGA, compact, and sovereign display widths      : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:709ba4f774c1619589b4f0a8:295119be78345e9b54e54cfc95a80d05ddfb477fe68e9019      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Picks the safest, clearest display size and mode whether running on a tiny serial    : || [M.8] HUMAN     ||
// ||   :     console (80x24), a classic VGA boot text screen (80x25), or a full widescreen Option A vault (143x60).    : ||                 ||
// ||   :   For Systems Programmers & Architects: Extracts viewport constants out of chassis.h and expands them with    : || [M.8] ENGINE    ||
// ||   :     row ladders, viewport tiers, surface mode IDs & vault-fit queries for future display/UI targeting.        : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Viewport Constants & Mode Pins  | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Domain | O.7 Model | O.8 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & Floor 1 View Leaf Revision | Z=0 THRESHOLD ]---------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_VIEW_H                                                                       // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_VIEW_H                                                                       // | || [PIN] GUARD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude Intake & Extern C Firewall | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] EXTERN_OP ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_OP_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Column, Row, Tier & Surface Mode Constants | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Rescue/serial TTY operator column width (80 cols) matching 5-Block trim. */                               // | || [O.3] DOC_V80   ||
#define OMNI_VIEW_COLS_RESCUE    OMNI_U_CONST(80)                                                                    // | || [O.3] VIEW_80   ||
/** @brief Compact code/terminal operator column width (100 cols). */                                                // | || [O.3] DOC_V100  ||
#define OMNI_VIEW_COLS_COMPACT   OMNI_U_CONST(100)                                                                   // | || [O.3] VIEW_100  ||
/** @brief Option A inner content room column budget (121 cols = 122 pillar - 1). */                                 // | || [O.3] DOC_V121  ||
#define OMNI_VIEW_COLS_CONTENT   OMNI_U_CONST(121)                                                                   // | || [O.3] VIEW_121  ||
/** @brief Full Option A Sovereign Vault column width (143 cols; +1 LF = 144 B record). */                           // | || [O.3] DOC_V143  ||
#define OMNI_VIEW_COLS_SOVEREIGN OMNI_U_CONST(143)                                                                   // | || [O.3] VIEW_143  ||
/** @brief Physical Option A Vault line byte span including 1 LF terminator (144 B). */                              // | || [O.3] DOC_VREC  ||
#define OMNI_VAULT_RECORD_BYTES  OMNI_U_CONST(144)                                                                   // | || [O.3] VAULT_B   ||
/** @brief Minimum VT100/serial TTY operator viewport height in text rows (24 rows). */                              // | || [O.3] DOC_R24   ||
#define OMNI_VIEW_ROWS_MIN       OMNI_U_CONST(24)                                                                    // | || [O.3] ROWS_24   ||
/** @brief Classic bare-metal 80x25 VGA text console row height (25 rows). */                                        // | || [O.3] DOC_R25   ||
#define OMNI_VIEW_ROWS_VGA       OMNI_U_CONST(25)                                                                    // | || [O.3] ROWS_25   ||
/** @brief Ideal ANSI compact workstation pane height in text rows (40 rows). */                                     // | || [O.3] DOC_R40   ||
#define OMNI_VIEW_ROWS_IDEAL     OMNI_U_CONST(40)                                                                    // | || [O.3] ROWS_40   ||
/** @brief Tall widescreen operator viewport row ceiling (60 rows). */                                               // | || [O.3] DOC_R60   ||
#define OMNI_VIEW_ROWS_TALL      OMNI_U_CONST(60)                                                                    // | || [O.3] ROWS_60   ||
/** @brief Viewport width tier 0: rescue/serial minimum (80..99 cols). */                                            // | || [O.3] DOC_VT0   ||
#define OMNI_VIEW_TIER_RESCUE    OMNI_U_CONST(0)                                                                     // | || [O.3] VT_0      ||
/** @brief Viewport width tier 1: compact code/TTY pane (100..120 cols). */                                          // | || [O.3] DOC_VT1   ||
#define OMNI_VIEW_TIER_COMPACT   OMNI_U_CONST(1)                                                                     // | || [O.3] VT_1      ||
/** @brief Viewport width tier 2: Option A content room (121..142 cols). */                                          // | || [O.3] DOC_VT2   ||
#define OMNI_VIEW_TIER_CONTENT   OMNI_U_CONST(2)                                                                     // | || [O.3] VT_2      ||
/** @brief Viewport width tier 3: full Option A Sovereign Vault (>=143 cols). */                                     // | || [O.3] DOC_VT3   ||
#define OMNI_VIEW_TIER_SOVEREIGN OMNI_U_CONST(3)                                                                     // | || [O.3] VT_3      ||
/** @brief Viewport tier trap sentinel when columns fall below 80-col rescue floor (0xFF). */                        // | || [O.3] DOC_VTN   ||
#define OMNI_VIEW_TIER_NULL      OMNI_U_CONST(0xFF)                                                                  // | || [O.3] VT_NULL   ||
/** @brief Viewport surface mode 0: headless / no attached display console. */                                       // | || [O.3] DOC_VM0   ||
#define OMNI_VIEW_MODE_HEADLESS       OMNI_U_CONST(0)                                                                // | || [O.3] VM_HEAD   ||
/** @brief Viewport surface mode 1: 80x24 rescue UART or serial TTY console. */                                      // | || [O.3] DOC_VM1   ||
#define OMNI_VIEW_MODE_SERIAL_TTY     OMNI_U_CONST(1)                                                                // | || [O.3] VM_SER    ||
/** @brief Viewport surface mode 2: bare-metal 80x25 VGA text memory console. */                                     // | || [O.3] DOC_VM2   ||
#define OMNI_VIEW_MODE_VGA_TEXT       OMNI_U_CONST(2)                                                                // | || [O.3] VM_VGA    ||
/** @brief Viewport surface mode 3: hosted 100..142 col ANSI terminal pane. */                                       // | || [O.3] DOC_VM3   ||
#define OMNI_VIEW_MODE_ANSI_COMPACT   OMNI_U_CONST(3)                                                                // | || [O.3] VM_ACMP   ||
/** @brief Viewport surface mode 4: full 143+ col Option A Sovereign ANSI console. */                                // | || [O.3] DOC_VM4   ||
#define OMNI_VIEW_MODE_ANSI_SOVEREIGN OMNI_U_CONST(4)                                                                // | || [O.3] VM_ASOV   ||
/** @brief Viewport surface mode 5: direct pixel framebuffer text/UI target. */                                      // | || [O.3] DOC_VM5   ||
#define OMNI_VIEW_MODE_FRAMEBUFFER    OMNI_U_CONST(5)                                                                // | || [O.3] VM_FB     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Viewport Defaults | Z=0 ENVELOPE ]----------------------------------------------------+ || [O.4] ENVELOPE  ||
/** @brief Overridable default boot column floor (80 rescue cols). */                                                // | || [O.4] DOC_DFC   ||
#ifndef OMNI_VIEW_DEFAULT_COLS                                                                                       // | || [O.4] CHK_DFC   ||
#define OMNI_VIEW_DEFAULT_COLS OMNI_VIEW_COLS_RESCUE                                                                 // | || [O.4] SET_DFC   ||
#endif /* OMNI_VIEW_DEFAULT_COLS */                                                                                  // | || [O.4] END_DFC   ||
/** @brief Overridable default boot row floor (24 serial rows). */                                                   // | || [O.4] DOC_DFR   ||
#ifndef OMNI_VIEW_DEFAULT_ROWS                                                                                       // | || [O.4] CHK_DFR   ||
#define OMNI_VIEW_DEFAULT_ROWS OMNI_VIEW_ROWS_MIN                                                                    // | || [O.4] SET_DFR   ||
#endif /* OMNI_VIEW_DEFAULT_ROWS */                                                                                  // | || [O.4] END_DFR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Host View Envelope Pins | Z=0 HOST ]------------------------------------------------------------+ || [O.5] HOST      ||
/** @brief Static baseline column budget exposed safely across hosted & freestanding builds. */                      // | || [O.5] DOC_HV    ||
#define OMNI_VIEW_HOST_DEFAULT_COLS OMNI_VIEW_DEFAULT_COLS                                                           // | || [O.5] HOST_VC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO probe.h ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : POD ChassisProbe descriptor lives in Floor 1 Leaf 3 (chassis/probe.h); view.h keeps scalar pins & rules.      : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Defines clean display widths and modes from tiny serial consoles up to full screens.   : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Gives future renderers & TTY/VGA targets deterministic column, row,     : || [O.7] ENGINE    ||
// ||   :   tier, and surface-mode routing independent of silicon cache/SIMD calibration in chassis/cells.h.            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=O.6                         : || [O.8] POSTURE2  ||
// ||   : Viewport geometry & mode constants settled; yielding cleanly to Block 3 selector and surface classifiers.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Viewport Clamps & Surface Mode Rules       | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Col/Row Clamps | [B.2] Tier & Vault Fit | [B.3] Surface Mode Router | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Col/Row Clamps     : `omni_chassis_select_view_cols` & `omni_chassis_select_view_rows`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Tier & Vault Fit   : `omni_chassis_classify_view_tier` & `omni_chassis_view_fits_vault`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Surface Mode Route : `omni_chassis_select_view_mode` & `omni_chassis_view_mode_name`.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract     : Pure viewport routing boundary with zero heap or OS syscalls.           | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Elastic Viewport Column & Row Stepdowns | Z=0 CLAMP ]-----------------------------------------+ || [B.1] CLAMP     ||
/// @brief Select canonical 143/121/100/80 operator viewport width for measured term_cols.                           // | || [B.1] DOC_VW1   ||
/// @note Everyday: Keeps Sovereign frames sharp on wide screens and steps down to 80.                               // | || [B.1] DOC_VW2   ||
/// @note Systems: Monotonic step-down across VIEW_COLS_{SOVEREIGN,CONTENT,COMPACT,RESCUE}.                          // | || [B.1] DOC_VW3   ||
/// @param[in] term_cols Available display or terminal column count measured on the host.                            // | || [B.1] DOC_VW4   ||
/// @return Canonical column budget clamped to {143, 121, 100, 80}.                                                  // | || [B.1] DOC_VW5   ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1] FN_VW1    ||
omni_chassis_select_view_cols(uint16_t term_cols) OMNI_NOEXCEPT {                                                    // | || [B.1] FN_VW2    ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN) {                                                             // | || [B.1] IF_143    ||
    return (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                                       // | || [B.1] RET_143   ||
  }                                                                                                                  // | || [B.1] END_143   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_CONTENT) {                                                               // | || [B.1] IF_121    ||
    return (uint16_t)OMNI_VIEW_COLS_CONTENT;                                                                         // | || [B.1] RET_121   ||
  }                                                                                                                  // | || [B.1] END_121   ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT) {                                                               // | || [B.1] IF_100    ||
    return (uint16_t)OMNI_VIEW_COLS_COMPACT;                                                                         // | || [B.1] RET_100   ||
  }                                                                                                                  // | || [B.1] END_100   ||
  return (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                            // | || [B.1] RET_80    ||
}                                                                                                                    // | || [B.1] END_VW    ||
/// @brief Select canonical 60/40/25/24 viewport row ceiling for measured term_rows.                                 // | || [B.1] DOC_RW1   ||
/// @note Everyday: Chooses safe text height across 24-row serial, 25-row VGA, and taller panes.                     // | || [B.1] DOC_RW2   ||
/// @note Systems: Monotonic step-down across VIEW_ROWS_{TALL,IDEAL,VGA,MIN}.                                        // | || [B.1] DOC_RW3   ||
/// @param[in] term_rows Available console or framebuffer row count.                                                 // | || [B.1] DOC_RW4   ||
/// @return Canonical row count clamped to {60, 40, 25, 24}.                                                         // | || [B.1] DOC_RW5   ||
OMNI_NODISCARD static inline uint16_t                                                                                // | || [B.1] FN_RW1    ||
omni_chassis_select_view_rows(uint16_t term_rows) OMNI_NOEXCEPT {                                                    // | || [B.1] FN_RW2    ||
  if (term_rows >= (uint16_t)OMNI_VIEW_ROWS_TALL) {                                                                  // | || [B.1] IF_60     ||
    return (uint16_t)OMNI_VIEW_ROWS_TALL;                                                                            // | || [B.1] RET_60    ||
  }                                                                                                                  // | || [B.1] END_60    ||
  if (term_rows >= (uint16_t)OMNI_VIEW_ROWS_IDEAL) {                                                                 // | || [B.1] IF_40     ||
    return (uint16_t)OMNI_VIEW_ROWS_IDEAL;                                                                           // | || [B.1] RET_40    ||
  }                                                                                                                  // | || [B.1] END_40    ||
  if (term_rows >= (uint16_t)OMNI_VIEW_ROWS_VGA) {                                                                   // | || [B.1] IF_25     ||
    return (uint16_t)OMNI_VIEW_ROWS_VGA;                                                                             // | || [B.1] RET_25    ||
  }                                                                                                                  // | || [B.1] END_25    ||
  return (uint16_t)OMNI_VIEW_ROWS_MIN;                                                                               // | || [B.1] RET_24    ||
}                                                                                                                    // | || [B.1] END_RW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Viewport Tier Classification & Vault Fit Predicates | Z=0 CLASSIFIER ]----------------------+ || [B.2] CLASSIFY  ||
/// @brief Classify raw terminal column count into OMNI_VIEW_TIER_{0..3} or VIEW_TIER_NULL (0xFF).                   // | || [B.2] DOC_VT1B  ||
/// @note Everyday: Rates if a screen fits Sovereign, Content, Compact, Rescue, or too narrow.                       // | || [B.2] DOC_VT2B  ||
/// @note Systems: Returns 0xFF if term_cols < 80 instead of clamping below hard rescue floor.                       // | || [B.2] DOC_VT3B  ||
/// @param[in] term_cols Available terminal column count.                                                            // | || [B.2] DOC_VT4B  ||
/// @return Tier 0..3 or OMNI_VIEW_TIER_NULL (0xFF) if below 80 rescue columns.                                      // | || [B.2] DOC_VT5B  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2] FN_VT1    ||
omni_chassis_classify_view_tier(uint16_t term_cols) OMNI_NOEXCEPT {                                                  // | || [B.2] FN_VT2    ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN) {                                                             // | || [B.2] VT_IF3    ||
    return (uint8_t)OMNI_VIEW_TIER_SOVEREIGN;                                                                        // | || [B.2] VT_R3     ||
  }                                                                                                                  // | || [B.2] VT_E3     ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_CONTENT) {                                                               // | || [B.2] VT_IF2    ||
    return (uint8_t)OMNI_VIEW_TIER_CONTENT;                                                                          // | || [B.2] VT_R2     ||
  }                                                                                                                  // | || [B.2] VT_E2     ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT) {                                                               // | || [B.2] VT_IF1    ||
    return (uint8_t)OMNI_VIEW_TIER_COMPACT;                                                                          // | || [B.2] VT_R1     ||
  }                                                                                                                  // | || [B.2] VT_E1     ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_RESCUE) {                                                                // | || [B.2] VT_IF0    ||
    return (uint8_t)OMNI_VIEW_TIER_RESCUE;                                                                           // | || [B.2] VT_R0     ||
  }                                                                                                                  // | || [B.2] VT_E0     ||
  return (uint8_t)OMNI_VIEW_TIER_NULL;                                                                               // | || [B.2] VT_NULL   ||
}                                                                                                                    // | || [B.2] END_VT    ||
/// @brief Return true if viewport fits an un-wrapped 143-col Option A Vault frame cleanly.                          // | || [B.2] DOC_FV1   ||
/// @note Everyday: Tells UI layers if full wide frames fit cleanly without terminal wrap.                           // | || [B.2] DOC_FV2   ||
/// @note Systems: Checks term_cols >= 143 && term_rows >= 24 without assuming hosted ANSI support.                  // | || [B.2] DOC_FV3   ||
/// @param[in] term_cols Available viewport columns.                                                                 // | || [B.2] DOC_FV4   ||
/// @param[in] term_rows Available viewport rows.                                                                    // | || [B.2] DOC_FV5   ||
/// @return True when full Option A Sovereign Vault frames fit cleanly without line wrap.                            // | || [B.2] DOC_FV6   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2] FN_FV1    ||
omni_chassis_view_fits_vault(uint16_t term_cols, uint16_t term_rows) OMNI_NOEXCEPT {                                 // | || [B.2] FN_FV2    ||
  return (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN)                                                           // | || [B.2] RET_FV_A  ||
      && (term_rows >= (uint16_t)OMNI_VIEW_ROWS_MIN);                                                                // | || [B.2] RET_FV_B  ||
}                                                                                                                    // | || [B.2] END_FV    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Target Surface Mode Router & Labels | Z=0 TARGET SURFACE ]------------------------------------+ || [B.3] MODE      ||
/// @brief Resolve surface mode from viewport cols, rows, hosted flag & framebuffer presence.                        // | || [B.3] DOC_VM1B  ||
/// @note Everyday: Picks headless, serial, VGA text, ANSI terminal, or framebuffer surface cleanly.                 // | || [B.3] DOC_VM2B  ||
/// @note Systems: Enables cross-target console/framebuffer routing without driver globals.                          // | || [B.3] DOC_VM3B  ||
/// @param[in] term_cols Measured surface columns (0 when headless).                                                 // | || [B.3] DOC_VM4B  ||
/// @param[in] term_rows Measured surface rows (0 when headless).                                                    // | || [B.3] DOC_VM5B  ||
/// @param[in] hosted_env Non-zero under hosted ANSI OS, 0 under bare-metal/UEFI.                                    // | || [B.3] DOC_VM6B  ||
/// @param[in] has_fb Non-zero when a linear pixel framebuffer target is attached.                                   // | || [B.3] DOC_VM7B  ||
/// @return Canonical OMNI_VIEW_MODE_* surface identifier (0..5).                                                    // | || [B.3] DOC_VM8B  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.3] FN_VM1    ||
omni_chassis_select_view_mode(                                                                                       // | || [B.3] FN_VM2    ||
    uint16_t term_cols, uint16_t term_rows, uint8_t hosted_env, uint8_t has_fb                                       // | || [B.3] FN_VM3    ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3] FN_VM4    ||
  if (term_cols == (uint16_t)0U || term_rows == (uint16_t)0U) {                                                      // | || [B.3] VM_CHK_HD ||
    return (uint8_t)OMNI_VIEW_MODE_HEADLESS;                                                                         // | || [B.3] VM_R_HD   ||
  }                                                                                                                  // | || [B.3] VM_END_HD ||
  if (has_fb != (uint8_t)0U) {                                                                                       // | || [B.3] VM_CHK_FB ||
    return (uint8_t)OMNI_VIEW_MODE_FRAMEBUFFER;                                                                      // | || [B.3] VM_R_FB   ||
  }                                                                                                                  // | || [B.3] VM_END_FB ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_SOVEREIGN && hosted_env != (uint8_t)0U) {                                // | || [B.3] VM_CHK_SV ||
    return (uint8_t)OMNI_VIEW_MODE_ANSI_SOVEREIGN;                                                                   // | || [B.3] VM_R_SV   ||
  }                                                                                                                  // | || [B.3] VM_END_SV ||
  if (term_cols >= (uint16_t)OMNI_VIEW_COLS_COMPACT && hosted_env != (uint8_t)0U) {                                  // | || [B.3] VM_CHK_AC ||
    return (uint8_t)OMNI_VIEW_MODE_ANSI_COMPACT;                                                                     // | || [B.3] VM_R_AC   ||
  }                                                                                                                  // | || [B.3] VM_END_AC ||
  if (hosted_env == (uint8_t)0U && term_rows >= (uint16_t)OMNI_VIEW_ROWS_VGA) {                                      // | || [B.3] VM_CHK_VG ||
    return (uint8_t)OMNI_VIEW_MODE_VGA_TEXT;                                                                         // | || [B.3] VM_R_VG   ||
  }                                                                                                                  // | || [B.3] VM_END_VG ||
  return (uint8_t)OMNI_VIEW_MODE_SERIAL_TTY;                                                                         // | || [B.3] VM_R_SER  ||
}                                                                                                                    // | || [B.3] END_VM    ||
/// @brief Map numeric OMNI_VIEW_MODE_* surface identifier to canonical lowercase static name.                       // | || [B.3] DOC_VN1   ||
/// @note Everyday: Returns plain names like "serial_tty", "vga_text", or "ansi_sovereign".                          // | || [B.3] DOC_VN2   ||
/// @note Systems: Pure read-only static string table matching Rust chassis::view::view_mode_name().                 // | || [B.3] DOC_VN3   ||
/// @param[in] mode Surface identifier (OMNI_VIEW_MODE_*).                                                           // | || [B.3] DOC_VN4   ||
/// @return Non-null static ASCII label identifying the selected viewport surface.                                   // | || [B.3] DOC_VN5   ||
OMNI_NODISCARD static inline const char *omni_chassis_view_mode_name(uint8_t mode) OMNI_NOEXCEPT {                   // | || [B.3] FN_VN     ||
  switch (mode) {                                                                                                    // | || [B.3] SW_VN     ||
  case 0U: return "headless";                                                                                        // | || [B.3] VN_0      ||
  case 1U: return "serial_tty";                                                                                      // | || [B.3] VN_1      ||
  case 2U: return "vga_text";                                                                                        // | || [B.3] VN_2      ||
  case 3U: return "ansi_compact";                                                                                    // | || [B.3] VN_3      ||
  case 4U: return "ansi_sovereign";                                                                                  // | || [B.3] VN_4      ||
  case 5U: return "framebuffer";                                                                                     // | || [B.3] VN_5      ||
  default: return "unknown";                                                                                         // | || [B.3] VN_DEF    ||
  }                                                                                                                  // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] END_VN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps screen sizing and terminal/VGA surface routing clean and self-contained.         : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure branchless viewport rules above prelude.h without silicon leakage. : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_heap=true|omni_null=true|no_leak=true                  : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Viewport ABI DAR Cell   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Viewport DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]---------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 3 OMNI_STATIC_ASSERT pins locking 80..143/144, rows 24..60 & tiers.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_chassis_view_self_audit` proves cols, rows, tiers & modes.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Default Tripwire      : Compile-time tripwire on overridable boot col/row defaults.          | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Contract Handshake    : Clean viewport DAR closure before probe.h & chassis.h composition.   | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Three Compile-Time Viewport & Row Calipers | Z=0 CALIBERS ]-----------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_VW_A  ||
    (OMNI_VIEW_COLS_RESCUE == OMNI_U_CONST(80)) && (OMNI_VIEW_COLS_COMPACT == OMNI_U_CONST(100))                     // | || [A.1] PIN_VW_B  ||
        && (OMNI_VIEW_COLS_CONTENT == OMNI_U_CONST(121))                                                             // | || [A.1] PIN_VW_C  ||
        && (OMNI_VIEW_COLS_SOVEREIGN == OMNI_U_CONST(143))                                                           // | || [A.1] PIN_VW_D  ||
        && (OMNI_VAULT_RECORD_BYTES == OMNI_U_CONST(144)),                                                           // | || [A.1] PIN_VW_E  ||
    chassis_view_cols_and_vault_pin, "80/100/121/143 viewports & 144B Option A Vault must hold"                      // | || [A.1] PIN_VW_M  ||
);                                                                                                                 // ==| || [A.1] PIN_VW_X  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RW_A  ||
    (OMNI_VIEW_ROWS_MIN < OMNI_VIEW_ROWS_VGA) && (OMNI_VIEW_ROWS_VGA < OMNI_VIEW_ROWS_IDEAL)                         // | || [A.1] PIN_RW_B  ||
        && (OMNI_VIEW_ROWS_IDEAL < OMNI_VIEW_ROWS_TALL),                                                             // | || [A.1] PIN_RW_C  ||
    chassis_view_rows_ladder_pin, "24 < 25 < 40 < 60 viewport row ladder must stay monotonic"                        // | || [A.1] PIN_RW_M  ||
);                                                                                                                 // ==| || [A.1] PIN_RW_X  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_VT_A  ||
    (OMNI_VIEW_TIER_RESCUE < OMNI_VIEW_TIER_SOVEREIGN)                                                               // | || [A.1] PIN_VT_B1 ||
        && (OMNI_VIEW_TIER_NULL == OMNI_U_CONST(0xFF)),                                                              // | || [A.1] PIN_VT_B2 ||
    chassis_view_tier_and_null_pin, "Viewport tiers 0..3 & NULL=0xFF must hold"                                      // | || [A.1] PIN_VT_M  ||
);                                                                                                                 // ==| || [A.1] PIN_VT_X  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Viewport & Surface Self-Audit | Z=0 RUNTIME PROBE ]-------------------------+ || [A.2] AUDIT     ||
/// @brief Verify col/row clamping, tier classification, vault fit & surface mode routing.                           // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks 79..143 screens and serial/VGA/ANSI modes cleanly.                                        // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only non-destructive edge probe across viewports, rows, tiers & modes.                      // | || [A.2] DOC_SA3   ||
/// @return True when all viewport boundaries and surface modes verify cleanly.                                      // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_chassis_view_self_audit(void) OMNI_NOEXCEPT {                                 // | || [A.2] FN_SELF   ||
  const bool cols_ok = (omni_chassis_select_view_cols(79U) == 80U)                                                   // | || [A.2] CHK_C79   ||
      && (omni_chassis_select_view_cols(100U) == 100U)                                                               // | || [A.2] CHK_C100  ||
      && (omni_chassis_select_view_cols(121U) == 121U)                                                               // | || [A.2] CHK_C121  ||
      && (omni_chassis_select_view_cols(143U) == 143U);                                                              // | || [A.2] CHK_C143  ||
  const bool rows_ok = (omni_chassis_select_view_rows(0U) == 24U)                                                    // | || [A.2] CHK_R0    ||
      && (omni_chassis_select_view_rows(25U) == 25U) && (omni_chassis_select_view_rows(40U) == 40U)                  // | || [A.2] CHK_R25   ||
      && (omni_chassis_select_view_rows(80U) == 60U);                                                                // | || [A.2] CHK_R80   ||
  const bool tier_ok = (omni_chassis_classify_view_tier(79U) == (uint8_t)OMNI_VIEW_TIER_NULL)                        // | || [A.2] CHK_T79   ||
      && (omni_chassis_classify_view_tier(143U) == (uint8_t)OMNI_VIEW_TIER_SOVEREIGN)                                // | || [A.2] CHK_T143  ||
      && omni_chassis_view_fits_vault(143U, 24U) && !omni_chassis_view_fits_vault(142U, 24U);                        // | || [A.2] CHK_FV    ||
  const bool mode_ok =                                                                                               // | || [A.2] CHK_M_A   ||
      (omni_chassis_select_view_mode(0U, 24U, 1U, 0U) == (uint8_t)OMNI_VIEW_MODE_HEADLESS)                           // | || [A.2] CHK_MHD   ||
      && (omni_chassis_select_view_mode(80U, 25U, 0U, 0U) == (uint8_t)OMNI_VIEW_MODE_VGA_TEXT)                       // | || [A.2] CHK_MVGA  ||
      && (omni_chassis_select_view_mode(143U, 40U, 1U, 0U)                                                           // | || [A.2] CHK_MSOVA ||
          == (uint8_t)OMNI_VIEW_MODE_ANSI_SOVEREIGN)                                                                 // | || [A.2] CHK_MSOVB ||
      && (omni_chassis_select_view_mode(100U, 40U, 1U, 1U) == (uint8_t)OMNI_VIEW_MODE_FRAMEBUFFER)                   // | || [A.2] CHK_MFB   ||
      && (omni_chassis_view_mode_name(4U)[0] == 'a')                                                                 // | || [A.2] CHK_MNM_A ||
      && (omni_chassis_view_mode_name(99U)[0] == 'u');                                                               // | || [A.2] CHK_MNM_B ||
  return cols_ok && rows_ok && tier_ok && mode_ok;                                                                   // | || [A.2] SELF_DONE ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Default Console Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]--------------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: 80x24 rescue | Throw: VIEW_TIER_NULL <80 | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)                 : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_VIEW_DEFAULT_COLS >= OMNI_VIEW_COLS_RESCUE)                                                                // | || [A.3] WIRE_2A   ||
        && (OMNI_VIEW_DEFAULT_ROWS >= OMNI_VIEW_ROWS_MIN),                                                           // | || [A.3] WIRE_2B   ||
    chassis_view_default_bounds_wire,                                                                                // | || [A.3] WIRE_3    ||
    "Tripwire: default boot viewport must satisfy 80x24 rescue minimum"                                              // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Classify screen column fit via Catch / Throw / Tripwire triad (+1, 0, -1, NULL=-2).                       // | || [A.3] DOC_TG1   ||
/// @param[in] term_cols Candidate terminal columns.                                                                 // | || [A.3] DOC_TG2   ||
/// @return +1 (143 Sovereign), 0 (80..142 await), -1 (<80 rollback), or -2 (halt on audit failure).                 // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_chassis_view_triad_gate(uint16_t term_cols) OMNI_NOEXCEPT {                    // | || [A.3] FN_TG     ||
  uint8_t tier;                                                                                                      // | || [A.3] VAR_TIER  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_view_self_audit(), -2);                                                            // | || [A.3] TG_WIRE   ||
  tier = omni_chassis_classify_view_tier(term_cols);                                                                 // | || [A.3] TG_CLS    ||
  OMNI_THROW_IF(tier == (uint8_t)OMNI_VIEW_TIER_NULL, -1);                                                           // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(tier == (uint8_t)OMNI_VIEW_TIER_SOVEREIGN, 1, 0);                                             // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms screen column/row clamps and display surfaces pass cleanly.                   : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile checks (3 asserts + 1 wire) & view self-audit cleanly.  : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Viewport Epilogue    | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_CHASSIS_VIEW_HEADER_ID & 4 T4 switch states.                  | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before upper leaves.| || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 1 Leaf 1 identity seal matching Block 1 @id. */                                   // | || [C.1] DOC_ID    ||
#define OMNI_CHASSIS_VIEW_HEADER_ID "omnicode.track0.bedrock.chassis.view.h"                                         // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 80/100/121/143 cols, 24..60 rows, Vault fit & 0..5 surface mode router )   | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Rescue 80x24 serial or 80x25 VGA fallback safely holding Option A legible )         | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Viewport <80 cols flagged as VIEW_TIER_NULL 0xFF instead of wrapping silently )     | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupt Option A 143+1=144 geometry or sub-80x24 default boot tripwire )            | || [C.1] POS_4     ||
// || | - batons   : bedrock/chassis/probe.h | bedrock/chassis/chassis.h | readers/readers.h | terminal targets         | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms screen column/row clamps and display surfaces seal cleanly for future layers. : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before cells.h & probe.h.       : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key 1 Corinthians 10:27 (open:WEB) [C117.171[+-0--]]                                         : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_VIEW_H */
