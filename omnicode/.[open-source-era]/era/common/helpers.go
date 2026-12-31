// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA SHARED COMMON HELPERS  | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 0-dep Go 1.26 stdlib chassis & seams.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          omnicode/.[open-source-era]/era/common/helpers.go                                                | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.common                                                              | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 2B (`0x0002`) - Shared Atomic I/O, Path Confinement & Secret Redaction     | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router, BIOS Bridge & OmniCode MCP (`omni-era`)              | || [M.4] SYSTEM    ||
// || | @role          Provide Atomic Writes, Repo Path Firewall, UTF-8 Clamping, Thought Hygiene & Secret Scrubbing    | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte/UTF-8 scrubbing, O(1) path confinement & NVMe-sparing diffed file writes   | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:2b baton:0x0002 cgo:false          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/errcode + common/types.go | out: era/{guard,memory,toolbelt,cognition,bios,mcp,proxy}    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. `ConfineToRepo` strictly blocks `..` and symlink traversal outside RepoRoot (`E-ERA-0103`).   | || [M.6] INVAR 2   ||
// || |                3. `ScrubSecrets` strips `AQ.*`, `AIza*`, `sk-*`, Bearer & `.env` values cleanly.                | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 54:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Behold, God is mine helper: the Lord is with them that uphold my soul." [C60.149[0+00+]]                   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Acts 2:44                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "All who believed were together, and had all things in common." [C111.28[-0--0]]                            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C60.149[0+00+]] (Psalms 54:4) | [C111.28[-0--0]] (Acts 2:44) dual-witness anchor              : || [Z:-1] ANCHOR   ||
// ||   : @principle     Shared helpers and common path guards uphold every subpackage cleanly without duplication.     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7cb777b3900b5da1326a242f:41e4574b601894e6b945277ebd618b7e811f04c22a0bf7ba      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps file writes gentle on your SSD, blocks unsafe path escapes, and scrubs secret  : || [M.8] HUMAN     ||
// ||   :     API keys cleanly from every log, transcript, and error snippet across the entire bridge.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Unifies `WriteFileIfChanged`, `ConfineToRepo`, `ClampUTF8HeadTail`,            : || [M.8] INTERMED  ||
// ||   :     `ScrubSecrets`, `ClassifyKeyFormat`, and Gemma-4 thought stripping into one pure Rung-2B Go package.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Eliminates duplicate security & text utilities across Rungs 3..10,    : || [M.8] ENGINE    ||
// ||   :     interlocking on `errcode.ErrcodeSealed` and releasing cumulative Rung-2 baton `0x0002` in Block 5.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-2B common helper contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to B2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-2B Common Intake & Regexes  | [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Caps | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2B Common Helper Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-2B shared common helpers (`era/common/helpers.go`).           | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package common` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + dot-free `era/errcode` ONLY (zero CGO/external deps).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Scrub Caps   : Rev 5, baton `0x0002`, error snippet cap & diagnostic codes.         | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Regex, Card & Proof : Precompiled secret regexes, `CommonFlightCard` & 16B Proof Sheet.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package common` Rung-2B shared atomic I/O, path firewall, UTF-8 clamping & scrubbing.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated security and text helpers across guard, memory, toolbelt, proxy & MCP.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses strictly Go stdlib and `omnicode/open_source_era/era/errcode` under 4-space Option A framing.  | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package common provides shared zero-dep atomic writes, repo path confinement, UTF-8 clamping,                     // | || [O.1] PKG_DOC1  ||
// secret redaction, and Gemma-4 payload hygiene primitives across Rungs 3..12.                                      // | || [O.1] PKG_DOC2  ||
package common                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus Rung-1 `omnicode/open_source_era/era/errcode`.                       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward layering (`Rung 2 -> Rung 1`) verified statically by the Go compiler.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Zero external packages, zero CGO, and zero imports from Rungs 3..12.                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1 Import Block ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "regexp"                                                                                                         // | || [O.2] STD_RE    ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "unicode/utf8"                                                                                                   // | || [O.2] STD_UTF8  ||
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] INT_ERR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton, Scrubbing & Host Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, Rung-2 baton `0x0002`, error snippet cap & diagnostic codes.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps error-snippet lengths and corridor bounds static and audited ahead of runtime helpers.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyCommonCalipers()` inside Block 4.           | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Baton, Snippet Cap & Diagnostic Constants ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Baton & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // CommonInterfaceRev locks the canonical OmniCode ABI revision across Rung-2B common helpers.                   // | || [O.3] DOC_REV   ||
    CommonInterfaceRev uint32 = 5                                                                                  // ==| || [PIN] REV=5     ||
    // CommonWordMinBits locks the survival minimum binary word width (16 bits).                                     // | || [O.3] DOC_WMIN  ||
    CommonWordMinBits uint32 = 16                                                                                    // | || [PIN] W_MIN=16  ||
    // CommonWordMaxBits locks the ceiling binary word width (64 bits).                                              // | || [O.3] DOC_WMAX  ||
    CommonWordMaxBits uint32 = 64                                                                                    // | || [PIN] W_MAX=64  ||
    // CommonTritMinLanes locks the survival minimum dual-rail trit count (8 trits = 16 bits).                       // | || [O.3] DOC_TMIN  ||
    CommonTritMinLanes uint32 = 8                                                                                    // | || [PIN] T_MIN=8   ||
    // CommonTritMaxLanes locks the ceiling dual-rail trit count (32 trits = 64 bits).                               // | || [O.3] DOC_TMAX  ||
    CommonTritMaxLanes uint32 = 32                                                                                   // | || [PIN] T_MAX=32  ||
    // CommonFallbackMinCap is the bare-minimum rescue capacity floor (16).                                          // | || [O.3] DOC_MINC  ||
    CommonFallbackMinCap uint32 = 16                                                                                 // | || [PIN] MIN_CAP   ||
    // CommonIdealCap is the default balanced workstation capacity target (64).                                      // | || [O.3] DOC_IDLC  ||
    CommonIdealCap uint32 = 64                                                                                       // | || [DFLT] IDEAL=64 ||
    // CommonMaxCap is the inclusive upper capacity ceiling (256).                                                   // | || [O.3] DOC_MAXC  ||
    CommonMaxCap uint32 = 256                                                                                        // | || [PIN] MAX_CAP   ||
    // CommonBufferCap selects the active default capacity bounded to CommonIdealCap.                                // | || [O.3] DOC_BUFC  ||
    CommonBufferCap uint32 = CommonIdealCap                                                                          // | || [DFLT] BUF_CAP  ||
    // CommonBatonBit is the disjoint Rung-2 earned baton bit rolled up by era/era.go (0x0002).                      // | || [O.3] DOC_BAT   ||
    CommonBatonBit uint32 = 0x0002                                                                                 // ==| || [PIN] BIT=0x02  ||
    // MaxSanitizedErrBytes bounds redacted upstream error snippets cleanly (180 bytes).                             // | || [O.3] DOC_ERRB  ||
    MaxSanitizedErrBytes int = 180                                                                                   // | || [PIN] ERR<=180  ||
    // CommonHostOS reports the target operating system name supplied by Go runtime.                                 // | || [O.3] DOC_HOS   ||
    CommonHostOS string = runtime.GOOS                                                                               // | || [HOST] OS       ||
    // CommonHostArch reports the target CPU architecture name supplied by Go runtime.                               // | || [O.3] DOC_HARCH ||
    CommonHostArch string = runtime.GOARCH                                                                           // | || [HOST] ARCH     ||
    // CommonErrOk marks a clean zero-error Rung-2B diagnostic code (0).                                             // | || [O.3] DOC_E0    ||
    CommonErrOk uint16 = 0                                                                                           // | || [ERR] OK=0      ||
    // CommonErrFault marks a recoverable path or bounds violation [E-ERA-0103] (103).                               // | || [O.3] DOC_E1    ||
    CommonErrFault uint16 = 103                                                                                      // | || [ERR] FLT=103   ||
    // CommonErrTripwire marks a fail-closed Rung-2B preflight tripwire halt [E-ERA-0102] (102).                     // | || [O.3] DOC_E2    ||
    CommonErrTripwire uint16 = 102                                                                                 // ==| || [ERR] TRP=102   ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Secret Scrub Regexes, Sentinel Errors, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Precompiles secret scrubbers & defines `ErrPathEscape`, `CommonFlightCard` & 16B `CommonProofSheet`.| || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Compiles redaction patterns once and anchors Block 4 -> Block 5 earned-baton telemetry cleanly.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `CommonProofSheet` seals 16 bytes in Block 4 `A.5`; `CommonFlightCard` gates Block 5 commits.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Precompiled Scrubbers, Sentinels, Flight Card & 16B Proof Sheet ([STD]) ]-------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Compiled Secret Regexes, Errors & Earned-Baton PODs ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
var (                                                                                                                // | || [O.4] VAR_OPN   ||
    // ErrPathEscape signals a blocked path traversal outside RepoRoot [E-ERA-0103].                                 // | || [O.4] DOC_EPE   ||
    ErrPathEscape = errors.New("[E-ERA-0103] path escapes workspace repository boundary")                            // | || [O.4] ERR_PE    ||
    // ErrCommonBlocked signals that Block 4 Rung-2B preflight refused execution [E-ERA-0102].                       // | || [O.4] DOC_ECB   ||
    ErrCommonBlocked = errors.New("[E-ERA-0102] common helper engine blocked by Block 4 preflight")                  // | || [O.4] ERR_CB    ||
    // reSecretAQ redacts Google AI Studio `AQ.*` auth keys across logs and transcripts.                             // | || [O.4] DOC_RAQ   ||
    reSecretAQ = regexp.MustCompile(`AQ\.[A-Za-z0-9._-]{10,}`)                                                       // | || [O.4] RE_AQ     ||
    // reSecretAIza redacts Google API `AIza*` keys across logs and transcripts.                                     // | || [O.4] DOC_RAIZ  ||
    reSecretAIza = regexp.MustCompile(`AIza[0-9A-Za-z_-]{10,}`)                                                      // | || [O.4] RE_AIZA   ||
    // reSecretSK redacts OpenAI/OpenRouter `sk-*` keys across logs and transcripts.                                 // | || [O.4] DOC_RSK   ||
    reSecretSK = regexp.MustCompile(`\bsk-[A-Za-z0-9._-]{10,}`)                                                      // | || [O.4] RE_SK     ||
    // reSecretBearer redacts inline HTTP `Bearer <token>` credentials cleanly.                                      // | || [O.4] DOC_RBR   ||
    reSecretBearer = regexp.MustCompile(`(?i)\bBearer\s+[A-Za-z0-9._-]{12,}`)                                        // | || [O.4] RE_BR     ||
)                                                                                                                    // | || [O.4] VAR_END   ||
// CommonFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry for helpers.go.                  // | || [O.4] DOC_FC    ||
type CommonFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x0002` when Block 4 proof clears).                                 // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner common verdict (+1, 0, -1, -2).                                                          // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CommonProofSheet is a 16-byte value POD sealing Block 4 Rung-2B criteria & earned baton.                          // | || [O.4] DOC_PS    ||
type CommonProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
    // EarnedBaton holds CommonBatonBit (0x0002) iff Validity > 0 and T4Verdict >= 0.                                // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to CommonErrOk/Fault/Tripwire [E-ERA-0102..0103] (bytes 6..7).                     // | || [O.4] PS_D3     ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    // Sec1Verify records Section 1 Always-Pass caliper verdict (+1/-1/-2; byte 8).                                  // | || [O.4] PS_D4     ||
    Sec1Verify int8                                                                                                  // | || [POD] PS_SEC1   ||
    // Sec2Validate records Section 2 Never-Fail preflight verdict (+1/-1; byte 9).                                  // | || [O.4] PS_D5     ||
    Sec2Validate int8                                                                                                // | || [POD] PS_SEC2   ||
    // Sec3Triad records Section 3 Triad-Gate live verdict (+1/0/-1/-2; byte 10).                                    // | || [O.4] PS_D6     ||
    Sec3Triad int8                                                                                                   // | || [POD] PS_SEC3   ||
    // Sec4Emerge records Section 4 Emergence readiness verdict (+1/-1; byte 11).                                    // | || [O.4] PS_D7     ||
    Sec4Emerge int8                                                                                                  // | || [POD] PS_SEC4   ||
    // Validity records structural validity (+1 valid, -1 invalid, -2 halt; byte 12).                                // | || [O.4] PS_D8     ||
    Validity int8                                                                                                    // | || [POD] PS_VALID  ||
    // Soundness records runtime soundness (+1 full, 0 await, -1 fault; byte 13).                                    // | || [O.4] PS_D9     ||
    Soundness int8                                                                                                   // | || [POD] PS_SOUND  ||
    // T4Verdict holds the monotone meet across all four sections (+1/0/-1/-2; byte 14).                             // | || [O.4] PS_D10    ||
    T4Verdict int8                                                                                                   // | || [POD] PS_T4     ||
    // Reserved stays 0 to preserve explicit 16-byte alignment symmetry (byte 15).                                   // | || [O.4] PS_D11    ||
    Reserved uint8                                                                                                   // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares shared path locks and secret scrubbers upfront before touching files or logs. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Precompiles AQ/AIza/sk-/Bearer regexes and binds `ErrPathEscape` (`E-ERA-0103`)  : || [O.5] INTERMED  ||
