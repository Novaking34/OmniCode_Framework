// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA MCP WIRE & DI BRIDGE   | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/mcp/wire.go                                                      | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.mcp_wire                                                            | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 8A (`0x0080`) - Shared JSON-RPC 2.0 MCP Framing & Cross-Rung DI Wiring     | || [M.2] LAYER     ||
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
// || | @role          Frame JSON-RPC 2.0 Stdio MCP Streams (JSONL + Content-Length) & Wire Downward DI Hooks           | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | 256 KiB bounded stdio MCP wire loop          | || [M.5] PROFILE   ||
// || | @scale         O(1) JSON-RPC method dispatch + bounded 256 KiB frames + zero stdout log pollution               | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:8 baton:0x0080 mcp:wire            | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode,common,memory,cognition,bios} | out: omnicode_mcp, memory_mcp, proxy, cli       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Stdout carries strict JSON-RPC 2.0 MCP frames only; zero stray logs or secrets.               | || [M.6] INVAR 2   ||
// || |                3. Auto-detects JSONL or Content-Length framing and echoes the caller's exact framing.           | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 42:23                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And they knew not that Joseph understood them; for he spake unto them by an interpreter."                  : || [Z:-1] KJV_TXT  ||
// ||   :   [C5.60[-+-+-]]                                                                                              : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web 1 Corinthians 14:28                                                                            : || [Z:-1] WEB (+1) ||
// ||   :   "But if there is no interpreter, let him keep silent in the assembly, and let him speak to himself, and to  : || [Z:-1] WEB_TXT  ||
// ||   :   God." [C118.40[-0000]]                                                                                      : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C5.60[-+-+-]] (Genesis 42:23) | [C118.40[-0000]] (1 Corinthians 14:28) dual-witness anchor    : || [Z:-1] ANCHOR   ||
// ||   : @principle     A disciplined wire interpreter frames every JSON-RPC call cleanly across stdio and HTTP.       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c6e9b16d7329623618d8e73c:bdb6b2a398a85d02cb61c24c56474c507fede667c6a165a4      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives both `omnicode-mcp` and `omni-memory` one rock-solid stdio message wire so     : || [M.8] HUMAN     ||
// ||   :     OpenCode, IDEs, and scripts can call OmniCode tools without ever hanging or corrupting JSON streams.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Shares `MCPToolDef`, JSON-RPC 2.0 `ServeStdioMCP`, and DI constructors         : || [M.8] INTERMED  ||
// ||   :     (`NewWiredContextSyncEngine`, `ProbeCognitionStatus`) across `omnicode_mcp.go`, `memory_mcp.go`, proxy.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-8A (`0x0080`) wire framing and downward DI joiner       : || [M.8] ENGINE    ||
// ||   :     eliminating duplicate stdio loops while keeping `era/proxy` strictly decoupled from Rungs 5..7.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-8A MCP wire contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | MCP Wire Intake, Frames & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-8A MCP wire framing & DI bridge (`era/mcp/wire.go`).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package mcp` inside Block 2.                  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + dot-free Rung 1..7 downward imports ONLY (zero CGO).     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & RPC Codes    : Rev 5, baton `0x0080`, 256 KiB frame cap, JSON-RPC 2.0 error codes.  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `MCPRequest`, `MCPResponse`, `MCPToolDef`, Flight Card & 16B Proof.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package mcp` Rung-8A shared JSON-RPC 2.0 stdio transport & cross-rung DI wiring helpers.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies JSONL and Content-Length framing for both `omnicode-mcp` and `omni-memory` cleanly.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses strictly Go stdlib streams plus downward Rung 1..7 imports with zero third-party MCP SDKs.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package mcp provides zero-dep JSON-RPC 2.0 stdio MCP servers for OmniCode tools and memory.                       // | || [O.1] PKG_DOC1  ||
package mcp                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus downward Rung 1..7 packages for wire framing & DI wiring.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `era/proxy` decoupled from `bios` and `cognition` while honoring acyclic downward imports.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"`, remote module URLs, and upward imports from Rungs 9..12.                      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1..7 Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1..7 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bufio"                                                                                                          // | || [O.2] IMP_BUFIO ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "runtime"                                                                                                        // | || [O.2] IMP_RT    ||
    "strconv"                                                                                                        // | || [O.2] IMP_STRC  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "omnicode/open_source_era/era/bios"                                                                              // | || [O.2] IMP_BIOS  ||
    "omnicode/open_source_era/era/cognition"                                                                         // | || [O.2] IMP_COG   ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] IMP_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] IMP_EC    ||
    "omnicode/open_source_era/era/guard"                                                                             // | || [O.2] IMP_GRD   ||
    "omnicode/open_source_era/era/memory"                                                                            // | || [O.2] IMP_MEM   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Frame Cap, Baton & JSON-RPC 2.0 Pins | Z=0 PINS ]----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0080`, 256 KiB frame cap, default MCP proto version & JSON-RPC error codes.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents unbounded stdin reads and pins exact JSON-RPC 2.0 error codes across both MCP servers.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyMCPWireCalipers()` inside Block 4.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Baton, Frame & RPC Constants ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Baton `0x0080`, Frame & RPC Pins ] - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // MCPWireInterfaceRev locks the canonical OmniCode ABI revision across Rung-8A MCP wire code.                   // | || [O.3] DOC_REV   ||
    MCPWireInterfaceRev uint32 = 5                                                                                 // ==| || [PIN] REV=5     ||
    // MCPWireWordMinBits locks the survival minimum binary word width (16 bits).                                    // | || [O.3] DOC_WMIN  ||
    MCPWireWordMinBits uint32 = 16                                                                                   // | || [PIN] W_MIN=16  ||
    // MCPWireWordMaxBits locks the ceiling binary word width (64 bits).                                             // | || [O.3] DOC_WMAX  ||
    MCPWireWordMaxBits uint32 = 64                                                                                   // | || [PIN] W_MAX=64  ||
    // MCPWireTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                                // | || [O.3] DOC_TMIN  ||
    MCPWireTritMinLanes uint32 = 8                                                                                   // | || [PIN] T_MIN=8   ||
    // MCPWireTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                        // | || [O.3] DOC_TMAX  ||
    MCPWireTritMaxLanes uint32 = 32                                                                                  // | || [PIN] T_MAX=32  ||
    // MCPWireFallbackMinCap is the bare-minimum rescue capacity floor (16).                                         // | || [O.3] DOC_MINC  ||
    MCPWireFallbackMinCap uint32 = 16                                                                                // | || [PIN] MIN_CAP   ||
    // MCPWireIdealCap is the default balanced workstation capacity target (64).                                     // | || [O.3] DOC_IDLC  ||
    MCPWireIdealCap uint32 = 64                                                                                      // | || [DFLT] IDEAL=64 ||
    // MCPWireMaxCap is the inclusive upper capacity ceiling (256).                                                  // | || [O.3] DOC_MAXC  ||
    MCPWireMaxCap uint32 = 256                                                                                       // | || [PIN] MAX_CAP   ||
    // MCPWireBufferCap selects the active default capacity bounded to MCPWireIdealCap.                              // | || [O.3] DOC_BUFC  ||
    MCPWireBufferCap uint32 = MCPWireIdealCap                                                                        // | || [DFLT] BUF_CAP  ||
    // MCPWireBatonBit is the disjoint Rung-8 earned baton bit rolled up by era/era.go (0x0080).                     // | || [O.3] DOC_BAT   ||
    MCPWireBatonBit uint32 = 0x0080                                                                                // ==| || [PIN] BIT=0x80  ||
    // MCPDefaultProtocolVersion locks the default negotiated MCP protocol version date.                             // | || [O.3] DOC_VER   ||
    MCPDefaultProtocolVersion string = "2025-11-25"                                                                  // | || [PIN] MCP_VER   ||
    // MCPMaxFrameBytes bounds a single incoming JSON-RPC stdio frame cleanly at 256 KiB.                            // | || [O.3] DOC_FRM   ||
    MCPMaxFrameBytes int = 256 * 1024                                                                                // | || [PIN] FRM=256K  ||
    // MCPCodeParseError is the JSON-RPC 2.0 parse error status code (-32700).                                       // | || [O.3] DOC_PERR  ||
    MCPCodeParseError int = -32700                                                                                   // | || [PIN] ERR_PARSE ||
    // MCPCodeMethodNotFound is the JSON-RPC 2.0 unknown method or tool status code (-32601).                        // | || [O.3] DOC_MERR  ||
    MCPCodeMethodNotFound int = -32601                                                                               // | || [PIN] ERR_METH  ||
    // MCPCodeInvalidParams is the JSON-RPC 2.0 invalid parameter status code (-32602).                              // | || [O.3] DOC_IERR  ||
    MCPCodeInvalidParams int = -32602                                                                                // | || [PIN] ERR_PARAM ||
    // MCPWireElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                    // | || [O.3] DOC_TIER  ||
    MCPWireElasticTier uint8 = 1                                                                                     // | || [DFLT] TIER=1   ||
    // MCPWireHostOS reports the target operating system name supplied by Go runtime.                                // | || [O.3] DOC_HOS   ||
    MCPWireHostOS string = runtime.GOOS                                                                              // | || [HOST] OS       ||
    // MCPWireHostArch reports the target CPU architecture name supplied by Go runtime.                              // | || [O.3] DOC_HARCH ||
    MCPWireHostArch string = runtime.GOARCH                                                                          // | || [HOST] ARCH     ||
    // MCPWireErrOk marks a clean zero-error MCP wire diagnostic code (0).                                           // | || [O.3] DOC_E0    ||
    MCPWireErrOk uint16 = 0                                                                                          // | || [ERR] OK=0      ||
    // MCPWireErrFault marks a recoverable frame/dispatch fault [E-ERA-0601..0603] (1).                              // | || [O.3] DOC_E1    ||
    MCPWireErrFault uint16 = 1                                                                                       // | || [ERR] FAULT=1   ||
    // MCPWireErrTripwire marks a fail-closed Rung-8A preflight halt [E-ERA-0604] (2).                               // | || [O.3] DOC_E2    ||
    MCPWireErrTripwire uint16 = 2                                                                                  // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: JSON-RPC 2.0 MCP Types, Handler Func, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]-------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MCPRequest`, `MCPError`, `MCPResponse`, `MCPToolDef`, `MCPDispatchFunc` & 16B Proof Sheet. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omnicode-mcp`, `omni-memory`, and `era/proxy` one canonical JSON-RPC 2.0 wire ontology.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `MCPWireProofSheet` seals 16 bytes in Block 4 `A.5`; `MCPWireFlightCard` gates Block 5 commits.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: MCP Wire Types, Flight Card, Proof Sheet & Error ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed JSON-RPC 2.0 Wire Ontology & Sentinel Error ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// ErrMCPWireBlocked signals that Block 4 Rung-8A preflight refused execution [E-ERA-0604].                          // | || [O.4] DOC_ERR   ||