// ||   :   plus `CommonProofSheet` inside Block 2 ahead of Block 3 atomic writes, UTF-8 clamps, and thought stripping. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2B intake interlocking downward on `errcode.ErrcodeSealed`: || [O.5] ENGINE    ||
// ||   :   and serving Rungs 3..12 with zero circular dependencies or duplicated redaction logic.                      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-2B Shared Atomic I/O & Scrubbing   | [Z:+1] BODY      || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] I/O & Firewall | [B.2] UTF-8 & Scrub | [B.3] Hygiene/Proto | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-2B shared atomic writes, path firewall & secret redaction (`helpers.go`). | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   I/O & Firewall  : `WriteFileIfChanged`, `ConfineToRepo` & `IsCipherQuarantinePath`.          | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> UTF-8 & Scrub   : `ClampUTF8`, `ClampUTF8HeadTail`, `ScrubSecrets`, `SanitizeErrSnippet`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Hygiene & Proto : `StripGemmaThoughtBlocks`, `MarshalCompactJSON` & `CommonProtocolStatus`.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Pure Y-Space Rung-2B boundary yielding cleanly across BODY --> AUDIT.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] NVMe-Sparing Atomic File Writes & Repo Path Confinement | Z=0 FIREWALL ]----------------------+ || [B.1] IO_WALL   ||
// || | DOC: WHAT - Provides diffed atomic file writes, symlink-aware `ConfineToRepo` & `cipher.rs` quarantine checks.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Protects DRAM-less NVMe endurance and blocks `..`/symlink escapes or sovereign cipher ledger leaks. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `WriteFileIfChanged` skips identical writes; `ConfineToRepo` resolves abs+symlinks cleanly.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Atomic Write, Repo Path Firewall & Cipher Quarantine ([MIN/REQ]) ]--------------------------------- | || [B.1.1] IO_FN   ||
// || | - - [ Group B.1.1.a: Diffed Atomic Writes & Sovereign Boundary Guards ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// WriteFileIfChanged writes data atomically via temp+rename only when bytes actually differ.                        // | || [B.1] DOC_WF1   ||
//                                                                                                                   // | || [B.1] DOC_WF2   ||
// Parameters: path string, data []byte, perm os.FileMode.                                                           // | || [B.1] DOC_WF3   ||
// Returns   : (true, nil) if written, (false, nil) if already identical, or (false, err).                           // | || [B.1] DOC_WF4   ||
// Invariants: skips unnecessary NVMe writes when existing content matches byte-for-byte.                            // | || [B.1] DOC_WF5   ||
// DAR       : [E-ERA-0204] protects state files and DRAM-less NVMe durability.                                      // | || [B.1] DOC_WF6   ||
func WriteFileIfChanged(path string, data []byte, perm os.FileMode) (bool, error) {                                  // | || [B.1] FN_WF     ||
    if cur, err := os.ReadFile(path); err == nil && bytes.Equal(cur, data) {                                         // | || [B.1] WF_EQ     ||
        return false, nil                                                                                            // | || [B.1] WF_SKIP   ||
    }                                                                                                                // | || [B.1] WF_EQE    ||
    dir := filepath.Dir(path)                                                                                        // | || [B.1] WF_DIR    ||
    if err := os.MkdirAll(dir, 0o755); err != nil {                                                                  // | || [B.1] WF_MKD    ||
        return false, errcode.WrapError(errcode.CodeContextSyncFault, "mkdir "+dir, err)                             // | || [B.1] WF_MKE    ||
    }                                                                                                                // | || [B.1] WF_MKDE   ||
    tmp := fmt.Sprintf("%s.tmp.%d", path, os.Getpid())                                                               // | || [B.1] WF_TMP    ||
    if err := os.WriteFile(tmp, data, perm); err != nil {                                                            // | || [B.1] WF_WR     ||
        return false, errcode.WrapError(errcode.CodeContextSyncFault, "write temp "+path, err)                       // | || [B.1] WF_WRE    ||
    }                                                                                                                // | || [B.1] WF_WRND   ||
    if err := os.Rename(tmp, path); err != nil {                                                                     // | || [B.1] WF_RN     ||
        _ = os.Remove(tmp)                                                                                           // | || [B.1] WF_RM     ||
        return false, errcode.WrapError(errcode.CodeContextSyncFault, "rename "+path, err)                           // | || [B.1] WF_RNE    ||
    }                                                                                                                // | || [B.1] WF_RNDE   ||
    return true, nil                                                                                                 // | || [B.1] WF_OK     ||
}                                                                                                                    // | || [B.1] FN_WFE    ||
// ConfineToRepo resolves target cleanly and refuses any path escaping repoRoot via .. or symlinks.                  // | || [B.1] DOC_CR1   ||
//                                                                                                                   // | || [B.1] DOC_CR2   ||
// Parameters: repoRoot string (trusted root), target string (relative or absolute candidate).                       // | || [B.1] DOC_CR3   ||
// Returns   : canonical absolute path inside repoRoot, or ErrPathEscape [E-ERA-0103].                               // | || [B.1] DOC_CR4   ||
// Invariants: rejects empty repoRoot, .. traversal, and symlinks pointing outside repoRoot.                         // | || [B.1] DOC_CR5   ||
// DAR       : [E-ERA-0103] primary filesystem boundary guard for all MCP & toolbelt calls.                          // | || [B.1] DOC_CR6   ||
func ConfineToRepo(repoRoot, target string) (string, error) {                                                        // | || [B.1] FN_CR     ||
    rootClean := strings.TrimSpace(repoRoot)                                                                         // | || [B.1] CR_RT     ||
    if rootClean == "" {                                                                                             // | || [B.1] CR_REMP   ||
        return "", errcode.WrapError(errcode.CodePathEscapeBlocked, "empty root", ErrPathEscape)                     // | || [B.1] CR_RERR   ||
    }                                                                                                                // | || [B.1] CR_REND   ||
    absRoot, err := filepath.Abs(rootClean)                                                                          // | || [B.1] CR_AR     ||
    if err != nil {                                                                                                  // | || [B.1] CR_ARE    ||
        return "", errcode.WrapError(errcode.CodePathEscapeBlocked, "abs repo root", ErrPathEscape)                  // | || [B.1] CR_ARER   ||
    }                                                                                                                // | || [B.1] CR_ARND   ||
    if evalRoot, rerr := filepath.EvalSymlinks(absRoot); rerr == nil {                                               // | || [B.1] CR_ER     ||
        absRoot = evalRoot                                                                                           // | || [B.1] CR_ERS    ||
    }                                                                                                                // | || [B.1] CR_ERE    ||
    cand := strings.TrimSpace(target)                                                                                // | || [B.1] CR_TG     ||
    if cand == "" || cand == "." {                                                                                   // | || [B.1] CR_DOT    ||
        return absRoot, nil                                                                                          // | || [B.1] CR_RRT    ||
    }                                                                                                                // | || [B.1] CR_DE     ||
    if !filepath.IsAbs(cand) {                                                                                       // | || [B.1] CR_REL    ||
        cand = filepath.Join(absRoot, cand)                                                                          // | || [B.1] CR_JN     ||
    }                                                                                                                // | || [B.1] CR_RLE    ||
    absCand, err := filepath.Abs(filepath.Clean(cand))                                                               // | || [B.1] CR_AC     ||
    if err != nil {                                                                                                  // | || [B.1] CR_ACE    ||
        return "", errcode.WrapError(errcode.CodePathEscapeBlocked, "abs target", ErrPathEscape)                     // | || [B.1] CR_ACER   ||
    }                                                                                                                // | || [B.1] CR_ACND   ||
    if evalCand, cerr := filepath.EvalSymlinks(absCand); cerr == nil {                                               // | || [B.1] CR_EC     ||
        absCand = evalCand                                                                                           // | || [B.1] CR_ECS    ||
    } else if evalParent, perr := filepath.EvalSymlinks(filepath.Dir(absCand)); perr == nil {                        // | || [B.1] CR_EP     ||
        absCand = filepath.Join(evalParent, filepath.Base(absCand))                                                  // | || [B.1] CR_EPS    ||
    }                                                                                                                // | || [B.1] CR_ECE    ||
    rel, err := filepath.Rel(absRoot, absCand)                                                                       // | || [B.1] CR_RL     ||
    if err != nil || rel == ".." || strings.HasPrefix(rel, ".."+string(filepath.Separator)) {                        // | || [B.1] CR_ESC    ||
        return "", errcode.WrapError(errcode.CodePathEscapeBlocked, target, ErrPathEscape)                           // | || [B.1] CR_EERR   ||
    }                                                                                                                // | || [B.1] CR_ESCE   ||
    return absCand, nil                                                                                              // | || [B.1] CR_OK     ||
}                                                                                                                    // | || [B.1] FN_CRE    ||
// IsCipherQuarantinePath returns true if path targets sovereign local-only src/scripture/cipher.rs.                 // | || [B.1] DOC_CQ1   ||
//                                                                                                                   // | || [B.1] DOC_CQ2   ||
// Parameters: path string.                                                                                          // | || [B.1] DOC_CQ3   ||
// Returns   : true when filename or normalized path matches sovereign cipher.rs quarantine.                         // | || [B.1] DOC_CQ4   ||
// Invariants: case-insensitive basename check ensures zero public-ledger cipher.rs leakage.                         // | || [B.1] DOC_CQ5   ||
// DAR       : [E-ERA-0306] guards ALGO-02 Mode A seal commands against tracked ledger pollution.                    // | || [B.1] DOC_CQ6   ||
func IsCipherQuarantinePath(path string) bool {                                                                      // | || [B.1] FN_CQ     ||
    norm := strings.ToLower(filepath.ToSlash(strings.TrimSpace(path)))                                               // | || [B.1] CQ_NRM    ||
    base := strings.ToLower(filepath.Base(norm))                                                                     // | || [B.1] CQ_BAS    ||
    return base == "cipher.rs" || strings.HasSuffix(norm, "/scripture/cipher.rs")                                    // | || [B.1] CQ_RET    ||
}                                                                                                                    // | || [B.1] FN_CQE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> UTF-8 Clamping, Secret Redaction & Key Format Classifier | Z=0 SCRUBBERS ]------------------+ || [B.2] SCRUB     ||
// || | DOC: WHAT - Clamps text cleanly on UTF-8 rune edges and strips all secret token shapes from telemetry & logs.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents corrupted UTF-8 splits and guarantees zero API key leaks in logs, errors, or MCP output.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `unicode/utf8.DecodeLastRuneInString` plus precompiled Block 2 regex patterns.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: UTF-8 Clamps, Secret Redaction & Redacted Key Classification ([MIN/REQ]) ]------------------------- | || [B.2.1] SCR_FN  ||
// || | - - [ Group B.2.1.a: Safe Rune Clamping & Deterministic Secret Scrubbing ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// ClampUTF8 truncates text to at most maxBytes strictly on a valid UTF-8 rune boundary.                             // | || [B.2] DOC_CU1   ||
//                                                                                                                   // | || [B.2] DOC_CU2   ||
// Parameters: text string, maxBytes int.                                                                            // | || [B.2] DOC_CU3   ||
// Returns   : valid UTF-8 prefix string of byte length <= maxBytes (empty when maxBytes <= 0).                      // | || [B.2] DOC_CU4   ||
// Invariants: never splits a multi-byte UTF-8 sequence mid-codepoint.                                               // | || [B.2] DOC_CU5   ||
// DAR       : [E-ERA-0201] bounds memory summaries and error snippets cleanly.                                      // | || [B.2] DOC_CU6   ||
func ClampUTF8(text string, maxBytes int) string {                                                                   // | || [B.2] FN_CU     ||
    if maxBytes <= 0 {                                                                                               // | || [B.2] CU_Z      ||
        return ""                                                                                                    // | || [B.2] CU_ZR     ||
    }                                                                                                                // | || [B.2] CU_ZE     ||
    if len(text) <= maxBytes {                                                                                       // | || [B.2] CU_FIT    ||
        return text                                                                                                  // | || [B.2] CU_FR     ||
    }                                                                                                                // | || [B.2] CU_FE     ||
    cut := maxBytes                                                                                                  // | || [B.2] CU_CUT    ||
    for cut > 0 && !utf8.RuneStart(text[cut]) {                                                                      // | || [B.2] CU_LP     ||
        cut--                                                                                                        // | || [B.2] CU_DEC    ||
    }                                                                                                                // | || [B.2] CU_LPE    ||
    return text[:cut]                                                                                                // | || [B.2] CU_RET    ||
}                                                                                                                    // | || [B.2] FN_CUE    ||
// ClampUTF8HeadTail preserves both start and end context cleanly when output exceeds maxBytes.                      // | || [B.2] DOC_HT1   ||
//                                                                                                                   // | || [B.2] DOC_HT2   ||
// Parameters: text string, maxBytes int.                                                                            // | || [B.2] DOC_HT3   ||
// Returns   : (clamped string, true) if truncated, or (text, false) when already within budget.                     // | || [B.2] DOC_HT4   ||
// Invariants: preserves valid UTF-8 boundaries on both head and tail slices.                                        // | || [B.2] DOC_HT5   ||
// DAR       : [E-ERA-0307] keeps toolbelt & MCP output bounded for local 4K..16K contexts.                          // | || [B.2] DOC_HT6   ||
func ClampUTF8HeadTail(text string, maxBytes int) (string, bool) {                                                   // | || [B.2] FN_HT     ||
    if maxBytes <= 0 {                                                                                               // | || [B.2] HT_Z      ||
        return "", len(text) > 0                                                                                     // | || [B.2] HT_ZR     ||
    }                                                                                                                // | || [B.2] HT_ZE     ||
    if len(text) <= maxBytes {                                                                                       // | || [B.2] HT_FIT    ||
        return text, false                                                                                           // | || [B.2] HT_FR     ||
    }                                                                                                                // | || [B.2] HT_FE     ||
    const marker = "\n... [truncated] ...\n"                                                                         // | || [B.2] HT_MRK    ||
    if maxBytes <= len(marker)+16 {                                                                                  // | || [B.2] HT_SM     ||
        return ClampUTF8(text, maxBytes), true                                                                       // | || [B.2] HT_SMR    ||
    }                                                                                                                // | || [B.2] HT_SME    ||
    avail := maxBytes - len(marker)                                                                                  // | || [B.2] HT_AV     ||
    headLen := (avail * 60) / 100                                                                                    // | || [B.2] HT_HL     ||
    tailLen := avail - headLen                                                                                       // | || [B.2] HT_TL     ||
    head := ClampUTF8(text, headLen)                                                                                 // | || [B.2] HT_HD     ||
    tailStart := len(text) - tailLen                                                                                 // | || [B.2] HT_TS     ||
    for tailStart < len(text) && !utf8.RuneStart(text[tailStart]) {                                                  // | || [B.2] HT_TLP    ||
        tailStart++                                                                                                  // | || [B.2] HT_INC    ||
    }                                                                                                                // | || [B.2] HT_TLE    ||
    return head + marker + text[tailStart:], true                                                                    // | || [B.2] HT_RET    ||
}                                                                                                                    // | || [B.2] FN_HTE    ||
// ScrubSecrets strips known API key prefixes, Bearer tokens, and caller-supplied raw secrets.                       // | || [B.2] DOC_SS1   ||
//                                                                                                                   // | || [B.2] DOC_SS2   ||
// Parameters: text string, extraSecrets ...string (raw env secret values to redact verbatim).                       // | || [B.2] DOC_SS3   ||
// Returns   : redacted string with every detected secret replaced by "[REDACTED]".                                  // | || [B.2] DOC_SS4   ||
// Invariants: ignores extraSecrets shorter than 6 bytes to avoid corrupting normal prose.                           // | || [B.2] DOC_SS5   ||
// DAR       : [E-ERA-0701] enforces zero-secret leakage across logs, receipts & MCP responses.                      // | || [B.2] DOC_SS6   ||
func ScrubSecrets(text string, extraSecrets ...string) string {                                                      // | || [B.2] FN_SS     ||
    out := text                                                                                                      // | || [B.2] SS_OUT    ||
    for _, sec := range extraSecrets {                                                                               // | || [B.2] SS_LP     ||
        s := strings.TrimSpace(sec)                                                                                  // | || [B.2] SS_TRM    ||
        if len(s) >= 6 {                                                                                             // | || [B.2] SS_LEN    ||
            out = strings.ReplaceAll(out, s, "[REDACTED]")                                                           // | || [B.2] SS_REP    ||
        }                                                                                                            // | || [B.2] SS_LE     ||
    }                                                                                                                // | || [B.2] SS_LPE    ||
    out = reSecretAQ.ReplaceAllString(out, "[REDACTED_AQ]")                                                          // | || [B.2] SS_AQ     ||
    out = reSecretAIza.ReplaceAllString(out, "[REDACTED_AIZA]")                                                      // | || [B.2] SS_AIZA   ||
    out = reSecretSK.ReplaceAllString(out, "[REDACTED_SK]")                                                          // | || [B.2] SS_SK     ||
    out = reSecretBearer.ReplaceAllString(out, "Bearer [REDACTED]")                                                  // | || [B.2] SS_BR     ||
    return out                                                                                                       // | || [B.2] SS_RET    ||
}                                                                                                                    // | || [B.2] FN_SSE    ||
// SanitizeErrSnippet scrubs secrets, flattens whitespace, and caps length at MaxSanitizedErrBytes.                  // | || [B.2] DOC_SE1   ||
//                                                                                                                   // | || [B.2] DOC_SE2   ||
// Parameters: text string, extraSecrets ...string.                                                                  // | || [B.2] DOC_SE3   ||
// Returns   : single-line redacted snippet bounded cleanly to <= 180 bytes.                                         // | || [B.2] DOC_SE4   ||
// Invariants: collapses CR/LF/tabs into single spaces; never echoes raw upstream keys.                              // | || [B.2] DOC_SE5   ||
// DAR       : [E-ERA-0704] protects last_route.json and CLI stderr from secret spills.                              // | || [B.2] DOC_SE6   ||
func SanitizeErrSnippet(text string, extraSecrets ...string) string {                                                // | || [B.2] FN_SE     ||
    scrubbed := ScrubSecrets(text, extraSecrets...)                                                                  // | || [B.2] SE_SCR    ||
    flat := strings.Join(strings.Fields(scrubbed), " ")                                                              // | || [B.2] SE_FLT    ||
    return ClampUTF8(flat, MaxSanitizedErrBytes)                                                                     // | || [B.2] SE_RET    ||
}                                                                                                                    // | || [B.2] FN_SEE    ||
// ClassifyKeyFormat reports a non-secret shape label for an environment API key value.                              // | || [B.2] DOC_CK1   ||
//                                                                                                                   // | || [B.2] DOC_CK2   ||
// Parameters: val string (raw environment value inspected strictly in memory).                                      // | || [B.2] DOC_CK3   ||
// Returns   : "unset", "set(AQ.*)", "set(AIza*)", "set(sk-*)", or "set(opaque)".                                    // | || [B.2] DOC_CK4   ||
// Invariants: never returns any prefix beyond the known format class label.                                         // | || [B.2] DOC_CK5   ||
// DAR       : [E-ERA-0102] powers doctor --json KeysRedacted telemetry cleanly.                                     // | || [B.2] DOC_CK6   ||
func ClassifyKeyFormat(val string) string {                                                                          // | || [B.2] FN_CK     ||
    s := strings.TrimSpace(val)                                                                                      // | || [B.2] CK_TRM    ||
    if s == "" {                                                                                                     // | || [B.2] CK_EMP    ||
        return "unset"                                                                                               // | || [B.2] CK_UNS    ||
    }                                                                                                                // | || [B.2] CK_EE     ||
    switch {                                                                                                         // | || [B.2] CK_SW     ||
    case strings.HasPrefix(s, "AQ."):                                                                                // | || [B.2] CK_AQ     ||
        return "set(AQ.*)"                                                                                           // | || [B.2] CK_AQR    ||
    case strings.HasPrefix(s, "AIza"):                                                                               // | || [B.2] CK_AIZA   ||
        return "set(AIza*)"                                                                                          // | || [B.2] CK_AZR    ||
    case strings.HasPrefix(s, "sk-"):                                                                                // | || [B.2] CK_SK     ||
        return "set(sk-*)"                                                                                           // | || [B.2] CK_SKR    ||
    default:                                                                                                         // | || [B.2] CK_DEF    ||
        return "set(opaque)"                                                                                         // | || [B.2] CK_OPQ    ||
    }                                                                                                                // | || [B.2] CK_END    ||
}                                                                                                                    // | || [B.2] FN_CKE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Gemma-4 Thought Hygiene, JSON Compacting & Protocol Selector | Z=0 PROTOCOL SURFACE ]---------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Strips thinking blocks from replayed history, marshals compact JSON & scores boundary status.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves Gemma-4 multi-turn context headroom and provides Block 4 a clean Rung-2B gate target.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Deterministic string scanning without backtracking; pure boundary predicate `CommonProtocolStatus`. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Thought Stripper, Compact JSON & Path Boundary Predicate ([MIN/REQ]) ]----------------------------- | || [B.3.1] PRO_FN  ||
// || | - - [ Group B.3.1.a: Multi-Turn Hygiene & T4 Boundary Selector ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// StripGemmaThoughtBlocks removes Gemma/thinking tag blocks from prior assistant turns cleanly.                     // | || [B.3] DOC_ST1   ||
//                                                                                                                   // | || [B.3] DOC_ST2   ||
// Parameters: text string.                                                                                          // | || [B.3] DOC_ST3   ||
// Returns   : (cleaned text, total stripped byte count).                                                            // | || [B.3] DOC_ST4   ||
// Invariants: handles `<|thought|>...<|thought|>` and `<thought>...</thought>` cleanly.                             // | || [B.3] DOC_ST5   ||
// DAR       : [E-ERA-0701] keeps replayed Gemma 4 / Qwen 3.5 prompts lean and compliant.                            // | || [B.3] DOC_ST6   ||
func StripGemmaThoughtBlocks(text string) (string, int) {                                                            // | || [B.3] FN_ST     ||
    out := text                                                                                                      // | || [B.3] ST_OUT    ||
    stripped := 0                                                                                                    // | || [B.3] ST_CNT    ||
    pairs := [][2]string{                                                                                            // | || [B.3] ST_PRS    ||
        {"<|thought|>", "<|thought|>"},                                                                              // | || [B.3] ST_P1     ||
        {"<thought>", "</thought>"},                                                                                 // | || [B.3] ST_P2     ||
        {"<think>", "</think>"},                                                                                     // | || [B.3] ST_P3     ||
    }                                                                                                                // | || [B.3] ST_PE     ||
    for _, pair := range pairs {                                                                                     // | || [B.3] ST_LP     ||
        for {                                                                                                        // | || [B.3] ST_IN     ||
            start := strings.Index(out, pair[0])                                                                     // | || [B.3] ST_S      ||
            if start < 0 {                                                                                           // | || [B.3] ST_SB     ||
                break                                                                                                // | || [B.3] ST_BRK    ||
            }                                                                                                        // | || [B.3] ST_SE     ||
            after := start + len(pair[0])                                                                            // | || [B.3] ST_AF     ||
            relEnd := strings.Index(out[after:], pair[1])                                                            // | || [B.3] ST_E      ||
            if relEnd < 0 {                                                                                          // | || [B.3] ST_NE     ||
                stripped += len(out) - start                                                                         // | || [B.3] ST_ADD1   ||
                out = strings.TrimSpace(out[:start])                                                                 // | || [B.3] ST_TR1    ||
                break                                                                                                // | || [B.3] ST_BRK2   ||
            }                                                                                                        // | || [B.3] ST_NEE    ||
            end := after + relEnd + len(pair[1])                                                                     // | || [B.3] ST_EX     ||
            stripped += end - start                                                                                  // | || [B.3] ST_ADD2   ||
            out = strings.TrimSpace(out[:start] + " " + out[end:])                                                   // | || [B.3] ST_SL     ||
        }                                                                                                            // | || [B.3] ST_INE    ||
    }                                                                                                                // | || [B.3] ST_LPE    ||
    return strings.TrimSpace(out), stripped                                                                          // | || [B.3] ST_RET    ||
}                                                                                                                    // | || [B.3] FN_STE    ||
// MarshalCompactJSON encodes v as compact JSON or returns "{}" cleanly on encoding error.                           // | || [B.3] DOC_MJ1   ||
//                                                                                                                   // | || [B.3] DOC_MJ2   ||
// Parameters: v any (JSON-serializable value).                                                                      // | || [B.3] DOC_MJ3   ||
// Returns   : compact UTF-8 JSON string.                                                                            // | || [B.3] DOC_MJ4   ||
// Invariants: never panics and always returns valid JSON text.                                                      // | || [B.3] DOC_MJ5   ||
// DAR       : [E-ERA-0601] helper for MCP wire payloads and CLI JSON output.                                        // | || [B.3] DOC_MJ6   ||
func MarshalCompactJSON(v any) string {                                                                              // | || [B.3] FN_MJ     ||
    raw, err := json.Marshal(v)                                                                                      // | || [B.3] MJ_MR     ||
    if err != nil {                                                                                                  // | || [B.3] MJ_ERR    ||
        return "{}"                                                                                                  // | || [B.3] MJ_FB     ||
    }                                                                                                                // | || [B.3] MJ_EE     ||
    return string(raw)                                                                                               // | || [B.3] MJ_RET    ||
}                                                                                                                    // | || [B.3] FN_MJE    ||
// CommonProtocolStatus evaluates repo path confinement into a T4 int8 verdict (+1, 0, -1).                          // | || [B.3] DOC_CP1   ||
//                                                                                                                   // | || [B.3] DOC_CP2   ||
// Parameters: repoRoot string, target string (both empty selects 0:AWAIT standby).                                  // | || [B.3] DOC_CP3   ||
// Returns   : +1 if confined cleanly inside repoRoot, 0 if empty standby, -1 if blocked.                            // | || [B.3] DOC_CP4   ||
// Invariants: pure read-only check; never modifies the filesystem.                                                  // | || [B.3] DOC_CP5   ||
// DAR       : [E-ERA-0103] consumed by Block 4 CommonTriadGate.                                                     // | || [B.3] DOC_CP6   ||
func CommonProtocolStatus(repoRoot, target string) int8 {                                                            // | || [B.3] FN_CP     ||
    if strings.TrimSpace(repoRoot) == "" && strings.TrimSpace(target) == "" {                                        // | || [B.3] CP_NIL    ||
        return 0                                                                                                     // | || [B.3] CP_AW     ||
    }                                                                                                                // | || [B.3] CP_NE     ||
    if _, err := ConfineToRepo(repoRoot, target); err != nil {                                                       // | || [B.3] CP_ERR    ||
        return -1                                                                                                  // ==| || [B.3] CP_RBK    ||
    }                                                                                                                // | || [B.3] CP_EE     ||
    return 1                                                                                                       // ==| || [B.3] CP_PRO    ||
}                                                                                                                    // | || [B.3] FN_CPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps writes SSD-safe, stops bad paths, and masks secrets automatically everywhere.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `WriteFileIfChanged`, `ConfineToRepo`, `IsCipherQuarantinePath`,     : || [B.4] INTERMED  ||
// ||   :   `ClampUTF8HeadTail`, `ScrubSecrets`, `ClassifyKeyFormat`, and `StripGemmaThoughtBlocks` in Rung-2B.         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2B Y-Space library (`CGO_ENABLED=0`) interlocking on      : || [B.4] ENGINE    ||
// ||   :   `era/errcode` with zero circular imports and zero test/main leakage across blocks.                          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2B Common 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-2B common 4x4 bench, Signal Triad, DAR map & 16B Proof Sheet.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyCommonCalipers` pinning Rev 5, baton `0x0002` & `errcode.Sealed`.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `CommonBoundsProbe` & `PreflightCommon` exercising escape/scrub/UTF-8 traps. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `CommonTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` suite (`./tests/...`).           | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildCommonProofSheet` (16B POD, 1x eval, baton `0x0002`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (empty standby) | -1:ROLLBACK (path escape) | NULL:HALT (preflight drift).   | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter & Interlock Calipers) | Z=0 CALIBERS ]--------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, baton `0x0002`, err cap & Rung-1 `errcode.ErrcodeSealed`.             | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces O(1) downward interlocking (`Rung 2 -> Rung 1`) and guards precompiled secret regexes.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightCommon()` before any helper executes.  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper & Rung-1 Interlock Predicate ([MIN/REQ]) ]--------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Envelope, Regex & Rung-1 Joint Seal Calipers ] - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyCommonCalipers returns true iff all Block 2 pins, regexes, and Rung-1 joint seal hold.                      // | || [A.1] DOC_CL1   ||
//                                                                                                                   // | || [A.1] DOC_CL2   ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CL3   ||
// Returns   : true when Rev 5, baton 0x0002, regexes, and errcode.ErrcodeSealed == 1 hold.                          // | || [A.1] DOC_CL4   ||
// Invariants: pure O(1) read-only interlock with zero downward re-climbs.                                           // | || [A.1] DOC_CL5   ||
// DAR       : [E-ERA-0102] halts Rung-2B preflight fail-closed on any pin or seal drift.                            // | || [A.1] DOC_CL6   ||
func VerifyCommonCalipers() bool {                                                                                   // | || [A.1] FN_CAL    ||
    return CommonInterfaceRev == 5 &&                                                                                // | || [A.1] REV_PIN   ||
        (CommonWordMinBits/2) == CommonTritMinLanes &&                                                               // | || [A.1] LAD_MIN   ||
        (CommonTritMaxLanes*2) == CommonWordMaxBits &&                                                               // | || [A.1] LAD_MAX   ||
        CommonFallbackMinCap > 0 &&                                                                                  // | || [A.1] ENV_NZ    ||
        CommonFallbackMinCap <= CommonIdealCap &&                                                                    // | || [A.1] ENV_MID   ||
        CommonIdealCap <= CommonMaxCap &&                                                                            // | || [A.1] ENV_HI    ||
        CommonBufferCap >= CommonFallbackMinCap &&                                                                   // | || [A.1] CORR_MN   ||
        CommonBufferCap <= CommonMaxCap &&                                                                           // | || [A.1] CORR_MX   ||
        CommonBatonBit == 0x0002 &&                                                                                  // | || [A.1] BAT_PIN   ||
        MaxSanitizedErrBytes == 180 &&                                                                               // | || [A.1] ERR_CAP   ||
        reSecretAQ != nil && reSecretAIza != nil && reSecretSK != nil && reSecretBearer != nil &&                    // | || [A.1] RE_PIN    ||
        errcode.ErrcodeSealed == 1 &&                                                                                // | || [A.1] R1_SEAL   ||
        CommonErrOk == 0 && CommonErrFault != 0 && CommonErrTripwire != 0                                          // ==| || [A.1] ERR_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Exercises path-escape refusal, cipher.rs quarantine, secret redaction, UTF-8 clamp & thought strip. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves adversarial `../etc/passwd` escapes, secret strings & cipher.rs targets fail closed in RAM.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory probes returning wrapped `ErrCommonBlocked` without creating or mutating disk files. | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Adversarial Self-Audit ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Pass & Security Fault Inversion ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// CommonBoundsProbe verifies caller capacity lies inside [CommonFallbackMinCap ..= CommonMaxCap].                   // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : +1 when bounded or -1 on corridor breach.                                                             // | || [A.2] DOC_BP4   ||
// Invariants: side-effect-free bounds check.                                                                        // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0102] guards Rung-2B capacity corridor.                                                        // | || [A.2] DOC_BP6   ||
func CommonBoundsProbe(capVal uint32) int8 {                                                                         // | || [A.2] BOUNDS    ||
    if capVal < CommonFallbackMinCap || capVal > CommonMaxCap {                                                      // | || [A.2] CORR_CHK  ||
        return -1                                                                                                    // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return 1                                                                                                         // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightCommon runs non-destructive security, UTF-8, and path-firewall checks in memory.                         // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on clean pass or wrapped ErrCommonBlocked [E-ERA-0102] on drift.                                  // | || [A.2] DOC_SA4   ||
// Invariants: verifies ../ escape denial, cipher.rs quarantine, secret redaction & thought strip.                   // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0102] Rung-2B fail-closed preflight airlock.                                                   // | || [A.2] DOC_SA6   ||
func PreflightCommon() error {                                                                                       // | || [A.2] SELF      ||
    if !VerifyCommonCalipers() {                                                                                     // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] CAL_ERR1  ||
            "common calipers drifted", ErrCommonBlocked)                                                             // | || [A.2] CAL_ERR2  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    if _, err := ConfineToRepo("/tmp/era_root", "../../etc/passwd"); err == nil {                                    // | || [A.2] ESC_CHK   ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] ESC_ERR1  ||
            "path escape was not blocked", ErrCommonBlocked)                                                         // | || [A.2] ESC_ERR2  ||
    }                                                                                                                // | || [A.2] ESC_CE    ||
    if _, err := ConfineToRepo("/tmp/era_root", "omnicode/README.md"); err != nil {                                  // | || [A.2] IN_CHK    ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] IN_ERR1   ||
            "valid repo path rejected", ErrCommonBlocked)                                                            // | || [A.2] IN_ERR2   ||
    }                                                                                                                // | || [A.2] IN_CE     ||
    if !IsCipherQuarantinePath("src/scripture/cipher.rs") || IsCipherQuarantinePath("src/lib.rs") {                  // | || [A.2] CQ_CHK    ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] CQ_ERR1   ||
            "cipher quarantine drifted", ErrCommonBlocked)                                                           // | || [A.2] CQ_ERR2   ||
    }                                                                                                                // | || [A.2] CQ_CE     ||
    red := ScrubSecrets("tok=AIzaSyTestSecretKey123456 Bearer abcdefghijklmnop")                                     // | || [A.2] SCR_RUN   ||
    if strings.Contains(red, "AIzaSy") || strings.Contains(red, "abcdefghijklmnop") {                                // | || [A.2] SCR_CHK   ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] SCR_ERR1  ||
            "secret scrubber leaked token", ErrCommonBlocked)                                                        // | || [A.2] SCR_ERR2  ||
    }                                                                                                                // | || [A.2] SCR_CE    ||
    clean, n := StripGemmaThoughtBlocks("<|thought|>hidden<|thought|>visible")                                       // | || [A.2] THG_RUN   ||
    if clean != "visible" || n == 0 {                                                                                // | || [A.2] THG_CHK   ||
        return errcode.WrapError(errcode.CodeGuardPreflightHalt,                                                     // | || [A.2] THG_ERR1  ||
            "thought stripper drifted", ErrCommonBlocked)                                                            // | || [A.2] THG_ERR2  ||
    }                                                                                                                // | || [A.2] THG_CE    ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `CommonTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`-2`) on broken helper preflight before Block 5 releases Rung-2 baton `0x0002`.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightCommon()` and `CommonProtocolStatus(repoRoot, target)` cleanly.                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// CommonTriadGate runs the live Signal Triad returning +1, 0, -1, or -2 (NULL:HALT).                                // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: repoRoot string, target string (both empty selects 0:AWAIT standby).                                  // | || [A.3] DOC_TG3   ||
// Returns   : +1 Proceed, 0 Await, -1 Rollback (escape), or -2 Halt (preflight failed).                             // | || [A.3] DOC_TG4   ||
// Invariants: fails closed to -2 whenever PreflightCommon returns non-nil.                                          // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0102..0103] gates Rung-2B earned baton synthesis.                                              // | || [A.3] DOC_TG6   ||
func CommonTriadGate(repoRoot, target string) int8 {                                                                 // | || [A.3] TRIAD_FN  ||
    if PreflightCommon() != nil {                                                                                    // | || [A.3] GATE_WR   ||
        return -2                                                                                                    // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    return CommonProtocolStatus(repoRoot, target)                                                                  // ==| || [A.3] CATCH_RET ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_regexes@R20 | A.2=path_scrub_utf8@R10 | A.3=common_triad_gate@R15 | A.4=functional_tests@R5  | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Clean Water Filter Go Test Bench | Z=0 UNIT_TESTS ]----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-2B `era/common` to `tests/functional/` + `tests/unit/` under `go test -count=1 -race`.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying I/O, scrub & symlink traps under `-race`.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors Always Pass, Never Fail, Invariants & Assertions, and Emergence suites cleanly.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./tests/...`                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (BuildCommonFlightCard + Ready)       | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CommonProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned baton `0x0002`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 & upper rungs consume `0x0002` without re-running A.2.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildCommonProofSheet` sets `EarnedBaton = CommonBatonBit` iff `Validity > 0 && T4Verdict >= 0`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildCommonProofSheet synthesizes a 16-byte CommonProofSheet once (1x) across Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: repoRoot string, target string (both empty selects 0:AWAIT standby).                                  // | || [A.5] DOC_PS3   ||
// Returns   : 16-byte CommonProofSheet releasing EarnedBaton = 0x0002 iff valid and non-faulted.                    // | || [A.5] DOC_PS4   ||
// Invariants: routes faults to CommonErrFault (103) or CommonErrTripwire (102) deterministically.                   // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0102..0103] O(1) Rung-2B baton producer for Block 5 and era/era.go rollup.                     // | || [A.5] DOC_PS6   ||
func BuildCommonProofSheet(repoRoot, target string) CommonProofSheet {                                               // | || [A.5] FN_PS     ||
    s1 := int8(-1)                                                                                                   // | || [A.5] PS_S1A    ||
    if VerifyCommonCalipers() {                                                                                      // | || [A.5] PS_S1B    ||
        s1 = 1                                                                                                       // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(-1)                                                                                                   // | || [A.5] PS_S2A    ||
    if PreflightCommon() == nil {                                                                                    // | || [A.5] PS_S2B    ||
        s2 = 1                                                                                                       // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := CommonTriadGate(repoRoot, target)                                                                          // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := s1                                                                                                         // | || [A.5] PS_T4A    ||
    if s2 < t4 {                                                                                                     // | || [A.5] PS_M2A    ||
        t4 = s2                                                                                                      // | || [A.5] PS_M2B    ||
    }                                                                                                                // | || [A.5] PS_M2E    ||
    if s3 < t4 {                                                                                                     // | || [A.5] PS_M3A    ||
        t4 = s3                                                                                                      // | || [A.5] PS_M3B    ||
    }                                                                                                                // | || [A.5] PS_M3E    ||
    if s4 < t4 {                                                                                                     // | || [A.5] PS_M4A    ||
        t4 = s4                                                                                                      // | || [A.5] PS_M4B    ||
    }                                                                                                                // | || [A.5] PS_M4E    ||
    var mask uint16                                                                                                  // | || [A.5] PS_MSK    ||
    if s1 > 0 {                                                                                                      // | || [A.5] PS_B1A    ||
        mask |= 0x0001                                                                                               // | || [A.5] PS_B1B    ||
    }                                                                                                                // | || [A.5] PS_B1E    ||
    if s2 > 0 {                                                                                                      // | || [A.5] PS_B2A    ||
        mask |= 0x0002                                                                                               // | || [A.5] PS_B2B    ||
    }                                                                                                                // | || [A.5] PS_B2E    ||
    if s3 >= 0 {                                                                                                     // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
    validity := int8(-1)                                                                                             // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = 1                                                                                                 // | || [A.5] PS_VLC    ||
    } else if t4 <= -2 {                                                                                             // | || [A.5] PS_VLD    ||
        validity = -2                                                                                                // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(-1)                                                                                            // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = 1                                                                                                // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == 0 {                                                                                   // | || [A.5] PS_SDD    ||
        soundness = 0                                                                                                // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := CommonErrFault                                                                                            // | || [A.5] PS_ESA    ||
    if validOK && t4 >= 0 {                                                                                          // | || [A.5] PS_CLR    ||
        baton = CommonBatonBit                                                                                       // | || [A.5] PS_BT1    ||
        esc = CommonErrOk                                                                                            // | || [A.5] PS_ES0    ||
    } else if t4 <= -2 {                                                                                             // | || [A.5] PS_HLT    ||
        esc = CommonErrTripwire                                                                                      // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return CommonProofSheet{                                                                                         // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves path locks, secret scrubbers, and safe clamps work before any AI session runs.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Rung-1 interlock calipers, adversarial `PreflightCommon`, Signal Triad,    : || [A.6] INTERMED  ||
// ||   :   `DAR_MAP`, and 16B `BuildCommonProofSheet` cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2B DAR airlock releasing disjoint baton `0x0002` strictly : || [A.6] ENGINE    ||
// ||   :   when escape refusal, cipher.rs quarantine, secret scrubbing & thought stripping pass non-destructively.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=bridge | subsystems=3                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=go_test_race | self_audit=true | four_sections=true               : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=library_package | AUDIT --> CLOSING) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildCommonFlightCard`, `ExecuteCommonProcedure`, `IsReady`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CommonModuleID`, `CommonSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitCommon`, `CommitCommon` & `@closing_contract`.         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCommonProofSheet` once (1x), stamps `CommonFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no Rung-2B baton releases until path & secret guards clear Block 4.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCommonFlightCard`, `ExecuteCommonProcedure`, `IsCommonReady` & `CommonStatusLabel`.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildCommonFlightCard populates a CommonFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: repoRoot string, target string (both empty selects 0:AWAIT standby).                                  // | || [C.1] DOC_FC3   ||
// Returns   : CommonFlightCard carrying BatonMask = 0x0002 strictly when proof earned baton.                        // | || [C.1] DOC_FC4   ||
// Invariants: calls BuildCommonProofSheet strictly once (O(1) anti-avalanche).                                      // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0102..0103] Sandwich-Effect flight card for Rung-2B common helpers.                            // | || [C.1] DOC_FC6   ||
func BuildCommonFlightCard(repoRoot, target string) CommonFlightCard {                                               // | || [C.1] FN_FC     ||
    ps := BuildCommonProofSheet(repoRoot, target)                                                                    // | || [C.1] FC_GATE   ||
    card := CommonFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteCommonProcedure gates path confinement once (1x) through Block 4 A.5 Proof Sheet.                          // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: repoRoot string, target string.                                                                       // | || [C.1] DOC_EX3   ||
// Returns   : confined path on earned baton or wrapped ErrCommonBlocked [E-ERA-0102..0103].                         // | || [C.1] DOC_EX4   ||
// Invariants: refuses any escape path or failed preflight fail-closed.                                              // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0102..0103] Sandwich-gated Rung-2B execution port.                                             // | || [C.1] DOC_EX6   ||
func ExecuteCommonProcedure(repoRoot, target string) (string, error) {                                               // | || [C.1] FN_EX     ||
    ps := BuildCommonProofSheet(repoRoot, target)                                                                    // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 {                                                                                         // | || [C.1] EX_OKCHK  ||
        return "", errcode.WrapError(errcode.CodePathEscapeBlocked, target, ErrPathEscape)                           // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    if strings.TrimSpace(repoRoot) == "" && strings.TrimSpace(target) == "" {                                        // | || [C.1] EX_STN    ||
        return "", nil                                                                                               // | || [C.1] EX_STNR   ||
    }                                                                                                                // | || [C.1] EX_STNE   ||
    return ConfineToRepo(repoRoot, target)                                                                           // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsCommonReady returns true when BuildCommonProofSheet("", "") earns disjoint baton 0x0002 (1x).                   // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : true iff Rung-2B proof earned CommonBatonBit (0x0002).                                                // | || [C.1] DOC_RD4   ||
// Invariants: non-panicking O(1) readiness probe consumed by Rungs 3..12.                                           // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0102] live startup readiness check for era/common/helpers.go.                                  // | || [C.1] DOC_RD6   ||
func IsCommonReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildCommonProofSheet("", "").EarnedBaton == CommonBatonBit                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CommonStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_ST1   ||
//                                                                                                                   // | || [C.1] DOC_ST2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_ST3   ||
// Returns   : "READY" when IsCommonReady holds, otherwise "UNAVAILABLE".                                            // | || [C.1] DOC_ST4   ||
// Invariants: pure read-only label formatter.                                                                       // | || [C.1] DOC_ST5   ||
// DAR       : [E-ERA-0102] human-friendly status string for preflight HUDs.                                         // | || [C.1] DOC_ST6   ||
func CommonStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsCommonReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact exit states without silent fallback masking.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Path firewall, cipher.rs quarantine, secret scrubbers & UTF-8 clamps verified )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Empty standby target holding cleanly at rest with baton 0x0002 earned )             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Blocked path traversal outside RepoRoot rejected via [E-ERA-0103] )                 | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Regex/caliper drift or Rung-1 interlock loss locks Rung-2B fail-closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCommonRailLabel projects a CommonFlightCard onto its Double-Rail posture label.                            // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card CommonFlightCard.                                                                                // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: MacroCPI <= 0 or MicroSI <= -2 fails closed to "TRIP:HALT".                                           // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0102] Double-Rail telemetry projector for Rung-2B Block 5.                                     // | || [C.2] DOC_PR6   ||
func ProjectCommonRailLabel(card CommonFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= -2 {                                                                    // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == -1 {                                                                                          // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectCommonTryte5 projects a CommonFlightCard onto its Track 0 Tryte5 octet (243..249).                         // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card CommonFlightCard.                                                                                // | || [C.2] DOC_PT3   ||
// Returns   : Tryte5Halt (243), Tryte5Bounds (249), Tryte5Await (245), or Tryte5Proceed (246).                      // | || [C.2] DOC_PT4   ||
// Invariants: output strictly inside Track 0 sentinel range [243..249].                                             // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0102] Tryte5 hardware-to-CPI-SI sharpness bridge.                                              // | || [C.2] DOC_PT6   ||
func ProjectCommonTryte5(card CommonFlightCard) uint8 {                                                              // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= -2 {                                                                    // | || [C.2] PT5_H     ||
        return errcode.Tryte5Halt                                                                                    // | || [C.2] PT5_HR    ||
    }                                                                                                                // | || [C.2] PT5_HE    ||
    if card.MicroSI == -1 {                                                                                          // | || [C.2] PT5_R     ||
        return errcode.Tryte5Bounds                                                                                  // | || [C.2] PT5_RR    ||
    }                                                                                                                // | || [C.2] PT5_RE    ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] PT5_A     ||
        return errcode.Tryte5Await                                                                                   // | || [C.2] PT5_AR    ||
    }                                                                                                                // | || [C.2] PT5_AE    ||
    return errcode.Tryte5Proceed                                                                                   // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CommonModuleID` matching Block 1 `@id` and `CommonSealed` earned joint baton constant.   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rungs 3..12 an O(1) compile-time baton and unique telemetry identity string.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// CommonModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const CommonModuleID string = "omnicode.open_source_era.era.common"                                                  // | || [C.3] SEAL_ID   ||
// CommonSealed is the earned compile-time joint baton certifying Rung-2B Block 1..5 closure (1).                    // | || [C.3] DOC_SLD   ||
const CommonSealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitCommon` / `CommitCommon` and declares `@closing_contract`.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Rung-2B helpers commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitCommon` checks POD pins in O(1); `CommitCommon` returns `(CommonFlightCard, error)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitCommon returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CN1   ||
//                                                                                                                   // | || [C.4] DOC_CN2   ||
// Parameters: card CommonFlightCard.                                                                                // | || [C.4] DOC_CN3   ||
// Returns   : true iff CommonSealed == 1, BatonMask == 0x0002, DarCode == 0 & MacroCPI > 0.                         // | || [C.4] DOC_CN4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CN5   ||
// DAR       : [E-ERA-0102] guards Block 5 CommitCommon.                                                             // | || [C.4] DOC_CN6   ||
func CanCommitCommon(card CommonFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return CommonSealed == 1 && CommonModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask == CommonBatonBit && card.DarCode == 0 &&                                                     // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= 0 && card.Reserved == 0                                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitCommon verifies CanCommitCommon before returning the verified CommonFlightCard cleanly.                     // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card CommonFlightCard.                                                                                // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or wrapped ErrCommonBlocked [E-ERA-0102] on refusal.                              // | || [C.4] DOC_CM4   ||
// Invariants: refuses any faulted or unsealed card fail-closed.                                                     // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0102] atomic Block 5 commit gate for Rung 2B.                                                  // | || [C.4] DOC_CM6   ||
func CommitCommon(card CommonFlightCard) (CommonFlightCard, error) {                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitCommon(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return CommonFlightCard{}, errcode.WrapError(errcode.CodeGuardPreflightHalt,                                 // | || [C.4] CMT_ERR1  ||
            "commit gate refused", ErrCommonBlocked)                                                                 // | || [C.4] CMT_ERR2  ||
    }                                                                                                                // | || [C.4] CMT_END   ||
    return card, nil                                                                                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms shared path safety, atomic writes, and secret scrubbing hold across all tools.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for Rung-2B `era/common/helpers.go` (`0x0002`).              : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-2B closing port publishing `CommonModuleID`,      : || [C.5] ENGINE    ||
// ||   :   `CommonSealed`, `CommonFlightCard` (`0x0002`), and derived ALGO-02 V2 3rd key cleanly.                      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Path firewall, cipher.rs quarantine & secret scrubbers pass; baton 0x0002. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Empty standby lookup holds calmly at rest with baton 0x0002 earned.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body blocks path traversal escapes.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken regex, caliper drift, or Rung-1 interlock loss locks Rung-2B.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Chronicles 1:38 (open:WEB) [C42.86[0--0+]]                                             : || [C.5] THIRD_REF ||
// ||   :   "The sons of Seir: Lotan, and Shobal, and Zibeon, and Anah, and Dishon, and Ezer, and Dishan."              : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C60.149[0+00+]] + [C111.28[-0--0]] -> [C42.86[0--0+]]                                      : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