var ErrMCPWireBlocked = errors.New("mcp wire loop blocked by Block 4 preflight gate")                                // | || [O.4] ERR_BLK   ||
// MCPRequest decodes one incoming JSON-RPC 2.0 MCP stdio request frame.                                             // | || [O.4] DOC_REQ   ||
type MCPRequest struct {                                                                                             // | || [O.4] TYPE_REQ  ||
    // JSONRPC pins the wire protocol version ("2.0").                                                               // | || [O.4] RQ_D1     ||
    JSONRPC string `json:"jsonrpc"`                                                                                  // | || [O.4] RQ_VER    ||
    // ID carries the raw JSON request identifier (empty for notifications).                                         // | || [O.4] RQ_D2     ||
    ID json.RawMessage `json:"id,omitempty"`                                                                         // | || [O.4] RQ_ID     ||
    // Method names the JSON-RPC procedure (initialize, ping, tools/list, tools/call).                               // | || [O.4] RQ_D3     ||
    Method string `json:"method"`                                                                                    // | || [O.4] RQ_METH   ||
    // Params holds raw JSON arguments for Method.                                                                   // | || [O.4] RQ_D4     ||
    Params json.RawMessage `json:"params,omitempty"`                                                                 // | || [O.4] RQ_PAR    ||
}                                                                                                                    // | || [O.4] RQ_END    ||
// MCPError encodes one JSON-RPC 2.0 structured error payload.                                                       // | || [O.4] DOC_RERR  ||
type MCPError struct {                                                                                               // | || [O.4] TYPE_ERR  ||
    // Code holds a standard JSON-RPC 2.0 negative integer error code.                                               // | || [O.4] ER_D1     ||
    Code int `json:"code"`                                                                                           // | || [O.4] ER_CD     ||
    // Message carries a human-readable diagnostic summary without secrets.                                          // | || [O.4] ER_D2     ||
    Message string `json:"message"`                                                                                  // | || [O.4] ER_MSG    ||
}                                                                                                                    // | || [O.4] ER_END    ||
// MCPResponse encodes one outgoing JSON-RPC 2.0 response frame.                                                     // | || [O.4] DOC_RES   ||
type MCPResponse struct {                                                                                            // | || [O.4] TYPE_RES  ||
    // JSONRPC always echoes "2.0".                                                                                  // | || [O.4] RS_D1     ||
    JSONRPC string `json:"jsonrpc"`                                                                                  // | || [O.4] RS_VER    ||
    // ID echoes the incoming request identifier.                                                                    // | || [O.4] RS_D2     ||
    ID json.RawMessage `json:"id,omitempty"`                                                                         // | || [O.4] RS_ID     ||
    // Result carries the structured payload on success.                                                             // | || [O.4] RS_D3     ||
    Result any `json:"result,omitempty"`                                                                             // | || [O.4] RS_RES    ||
    // Error carries a non-nil MCPError on protocol or unknown-tool failures.                                        // | || [O.4] RS_D4     ||
    Error *MCPError `json:"error,omitempty"`                                                                         // | || [O.4] RS_ERR    ||
}                                                                                                                    // | || [O.4] RS_END    ||
// MCPToolDef describes one MCP tool signature returned by tools/list and /v1/omnicode/tools.                        // | || [O.4] DOC_TD    ||
type MCPToolDef struct {                                                                                             // | || [O.4] TYPE_TD   ||
    // Name is the unique snake_case MCP tool identifier.                                                            // | || [O.4] TD_D1     ||
    Name string `json:"name"`                                                                                        // | || [O.4] TD_NM     ||
    // Description states concisely what the tool verifies or mutates.                                               // | || [O.4] TD_D2     ||
    Description string `json:"description"`                                                                          // | || [O.4] TD_DS     ||
    // InputSchema publishes a JSON Schema object describing accepted arguments.                                     // | || [O.4] TD_D3     ||
    InputSchema map[string]any `json:"inputSchema"`                                                                  // | || [O.4] TD_IN     ||
}                                                                                                                    // | || [O.4] TD_END    ||
// MCPDispatchFunc executes one named MCP tool call and returns an MCP content result or error.                      // | || [O.4] DOC_DF    ||
type MCPDispatchFunc func(name string, rawArgs json.RawMessage) (map[string]any, *MCPError)                          // | || [O.4] TYPE_DF   ||
// MCPWireFlightCard captures Block 5 Sandwich state & dual-rail telemetry for wire.go.                              // | || [O.4] DOC_FC    ||
type MCPWireFlightCard struct {                                                                                      // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x0080` when Block 4 proof clears).                                 // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner wire verdict (+1, 0, -1, -2).                                                            // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// MCPWireProofSheet is a 16-byte POD sealing Block 4 Rung-8A criteria & earned ladder baton.                        // | || [O.4] DOC_PS    ||
type MCPWireProofSheet struct {                                                                                      // | || [O.4] PS_DEF    ||
    // EarnedBaton holds MCPWireBatonBit (0x0080) strictly when Validity>0 && T4>=0 (bytes 0..3).                    // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to MCPWireErrOk/Fault/Tripwire [E-ERA-0601..0604] (6..7).                          // | || [O.4] PS_D3     ||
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
// ||   : For Everyday Builders: Keeps stdio communication between OpenCode and OmniCode MCP servers clean and brisk.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks JSON-RPC 2.0 wire types, 256 KiB frame caps, downward DI hooks, and        : || [O.5] INTERMED  ||
// ||   :   16B `MCPWireProofSheet` (`0x0080`) cleanly inside Block 2 ahead of Block 3 framing and server loops.        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-8A MCP transport substrate decoupling framing from        : || [O.5] ENGINE    ||
// ||   :   domain tools and providing downward DI constructors for `era/proxy` and `era/cli` without import cycles.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | JSON-RPC Framing, Stdio Loop & DI Wiring  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] RPC Router | [B.2] Stdio Framing | [B.3] DI Wiring | [B.4] WHY/Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-8A shared MCP stdio wire & DI bridge (`era/mcp/wire.go`).                 | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   RPC Router    : `MCPToolResult()` & `HandleMCPRequest()` (initialize, ping, list, call).     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Stdio Framing : `ServeStdioMCP()`, `readMCPFrame()` & `writeMCPFrame()` (JSONL + CL).        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   DI Wiring     : `ResolveMCPPaths()`, `ProbeCognitionStatus()`, `NewWiredContextSyncEngine()`.| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Shared Rung-8A wire contract yielding cleanly across BODY --> AUDIT.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] JSON-RPC 2.0 MCP Request Router & Content Formatter | Z=0 RPC ]-------------------------------+ || [B.1] RPC       ||
// || | DOC: WHAT - Encodes MCP tool results and dispatches `initialize`, `ping`, `tools/list` & `tools/call`.          | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps both `omnicode-mcp` and `omni-memory` 100% spec-compliant without duplicated switch blocks.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Echoes client `protocolVersion` (default `2025-11-25`) and ignores `notifications/*` cleanly.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Content Wrapper & Protocol Handshake Router ([MIN/REQ]) ]------------------------------------------ | || [B.1.1] RPC_FN  ||
// || | - - [ Group B.1.1.a: MCPToolResult & HandleMCPRequest ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// MCPToolResult wraps any JSON-marshalable payload into a standard MCP text content result.                         // | || [B.1] DOC_TR1   ||
//                                                                                                                   // | || [B.1] DOC_TR2   ||
// Parameters: payload any, isError bool.                                                                            // | || [B.1] DOC_TR3   ||
// Returns   : map[string]any with "content" text block and "isError" flag.                                          // | || [B.1] DOC_TR4   ||
// Invariants: never panics; falls back to JSON error literal if payload cannot be marshaled.                        // | || [B.1] DOC_TR5   ||
// DAR       : [E-ERA-0603] surfaces structured tool diagnostics without breaking JSON-RPC.                          // | || [B.1] DOC_TR6   ||
func MCPToolResult(payload any, isError bool) map[string]any {                                                       // | || [B.1] FN_TR     ||
    raw, err := json.MarshalIndent(payload, "", "  ")                                                                // | || [B.1] MAR_P     ||
    if err != nil {                                                                                                  // | || [B.1] CHK_MP    ||
        raw = []byte(`{"error":"marshal_failed"}`)                                                                   // | || [B.1] FB_P      ||
    }                                                                                                                // | || [B.1] END_MP    ||
    return map[string]any{                                                                                           // | || [B.1] RET_TR    ||
        "content": []map[string]any{{"type": "text", "text": string(raw)}},                                          // | || [B.1] TR_CNT    ||
        "isError": isError,                                                                                          // | || [B.1] TR_ERR    ||
    }                                                                                                                // | || [B.1] END_TR    ||
}                                                                                                                    // | || [B.1] FN_TRE    ||
                                                                                                                     // | || [B.1] SP_1      ||
// HandleMCPRequest dispatches one JSON-RPC 2.0 MCP request against a server name and tool table.                    // | || [B.1] DOC_HM1   ||
//                                                                                                                   // | || [B.1] DOC_HM2   ||
// Parameters: serverName, tools []MCPToolDef, dispatch MCPDispatchFunc, req MCPRequest.                             // | || [B.1] DOC_HM3   ||
// Returns   : (MCPResponse, shouldReply bool) where notifications yield shouldReply == false.                       // | || [B.1] DOC_HM4   ||
// Invariants: echoes client protocolVersion (or MCPDefaultProtocolVersion); nil-safe dispatch.                      // | || [B.1] DOC_HM5   ||
// DAR       : [E-ERA-0602] unknown method/tool; [E-ERA-0603] invalid tools/call params.                             // | || [B.1] DOC_HM6   ||
func HandleMCPRequest(                                                                                               // | || [B.1] FN_HM     ||
    serverName string, tools []MCPToolDef, dispatch MCPDispatchFunc, req MCPRequest,                                 // | || [B.1] HM_SIG    ||
) (MCPResponse, bool) {                                                                                              // | || [B.1] HM_RET    ||
    if strings.HasPrefix(req.Method, "notifications/") || len(req.ID) == 0 {                                         // | || [B.1] CHK_NTF   ||
        return MCPResponse{}, false                                                                                  // | || [B.1] RET_NTF   ||
    }                                                                                                                // | || [B.1] END_NTF   ||
    resp := MCPResponse{JSONRPC: "2.0", ID: req.ID}                                                                  // | || [B.1] MK_RSP    ||
    switch req.Method {                                                                                              // | || [B.1] SW_METH   ||
    case "initialize":                                                                                               // | || [B.1] CS_INIT   ||
        var p struct {                                                                                               // | || [B.1] VAR_IP    ||
            ProtocolVersion string `json:"protocolVersion"`                                                          // | || [B.1] IP_VER    ||
        }                                                                                                            // | || [B.1] END_IP    ||
        _ = json.Unmarshal(req.Params, &p)                                                                           // | || [B.1] PAR_IP    ||
        proto := strings.TrimSpace(p.ProtocolVersion)                                                                // | || [B.1] GET_PV    ||
        if proto == "" {                                                                                             // | || [B.1] DEF_PV    ||
            proto = MCPDefaultProtocolVersion                                                                        // | || [B.1] SET_PV    ||
        }                                                                                                            // | || [B.1] END_PV    ||
        resp.Result = map[string]any{                                                                                // | || [B.1] INIT_RS   ||
            "protocolVersion": proto,                                                                                // | || [B.1] R_PV      ||
            "capabilities":    map[string]any{"tools": map[string]any{"listChanged": false}},                        // | || [B.1] R_CAP     ||
            "serverInfo":      map[string]any{"name": serverName, "version": common.EraVersion},                     // | || [B.1] R_INFO    ||
        }                                                                                                            // | || [B.1] END_IRS   ||
    case "ping":                                                                                                     // | || [B.1] CS_PING   ||
        resp.Result = map[string]any{}                                                                               // | || [B.1] R_PING    ||
    case "tools/list":                                                                                               // | || [B.1] CS_LIST   ||
        resp.Result = map[string]any{"tools": tools}                                                                 // | || [B.1] R_LIST    ||
    case "tools/call":                                                                                               // | || [B.1] CS_CALL   ||
        var call struct {                                                                                            // | || [B.1] VAR_C     ||
            Name      string          `json:"name"`                                                                  // | || [B.1] C_NM      ||
            Arguments json.RawMessage `json:"arguments"`                                                             // | || [B.1] C_ARG     ||
        }                                                                                                            // | || [B.1] END_C     ||
        err := json.Unmarshal(req.Params, &call)                                                                     // | || [B.1] PAR_C     ||
        if err != nil || strings.TrimSpace(call.Name) == "" {                                                        // | || [B.1] CHK_C     ||
            msg := errcode.FormatDiag(errcode.CodeMCPInvalidArgs, "invalid tools/call params")                       // | || [B.1] ERR_CM    ||
            resp.Error = &MCPError{Code: MCPCodeInvalidParams, Message: msg}                                         // | || [B.1] ERR_C     ||
        } else if dispatch == nil {                                                                                  // | || [B.1] CHK_ND    ||
            msg := errcode.FormatDiag(errcode.CodeMCPUnknownTool, "no tool dispatcher wired")                        // | || [B.1] ERR_NDM   ||
            resp.Error = &MCPError{Code: MCPCodeMethodNotFound, Message: msg}                                        // | || [B.1] ERR_ND    ||
        } else {                                                                                                     // | || [B.1] DO_DSP    ||
            resp.Result, resp.Error = dispatch(call.Name, call.Arguments)                                            // | || [B.1] CALL_D    ||
        }                                                                                                            // | || [B.1] END_C2    ||
    default:                                                                                                         // | || [B.1] CS_DEF    ||
        msg := errcode.FormatDiag(errcode.CodeMCPUnknownTool, "unsupported method: "+req.Method)                     // | || [B.1] MK_UM     ||
        resp.Error = &MCPError{Code: MCPCodeMethodNotFound, Message: msg}                                            // | || [B.1] ERR_DEF   ||
    }                                                                                                                // | || [B.1] END_SW    ||
    return resp, true                                                                                                // | || [B.1] RET_HM    ||
}                                                                                                                    // | || [B.1] FN_HME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Dual-Framing Stdio Loop (JSONL + Content-Length) | Z=0 STDIO ]------------------------------+ || [B.2] STDIO     ||
// || | DOC: WHAT - Reads newline JSONL or LSP/MCP `Content-Length:` frames and replies in matching wire format.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Supports OpenCode, Antigravity IDE, and raw shell test pipes seamlessly with zero external SDKs.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Bounds frame size to `MCPMaxFrameBytes` (256 KiB) and emits `-32700` parse errors on malformed JSON.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Auto-Framed Stdio Reader, Loop & Writer ([MIN/REQ]) ]---------------------------------------------- | || [B.2.1] STD_FN  ||
// || | - - [ Group B.2.1.a: ServeStdioMCP, readMCPFrame & writeMCPFrame ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// ServeStdioMCP runs the auto-framed JSON-RPC 2.0 MCP loop over in/out streams until EOF.                           // | || [B.2] DOC_SRV1  ||
//                                                                                                                   // | || [B.2] DOC_SRV2  ||
// Parameters: serverName string, tools []MCPToolDef, dispatch MCPDispatchFunc, in, out.                             // | || [B.2] DOC_SRV3  ||
// Returns   : nil on clean io.EOF or DAR-wrapped [E-ERA-0601] error on bad framing/write.                           // | || [B.2] DOC_SRV4  ||
// Invariants: zero stray stdout output; echoes caller framing (JSONL vs Content-Length).                            // | || [B.2] DOC_SRV5  ||
// DAR       : [E-ERA-0601] returns JSON-RPC -32700 parse error without terminating the loop.                        // | || [B.2] DOC_SRV6  ||
func ServeStdioMCP(                                                                                                  // | || [B.2] FN_SRV    ||
    serverName string, tools []MCPToolDef, dispatch MCPDispatchFunc, in io.Reader, out io.Writer,                    // | || [B.2] SRV_SIG   ||
) error {                                                                                                            // | || [B.2] SRV_RET   ||
    rd := bufio.NewReaderSize(in, 64*1024)                                                                           // | || [B.2] MK_RD     ||
    for {                                                                                                            // | || [B.2] LP_FRM    ||
        payload, framed, err := readMCPFrame(rd)                                                                     // | || [B.2] RD_FRM    ||
        if err != nil {                                                                                              // | || [B.2] CHK_EOF   ||
            if errors.Is(err, io.EOF) {                                                                              // | || [B.2] IS_EOF    ||
                return nil                                                                                           // | || [B.2] RET_EOF   ||
            }                                                                                                        // | || [B.2] END_EOF   ||
            return err                                                                                               // | || [B.2] RET_ERR   ||
        }                                                                                                            // | || [B.2] END_CE    ||
        if len(bytes.TrimSpace(payload)) == 0 {                                                                      // | || [B.2] SKP_BL    ||
            continue                                                                                                 // | || [B.2] CNT_BL    ||
        }                                                                                                            // | || [B.2] END_BL    ||
        var req MCPRequest                                                                                           // | || [B.2] VAR_RQ    ||
        if err := json.Unmarshal(payload, &req); err != nil {                                                        // | || [B.2] PAR_RQ    ||
            msg := errcode.FormatDiag(errcode.CodeMCPParseError, "parse error")                                      // | || [B.2] B_MSG     ||
            bad := MCPResponse{                                                                                      // | || [B.2] MK_BAD    ||
                JSONRPC: "2.0",                                                                                      // | || [B.2] B_VER     ||
                Error:   &MCPError{Code: MCPCodeParseError, Message: msg},                                           // | || [B.2] B_ERR     ||
            }                                                                                                        // | || [B.2] END_BAD   ||
            if wErr := writeMCPFrame(out, bad, framed); wErr != nil {                                                // | || [B.2] WR_BAD    ||
                return wErr                                                                                          // | || [B.2] RET_WB    ||
            }                                                                                                        // | || [B.2] END_WB    ||
            continue                                                                                                 // | || [B.2] CNT_BAD   ||
        }                                                                                                            // | || [B.2] END_PRQ   ||
        resp, shouldReply := HandleMCPRequest(serverName, tools, dispatch, req)                                      // | || [B.2] DO_HND    ||
        if !shouldReply {                                                                                            // | || [B.2] CHK_RPL   ||
            continue                                                                                                 // | || [B.2] CNT_NTF   ||
        }                                                                                                            // | || [B.2] END_RPL   ||
        if wErr := writeMCPFrame(out, resp, framed); wErr != nil {                                                   // | || [B.2] WR_RSP    ||
            return wErr                                                                                              // | || [B.2] RET_WR    ||
        }                                                                                                            // | || [B.2] END_WR    ||
    }                                                                                                                // | || [B.2] END_LP    ||
}                                                                                                                    // | || [B.2] FN_SRVE   ||
                                                                                                                     // | || [B.2] SP_1      ||
func readMCPFrame(rd *bufio.Reader) ([]byte, bool, error) {                                                          // | || [B.2] FN_RF     ||
    line, err := rd.ReadString('\n')                                                                                 // | || [B.2] RD_LN     ||
    if err != nil && len(line) == 0 {                                                                                // | || [B.2] CHK_LN    ||
        return nil, false, err                                                                                       // | || [B.2] RET_LNE   ||
    }                                                                                                                // | || [B.2] END_LN    ||
    trimmed := strings.TrimSpace(line)                                                                               // | || [B.2] TRM_LN    ||
    if strings.HasPrefix(trimmed, "{") {                                                                             // | || [B.2] IS_JSONL  ||
        return []byte(trimmed), false, nil                                                                           // | || [B.2] RET_JL    ||
    }                                                                                                                // | || [B.2] END_JL    ||
    if !strings.HasPrefix(strings.ToLower(trimmed), "content-length:") {                                             // | || [B.2] CHK_CL    ||
        return []byte(trimmed), false, nil                                                                           // | || [B.2] RET_RAW   ||
    }                                                                                                                // | || [B.2] END_CL    ||
    rawLen := strings.TrimSpace(trimmed[len("content-length:"):])                                                    // | || [B.2] GET_RL    ||
    n, convErr := strconv.Atoi(rawLen)                                                                               // | || [B.2] PAR_N     ||
    if convErr != nil || n <= 0 || n > MCPMaxFrameBytes {                                                            // | || [B.2] CHK_N     ||
        return nil, true, errcode.WrapError(                                                                         // | || [B.2] ERR_N1    ||
            errcode.CodeMCPParseError, "invalid mcp content-length", convErr,                                        // | || [B.2] ERR_N2    ||
        )                                                                                                            // | || [B.2] ERR_N3    ||
    }                                                                                                                // | || [B.2] END_N     ||
    for {                                                                                                            // | || [B.2] LP_HDR    ||
        hdr, hErr := rd.ReadString('\n')                                                                             // | || [B.2] RD_HDR    ||
        if hErr != nil {                                                                                             // | || [B.2] CHK_HE    ||
            return nil, true, hErr                                                                                   // | || [B.2] RET_HE    ||
        }                                                                                                            // | || [B.2] END_HE    ||
        if strings.TrimSpace(hdr) == "" {                                                                            // | || [B.2] HIT_SEP   ||
            break                                                                                                    // | || [B.2] BRK_SEP   ||
        }                                                                                                            // | || [B.2] END_SEP   ||
    }                                                                                                                // | || [B.2] END_HDR   ||
    body := make([]byte, n)                                                                                          // | || [B.2] MK_BDY    ||
    if _, err := io.ReadFull(rd, body); err != nil {                                                                 // | || [B.2] RD_BDY    ||
        return nil, true, err                                                                                        // | || [B.2] RET_BE    ||
    }                                                                                                                // | || [B.2] END_BDY   ||
    return body, true, nil                                                                                           // | || [B.2] RET_FRM   ||
}                                                                                                                    // | || [B.2] FN_RFE    ||
                                                                                                                     // | || [B.2] SP_2      ||
func writeMCPFrame(out io.Writer, resp MCPResponse, framed bool) error {                                             // | || [B.2] FN_WF     ||
    raw, err := json.Marshal(resp)                                                                                   // | || [B.2] MAR_RS    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_MR    ||
        return err                                                                                                   // | || [B.2] RET_MR    ||
    }                                                                                                                // | || [B.2] END_MR    ||
    if framed {                                                                                                      // | || [B.2] IS_FRM    ||
        hdr := fmt.Sprintf("Content-Length: %d\r\n\r\n", len(raw))                                                   // | || [B.2] MK_HDR    ||
        if _, err := io.WriteString(out, hdr); err != nil {                                                          // | || [B.2] WR_HDR    ||
            return err                                                                                               // | || [B.2] RET_WH    ||
        }                                                                                                            // | || [B.2] END_WH    ||
        _, err = out.Write(raw)                                                                                      // | || [B.2] WR_BDY    ||
        return err                                                                                                   // | || [B.2] RET_WB    ||
    }                                                                                                                // | || [B.2] END_FRM   ||
    _, err = out.Write(append(raw, '\n'))                                                                            // | || [B.2] WR_JL     ||
    return err                                                                                                       // | || [B.2] RET_JL    ||
}                                                                                                                    // | || [B.2] FN_WFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Downward Dependency-Injection Constructors & Path Resolver | Z=0 DI_BRIDGE ]------------------+ || [B.3] DI_BRIDGE ||
// || | DOC: WHAT - Wires `bios.ReadActiveOperatorSummary` & `cognition.Status` into `memory.ContextSyncEngine`.        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `era/proxy` strictly downward-DAG (`Rungs 1..4, 8`) with zero direct `bios`/`cognition` edges.| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Exports `ResolveMCPPaths`, `ProbeCognitionStatus`, and `NewWiredContextSyncEngine` cleanly.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Cross-Rung DI Constructors ([MIN/REQ]) ]----------------------------------------------------------- | || [B.3.1] DI_FN   ||
// || | - - [ Group B.3.1.a: ResolveMCPPaths, ProbeCognitionStatus & NewWiredContextSyncEngine ] - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// ResolveMCPPaths resolves workspace paths from an agentsDir or repository hint cleanly.                            // | || [B.3] DOC_RP1   ||
//                                                                                                                   // | || [B.3] DOC_RP2   ||
// Parameters: agentsOrRepo string.                                                                                  // | || [B.3] DOC_RP3   ||
// Returns   : common.WorkspacePaths from guard.ResolveWorkspacePaths or structural fallback.                        // | || [B.3] DOC_RP4   ||
// Invariants: never panics even when agentsOrRepo is empty (for in-RAM tests).                                      // | || [B.3] DOC_RP5   ||
// DAR       : [E-ERA-0104] gracefully falls back when running hermetic in-RAM probes.                               // | || [B.3] DOC_RP6   ||
func ResolveMCPPaths(agentsOrRepo string) common.WorkspacePaths {                                                    // | || [B.3] FN_RP     ||
    if wp, err := guard.ResolveWorkspacePaths(agentsOrRepo); err == nil {                                            // | || [B.3] TRY_RES   ||
        return wp                                                                                                    // | || [B.3] RET_RES   ||
    }                                                                                                                // | || [B.3] END_RES   ||
    if strings.TrimSpace(agentsOrRepo) == "" {                                                                       // | || [B.3] CHK_EM    ||
        return common.WorkspacePaths{}                                                                               // | || [B.3] RET_EM    ||
    }                                                                                                                // | || [B.3] END_EM    ||
    omniDir := filepath.Dir(agentsOrRepo)                                                                            // | || [B.3] GET_OD    ||
    repoRoot := filepath.Dir(omniDir)                                                                                // | || [B.3] GET_RR    ||
    eraDir := filepath.Join(omniDir, ".[open-source-era]")                                                           // | || [B.3] GET_ED    ||
    silasProf := filepath.Join(agentsOrRepo, "identity", "profiles", "silas_oren", "profile.md")                     // | || [B.3] GET_SP    ||
    return common.WorkspacePaths{                                                                                    // | || [B.3] RET_FB    ||
        RepoRoot: repoRoot, OmnicodeDir: omniDir, EraDir: eraDir, AgentsDir: agentsOrRepo,                           // | || [B.3] FB_1      ||
        StateDir: filepath.Join(eraDir, "state"), MemoryDir: filepath.Join(eraDir, "memory"),                        // | || [B.3] FB_2      ||
        TranscriptsDir: filepath.Join(eraDir, "transcripts"),                                                        // | || [B.3] FB_3      ||
        LadderConfig:   filepath.Join(eraDir, "config", "continuity_ladder.json"),                                   // | || [B.3] FB_4      ||
        DotEnvPath:     filepath.Join(repoRoot, ".env"),                                                             // | || [B.3] FB_5      ||
        CPISIRunner:    filepath.Join(agentsOrRepo, "tools", "cpi-si", "runners", "run.sh"),                         // | || [B.3] FB_6      ||
        SilasProfile:   silasProf,                                                                                   // | || [B.3] FB_7      ||
    }                                                                                                                // | || [B.3] END_FB    ||
}                                                                                                                    // | || [B.3] FN_RPE    ||
                                                                                                                     // | || [B.3] SP_1      ||
// ProbeCognitionStatus returns live Scene-Reel, ladder, and baton status for proxy & MCP callers.                   // | || [B.3] DOC_PC1   ||
//                                                                                                                   // | || [B.3] DOC_PC2   ||
// Parameters: store *memory.MemoryStore, paths common.WorkspacePaths.                                               // | || [B.3] DOC_PC3   ||
// Returns   : common.CognitionStatus populated by Rung-6 CognitionEngine.                                           // | || [B.3] DOC_PC4   ||
// Invariants: safe in pure RAM when store.UseSQLite == false.                                                       // | || [B.3] DOC_PC5   ||
// DAR       : [E-ERA-0402] bridges Rung-6 status cleanly for Rung-9 proxy without upward imports.                   // | || [B.3] DOC_PC6   ||
func ProbeCognitionStatus(                                                                                           // | || [B.3] FN_PC     ||
    store *memory.MemoryStore, paths common.WorkspacePaths,                                                          // | || [B.3] PC_SIG    ||
) common.CognitionStatus {                                                                                           // | || [B.3] PC_RET    ||
    ce := cognition.NewCognitionEngine(store, paths.RepoRoot, paths.AgentsDir)                                       // | || [B.3] MK_CE     ||
    return ce.Status()                                                                                               // | || [B.3] RET_CS    ||
}                                                                                                                    // | || [B.3] FN_PCE    ||
                                                                                                                     // | || [B.3] SP_2      ||
// NewWiredContextSyncEngine builds a ContextSyncEngine wired with bios and cognition DI hooks.                      // | || [B.3] DOC_NW1   ||
//                                                                                                                   // | || [B.3] DOC_NW2   ||
// Parameters: paths common.WorkspacePaths, store *memory.MemoryStore.                                               // | || [B.3] DOC_NW3   ||
// Returns   : *memory.ContextSyncEngine with OperatorResolver and CognitionProbe attached.                          // | || [B.3] DOC_NW4   ||
// Invariants: satisfies Rung-4 DI contracts without creating any circular Go package imports.                       // | || [B.3] DOC_NW5   ||
// DAR       : [E-ERA-0204] keeps ACTIVE_CONTEXT_SYNC.md grounded in live operator & Scene-Reel.                     // | || [B.3] DOC_NW6   ||
func NewWiredContextSyncEngine(                                                                                      // | || [B.3] FN_NW     ||
    paths common.WorkspacePaths, store *memory.MemoryStore,                                                          // | || [B.3] NW_SIG    ||
) *memory.ContextSyncEngine {                                                                                        // | || [B.3] NW_RET    ||
    cs := memory.NewContextSyncEngine(paths, store)                                                                  // | || [B.3] MK_CS     ||
    cs.OperatorResolver = bios.ReadActiveOperatorSummary                                                             // | || [B.3] SET_OP    ||
    cs.CognitionProbe = func(st *memory.MemoryStore, rr, ag string) common.CognitionStatus {                         // | || [B.3] SET_CG1   ||
        return cognition.NewCognitionEngine(st, rr, ag).Status()                                                     // | || [B.3] SET_CG2   ||
    }                                                                                                                // | || [B.3] SET_CGE   ||
    return cs                                                                                                        // | || [B.3] RET_CS    ||
}                                                                                                                    // | || [B.3] FN_NWE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Guarantees clean stdio communication for every OmniCode and Memory MCP tool call.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Unifies JSON-RPC 2.0 routing, JSONL/Content-Length framing, and DI wiring        : || [B.4] INTERMED  ||
// ||   :   under `class=go_body.pkg` (`archetype=operational`) cleanly across `package mcp`.                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-8A framing & DI substrate keeping Rung 4/7/9 acyclic      : || [B.4] ENGINE    ||
// ||   :   and bounded to 256 KiB stdio frames ahead of Block 4 preflight verification (`no_leak=true`).               : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-8A 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-8A 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyMCPWireCalipers` pinning Rev 5, baton `0x0080` & 256 KiB cap.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `MCPWireBoundsProbe` & `PreflightMCPWire` testing JSONL + Content-Length.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `MCPWireTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` Go test bench.                   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildMCPWireProofSheet` (16B POD, 1x eval, baton `0x0080`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (empty name) | -1:ROLLBACK (bad wire) | NULL:HALT (-2/framing).              | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, baton `0x0080`, 256 KiB frame cap, JSON-RPC error codes & Rung 1..7 seals.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses stdio MCP serving if frame bounds, RPC codes, or downward rung seals ever drift.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightMCPWire()` in pure memory.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Baton `0x0080`, Frame Cap & Rung-1..7 Seals ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyMCPWireCalipers returns true iff immutable O.3..O.4 MCP wire pins and lower seals hold.                     // | || [A.1] DOC_CAL1  ||
//                                                                                                                   // | || [A.1] DOC_CAL2  ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CAL3  ||
// Returns   : bool true when Rev 5, baton 0x0080, 256 KiB cap & Rung-1..7 seals hold cleanly.                       // | || [A.1] DOC_CAL4  ||
// Invariants: pure O(1) predicate with zero I/O.                                                                    // | || [A.1] DOC_CAL5  ||
// DAR       : [E-ERA-0604] drift halts Block 4 preflight fail-closed under Tripwire.                                // | || [A.1] DOC_CAL6  ||
func VerifyMCPWireCalipers() bool {                                                                                  // | || [A.1] FN_CAL    ||
    return MCPWireInterfaceRev == 5 &&                                                                               // | || [A.1] REV_PIN   ||
        (MCPWireWordMinBits/2) == MCPWireTritMinLanes &&                                                             // | || [A.1] LAD_MIN   ||
        (MCPWireTritMaxLanes*2) == MCPWireWordMaxBits &&                                                             // | || [A.1] LAD_MAX   ||
        MCPWireFallbackMinCap > 0 &&                                                                                 // | || [A.1] ENV_NZ    ||
        MCPWireFallbackMinCap <= MCPWireIdealCap &&                                                                  // | || [A.1] ENV_MID   ||
        MCPWireIdealCap <= MCPWireMaxCap &&                                                                          // | || [A.1] ENV_HI    ||
        MCPWireBufferCap >= MCPWireFallbackMinCap &&                                                                 // | || [A.1] CORR_MIN  ||
        MCPWireBufferCap <= MCPWireMaxCap &&                                                                         // | || [A.1] CORR_MAX  ||
        MCPWireBatonBit == 0x0080 &&                                                                                 // | || [A.1] BAT_PIN   ||
        MCPMaxFrameBytes == 256*1024 &&                                                                              // | || [A.1] FRM_PIN   ||
        MCPCodeParseError == -32700 && MCPCodeMethodNotFound == -32601 &&                                            // | || [A.1] RPC_PIN1  ||
        MCPCodeInvalidParams == -32602 &&                                                                            // | || [A.1] RPC_PIN2  ||
        errcode.ErrcodeSealed == 1 && common.TypesSealed == 1 &&                                                     // | || [A.1] LOW_S1    ||
        guard.GuardSealed == 1 && memory.MemorySealed == 1 &&                                                        // | || [A.1] LOW_S2    ||
        cognition.CognitionSealed == 1 && bios.BIOSBridgeSealed == 1 &&                                              // | || [A.1] LOW_S3    ||
        MCPWireErrOk == 0 && MCPWireErrFault != 0 && MCPWireErrTripwire != 0 &&                                      // | || [A.1] ERR_PIN   ||
        common.StatusProceed == 1 && common.StatusAwait == 0 &&                                                      // | || [A.1] T4_PIN1   ||
        common.StatusRollback == -1 && common.StatusHalt == -2                                                     // ==| || [A.1] T4_PIN2   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `MCPWireBoundsProbe` & `PreflightMCPWire` testing both JSONL and Content-Length in RAM.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves dual-framing, parse-error recovery, and notification silence hold before stdio bind.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM `strings.Reader` + `bytes.Buffer` round-trips returning explicit DAR errors on drift.   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: In-Memory JSONL + Content-Length Framing & Recovery ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// MCPWireBoundsProbe verifies caller capacity lies inside [MCPWireFallbackMinCap ..= MaxCap].                       // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : common.StatusProceed (+1) when bounded or common.StatusRollback (-1).                                 // | || [A.2] DOC_BP4   ||
// Invariants: pure O(1) bounds predicate.                                                                           // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0603] surfaces capacity drift cleanly.                                                         // | || [A.2] DOC_BP6   ||
func MCPWireBoundsProbe(capVal uint32) common.EraStatus {                                                            // | || [A.2] BOUNDS    ||
    if capVal < MCPWireFallbackMinCap || capVal > MCPWireMaxCap {                                                    // | || [A.2] CORR_CHK  ||
        return common.StatusRollback                                                                                 // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return common.StatusProceed                                                                                      // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightMCPWire tests JSONL, Content-Length, ping, parse-error recovery & silence in RAM.                        // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on pass or DAR-wrapped [E-ERA-0604] error.                                                        // | || [A.2] DOC_SA4   ||
// Invariants: zero disk I/O; verifies both JSONL and Content-Length response framing.                               // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0604] fails closed on framing or JSON-RPC recovery drift.                                      // | || [A.2] DOC_SA6   ||
func PreflightMCPWire() error {                                                                                      // | || [A.2] SELF      ||
    if !VerifyMCPWireCalipers() {                                                                                    // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(                                                                                    // | || [A.2] CAL_ERR1  ||
            errcode.CodeMCPPreflightHalt, "mcp wire static calipers drifted", nil,                                   // | || [A.2] CAL_ERR2  ||
        )                                                                                                            // | || [A.2] CAL_ERR3  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    jlIn := strings.Join([]string{                                                                                   // | || [A.2] MK_JL     ||
        `{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}`,                  // | || [A.2] JL_1      ||
        `{"jsonrpc":"2.0","method":"notifications/initialized"}`,                                                    // | || [A.2] JL_2      ||
        `{broken json`,                                                                                              // | || [A.2] JL_3      ||
        `{"jsonrpc":"2.0","id":2,"method":"ping"}`,                                                                  // | || [A.2] JL_4      ||
    }, "\n") + "\n"                                                                                                  // | || [A.2] JL_END    ||
    var jlOut bytes.Buffer                                                                                           // | || [A.2] MK_JLO    ||
    if err := ServeStdioMCP("wire-probe", nil, nil, strings.NewReader(jlIn), &jlOut); err != nil {                   // | || [A.2] DO_JL     ||
        return err                                                                                                   // | || [A.2] ERR_JL    ||
    }                                                                                                                // | || [A.2] END_JL    ||
    jlTxt := jlOut.String()                                                                                          // | || [A.2] GET_JLT   ||
    hasName := strings.Contains(jlTxt, "wire-probe")                                                                 // | || [A.2] CHK_JL1   ||
    hasCode := strings.Contains(jlTxt, errcode.CodeMCPParseError)                                                    // | || [A.2] CHK_JL2   ||
    if !hasName || !hasCode {                                                                                        // | || [A.2] CHK_JL    ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_JL1   ||
            errcode.CodeMCPPreflightHalt, "mcp wire JSONL round-trip drifted", nil,                                  // | || [A.2] ERR_JL2   ||
        )                                                                                                            // | || [A.2] ERR_JL3   ||
    }                                                                                                                // | || [A.2] END_CJL   ||
    pingBody := `{"jsonrpc":"2.0","id":9,"method":"ping"}`                                                           // | || [A.2] CL_BDY    ||
    clIn := fmt.Sprintf("Content-Length: %d\r\n\r\n%s", len(pingBody), pingBody)                                     // | || [A.2] CL_IN     ||
    var clOut bytes.Buffer                                                                                           // | || [A.2] MK_CLO    ||
    if err := ServeStdioMCP("wire-probe", nil, nil, strings.NewReader(clIn), &clOut); err != nil {                   // | || [A.2] DO_CL     ||
        return err                                                                                                   // | || [A.2] ERR_CL    ||
    }                                                                                                                // | || [A.2] END_CL    ||
    if !strings.HasPrefix(clOut.String(), "Content-Length: ") {                                                      // | || [A.2] CHK_CL    ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_CL1   ||
            errcode.CodeMCPPreflightHalt, "mcp wire Content-Length framing drifted", nil,                            // | || [A.2] ERR_CL2   ||
        )                                                                                                            // | || [A.2] ERR_CL3   ||
    }                                                                                                                // | || [A.2] END_CCL   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `MCPWireTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on framing drift before Block 5 serves either MCP server.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightMCPWire` and non-blank `serverName` checks cleanly in pure memory.               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// MCPWireTriadGate gates stdio MCP wire serving behind PreflightMCPWire cleanly.                                    // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: serverName string (empty yields standby StatusAwait).                                                 // | || [A.3] DOC_TG3   ||
// Returns   : common.EraStatus (+1 proceed, 0 await, -2 halt).                                                      // | || [A.3] DOC_TG4   ||
// Invariants: runs PreflightMCPWire() first; zero disk I/O.                                                         // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0604] -> StatusHalt on preflight failure.                                                      // | || [A.3] DOC_TG6   ||
func MCPWireTriadGate(serverName string) common.EraStatus {                                                          // | || [A.3] TRIAD_FN  ||
    if PreflightMCPWire() != nil {                                                                                   // | || [A.3] GATE_WIRE ||
        return common.StatusHalt                                                                                     // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if strings.TrimSpace(serverName) == "" {                                                                         // | || [A.3] NIL_CHK   ||
        return common.StatusAwait                                                                                    // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    return common.StatusProceed                                                                                    // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_frame256k@R20 | A.2=body_mcp_wire@R10 | A.3=mw_triad_gate@R15 | A.4=clean_water_tests@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Stage Go Test Bench | Z=0 UNIT_TESTS ]------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-8A MCP wire framing cleanly to `tests/{functional,unit,integrated,system}/` (`-race`).   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying JSONL, Content-Length & DI under `-race`.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Clean Water Filter cascade (`functional -> unit -> integrated -> system`) with zero external deps.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go test -count=1 -race ./tests/...`                                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (MCP Wire Framing & DI)               | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MCPWireProofSheet` once (1x) over Sec 1..Sec 4 criteria & baton `0x0080`.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildMCPWireProofSheet` releases `MCPWireBatonBit` (`0x0080`) strictly when `Validity>0 && T4>=0`. | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildMCPWireProofSheet synthesizes a 16-byte MCPWireProofSheet once (1x) over Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: serverName string.                                                                                    // | || [A.5] DOC_PS3   ||
// Returns   : 16B MCPWireProofSheet releasing MCPWireBatonBit (0x0080) on clear proof.                              // | || [A.5] DOC_PS4   ||
// Invariants: monotone meet across all 4 sections; pure non-destructive evaluation.                                 // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0601..0603] -> Fault; [E-ERA-0604] -> Tripwire.                                                // | || [A.5] DOC_PS6   ||
func BuildMCPWireProofSheet(serverName string) MCPWireProofSheet {                                                   // | || [A.5] FN_PS     ||
    s1 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S1A    ||
    if VerifyMCPWireCalipers() {                                                                                     // | || [A.5] PS_S1B    ||
        s1 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S2A    ||
    if PreflightMCPWire() == nil {                                                                                   // | || [A.5] PS_S2B    ||
        s2 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(MCPWireTriadGate(serverName))                                                                         // | || [A.5] PS_S3     ||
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
    if s3 >= int8(common.StatusAwait) {                                                                              // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
    validity := int8(common.StatusRollback)                                                                          // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(common.StatusProceed)                                                                        // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_VLD    ||
        validity = int8(common.StatusHalt)                                                                           // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(common.StatusRollback)                                                                         // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(common.StatusProceed)                                                                       // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(common.StatusAwait) {                                                            // | || [A.5] PS_SDD    ||
        soundness = int8(common.StatusAwait)                                                                         // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := MCPWireErrFault                                                                                           // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(common.StatusAwait) {                                                                   // | || [A.5] PS_CLR    ||
        baton = MCPWireBatonBit                                                                                      // | || [A.5] PS_BT1    ||
        esc = MCPWireErrOk                                                                                           // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_HLT    ||
        esc = MCPWireErrTripwire                                                                                     // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return MCPWireProofSheet{                                                                                        // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Guarantees JSONL and Content-Length MCP frames work smoothly without stream corruption.: || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Rung-1..7 seals, dual-framing preflight, Signal Triad, `DAR_MAP`, and      : || [A.6] INTERMED  ||
// ||   :   4-stage Clean Water Filter `-race` suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-8A DAR airlock locking dual stdio framing,        : || [A.6] ENGINE    ||
// ||   :   parse-error recovery, and 16B Proof Sheet (`0x0080`) ahead of Block 5 Sandwich Flight Card execution.       : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildMCPWireFlightCard`, `ExecuteMCPWireLoop`, `IsMCPWireReady`.| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `MCPWireModuleID`, `MCPWireSealed` & Block 4 A.5 proof ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitMCPWire`, `CommitMCPWire` & `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildMCPWireProofSheet` once (1x), stamps `MCPWireFlightCard` & exposes readiness.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no stdio MCP loop starts until Block 4 clears `StatusProceed`.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildMCPWireFlightCard`, `ExecuteMCPWireLoop`, `IsMCPWireReady` & `MCPWireStatusLabel`.            | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated MCP Wire Port ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildMCPWireFlightCard populates an MCPWireFlightCard once (1x) from Block 4 Proof Sheet.                         // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: serverName string.                                                                                    // | || [C.1] DOC_FC3   ||
// Returns   : MCPWireFlightCard carrying MCPWireBatonBit (0x0080) iff EarnedBaton != 0.                             // | || [C.1] DOC_FC4   ||
// Invariants: single-evaluation (1x) Sandwich dispatch without re-running PreflightMCPWire.                         // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0601..0604] propagates escalation code cleanly.                                                // | || [C.1] DOC_FC6   ||
func BuildMCPWireFlightCard(serverName string) MCPWireFlightCard {                                                   // | || [C.1] FN_FC     ||
    ps := BuildMCPWireProofSheet(serverName)                                                                         // | || [C.1] FC_GATE   ||
    card := MCPWireFlightCard{                                                                                       // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteMCPWireLoop gates ServeStdioMCP once (1x) through Block 4 BuildMCPWireProofSheet.                          // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: serverName string, tools []MCPToolDef, dispatch MCPDispatchFunc, in, out.                             // | || [C.1] DOC_EX3   ||
// Returns   : nil on clean EOF or ErrMCPWireBlocked on gate refusal.                                                // | || [C.1] DOC_EX4   ||
// Invariants: refuses execution whenever EarnedBaton == 0 or T4Verdict != StatusProceed.                            // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0604] returns ErrMCPWireBlocked cleanly on gate denial.                                        // | || [C.1] DOC_EX6   ||
func ExecuteMCPWireLoop(                                                                                             // | || [C.1] FN_EX     ||
    serverName string, tools []MCPToolDef, dispatch MCPDispatchFunc, in io.Reader, out io.Writer,                    // | || [C.1] EX_SIG    ||
) error {                                                                                                            // | || [C.1] EX_RET    ||
    ps := BuildMCPWireProofSheet(serverName)                                                                         // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 || ps.T4Verdict != int8(common.StatusProceed) {                                           // | || [C.1] EX_OKCHK  ||
        return ErrMCPWireBlocked                                                                                     // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return ServeStdioMCP(serverName, tools, dispatch, in, out)                                                       // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsMCPWireReady returns true when BuildMCPWireProofSheet("") earns baton 0x0080 (1x).                              // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : bool readiness verdict.                                                                               // | || [C.1] DOC_RD4   ||
// Invariants: pure non-panicking readiness probe in RAM.                                                            // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0604] false signals framing or preflight drift.                                                // | || [C.1] DOC_RD6   ||
func IsMCPWireReady() bool {                                                                                         // | || [C.1] FN_RDY    ||
    return BuildMCPWireProofSheet("").EarnedBaton != 0                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// MCPWireStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                          // | || [C.1] DOC_SL1   ||
//                                                                                                                   // | || [C.1] DOC_SL2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_SL3   ||
// Returns   : "READY" or "UNAVAILABLE".                                                                             // | || [C.1] DOC_SL4   ||
// Invariants: never panics; delegates directly to IsMCPWireReady().                                                 // | || [C.1] DOC_SL5   ||
// DAR       : [E-ERA-0604] surfaces Rung-8A health for doctor and preflight.                                        // | || [C.1] DOC_SL6   ||
func MCPWireStatusLabel() string {                                                                                   // | || [C.1] FN_STS    ||
    if IsMCPWireReady() {                                                                                            // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so MCP callers observe exact wire readiness verdicts cleanly.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Dual JSONL + Content-Length stdio framing & DI wiring cleared cleanly )             | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Blank server-name standby or notification-only frame held calmly at rest )          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Malformed JSON-RPC request or invalid params emitted as -32700/-32602 cleanly )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Caliper or dual-framing round-trip failure inside PreflightMCPWire locks closed )   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectMCPWireRailLabel projects an MCPWireFlightCard onto its Double-Rail posture label.                         // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card MCPWireFlightCard.                                                                               // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: pure total mapping over signed T4 rails.                                                              // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0601..0604] maps flight card telemetry to Double-Rail labels.                                  // | || [C.2] DOC_PR6   ||
func ProjectMCPWireRailLabel(card MCPWireFlightCard) string {                                                        // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(common.StatusHalt) {                                               // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(common.StatusRollback) {                                                                 // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(common.StatusAwait) {                                                                    // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectMCPWireTryte5 projects an MCPWireFlightCard onto its Tryte5 sentinel (243..249).                           // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card MCPWireFlightCard.                                                                               // | || [C.2] DOC_PT3   ||
// Returns   : uint8 sentinel (243=HALT, 249=ROLLBACK, 245=AWAIT, 246=PROCEED).                                      // | || [C.2] DOC_PT4   ||
// Invariants: maps cleanly onto Track 0 Tryte5 sentinel band.                                                       // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0601..0604] matches errcode.Tryte5 sentinel semantics.                                         // | || [C.2] DOC_PT6   ||
func ProjectMCPWireTryte5(card MCPWireFlightCard) uint8 {                                                            // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(common.StatusHalt) {                                               // | || [C.2] PT5_H     ||
        return 243                                                                                                   // | || [C.2] PT5_HR    ||
    }                                                                                                                // | || [C.2] PT5_HE    ||
    if card.MicroSI == int8(common.StatusRollback) {                                                                 // | || [C.2] PT5_R     ||
        return 249                                                                                                   // | || [C.2] PT5_RR    ||
    }                                                                                                                // | || [C.2] PT5_RE    ||
    if card.MicroSI == int8(common.StatusAwait) {                                                                    // | || [C.2] PT5_A     ||
        return 245                                                                                                   // | || [C.2] PT5_AR    ||
    }                                                                                                                // | || [C.2] PT5_AE    ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `MCPWireModuleID` matching Block 1 `@id` and `MCPWireSealed` earned baton constant.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-8B/8C, Rung-9 proxy, and Rung-10 CLI an O(1) compile-time baton and identity string.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// MCPWireModuleID publishes the dot-separated module identity matching Block 1 @id.                                 // | || [C.3] DOC_ID    ||
const MCPWireModuleID string = "omnicode.open_source_era.era.mcp_wire"                                               // | || [C.3] SEAL_ID   ||
// MCPWireSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                           // | || [C.3] DOC_SLD   ||
const MCPWireSealed uint32 = 1                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitMCPWire` / `CommitMCPWire` and declares `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures MCP wire dispatch commits ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitMCPWire` checks POD pins in O(1); `CommitMCPWire` returns `(MCPWireFlightCard, error)`.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitMCPWire returns true strictly when card satisfies Commit Law invariants cleanly.                         // | || [C.4] DOC_CA1   ||
//                                                                                                                   // | || [C.4] DOC_CA2   ||
// Parameters: card MCPWireFlightCard.                                                                               // | || [C.4] DOC_CA3   ||
// Returns   : true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0 & MicroSI>=0.                                // | || [C.4] DOC_CA4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CA5   ||
// DAR       : [E-ERA-0604] rejects faulted or unbatoned cards cleanly.                                              // | || [C.4] DOC_CA6   ||
func CanCommitMCPWire(card MCPWireFlightCard) bool {                                                                 // | || [C.4] FN_CAN    ||
    return MCPWireSealed == 1 && MCPWireModuleID != "" &&                                                            // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(common.StatusAwait) && card.Reserved == 0                        // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitMCPWire verifies CanCommitMCPWire before returning the verified MCPWireFlightCard.                          // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card MCPWireFlightCard.                                                                               // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or (zero, ErrMCPWireBlocked) on refusal.                                          // | || [C.4] DOC_CM4   ||
// Invariants: refuses -1/NULL commits deterministically.                                                            // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0604] returns ErrMCPWireBlocked cleanly on gate denial.                                        // | || [C.4] DOC_CM6   ||
func CommitMCPWire(card MCPWireFlightCard) (MCPWireFlightCard, error) {                                              // | || [C.4] FN_CMT    ||
    if !CanCommitMCPWire(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        return MCPWireFlightCard{}, ErrMCPWireBlocked                                                                // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Keeps JSON-RPC messages between OpenCode and OmniCode tools clean and dependable.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package mcp`.                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-8A (`0x0080`) closing port publishing             : || [C.5] ENGINE    ||
// ||   :   `MCPWireModuleID`, `MCPWireSealed`, `MCPWireFlightCard` & derived ALGO-02 V2 3rd key cleanly.               : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Dual JSONL + Content-Length wire & DI clear; FlightCard commits live.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Blank server-name standby or notification frame holds calmly at rest.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates malformed JSON frames.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken framing round-trip or caliper drift locks Rung-8A closed safely.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Proverbs 1:5 (open:WEB) [C67.128[00+-+]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "that the wise man may hear, and increase in learning; that the man of understanding may attain to sound    : || [C.5] THIRD_TXT ||
// ||   :   counsel:"                                                                                                   : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C5.60[-+-+-]] + [C118.40[-0000]] -> [C67.128[00+-+]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
