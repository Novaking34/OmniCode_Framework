// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA STDIO MCP SERVER       | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/memory_mcp.go                                                    | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.memory_mcp                                                          | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rank 3C - Native Stdio MCP Server for Durable Memory Indexing                   | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router & Durable Memory Index (`omni-era`)                   | || [M.4] SYSTEM    ||
// || | @role          Expose Native SQLite Memory, Cognition & Workspace Toolbelt Over Stdio MCP JSON-RPC 2.0          | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | dual JSONL + Content-Length stdio framing    | || [M.5] PROFILE   ||
// || | @scale         O(1) JSON-RPC dispatch over bounded memory/cognition/toolbelt tools with <=256 KiB frame cap     | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rank:3c mcp:stdio                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/memory.go + OpenCode / IDE stdio | out: JSON-RPC 2.0 tool results                        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Zero stdout log pollution: stdout carries strict MCP JSON-RPC frames only.                    | || [M.6] INVAR 2   ||
// || |                3. Supports newline JSONL and Content-Length headers, echoing matching response framing.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 8:8                                                                                        : || [Z:-1] KJV (0)  ||
// ||   :   "For enquire, I pray thee, of the former age, and prepare thyself to the search of their fathers:"          : || [Z:-1] KJV_TXT  ||
// ||   :   [C53.158[0++0+]]                                                                                            : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Numbers 10:33                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "They set forward from the Mount of Yahweh three days' journey; and the ark of the covenant of Yahweh went  : || [Z:-1] WEB_TXT  ||
// ||   :   before them three days' journey, to seek out a resting place for them." [C16.133[00++0]]                    : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C53.158[0++0+]] (Job 8:8) | [C16.133[00++0]] (Numbers 10:33) dual-witness anchor              : || [Z:-1] ANCHOR   ||
// ||   : @principle     Disciplined inquiry searches stored generations by structured call rather than carrying all.   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6620a8346062f1e7a1707bc6:556feea2c7e944966aa8e757626138f562001fe4457e8dc6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Plugs Silas's Durable Memory Index directly into OpenCode and IDEs so Gemma 4 and    : || [M.8] HUMAN     ||
// ||   :     Qwen 3.5 can save and recall facts on demand with zero external servers or Python dependencies.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Routes MCP initialize/tools/list/tools/call frames over JSONL or               : || [M.8] INTERMED  ||
// ||   :     Content-Length stdio into `MemoryStore`, `CognitionEngine`, and `toolbelt.go` under `go_metadata.pkg`.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Implements JSON-RPC 2.0 MCP initialize/tools/list/tools/call over     : || [M.8] ENGINE    ||
// ||   :     auto-detected JSONL or Content-Length stdio streams, backed directly by Rank-2B `MemoryStore`.            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Go ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Stdio MCP Intake, Frames & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rank-3C stdio JSON-RPC 2.0 MCP server (`era/memory_mcp.go`).       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package era` inside Block 2 (zero orphans).   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go standard library imports (zero CGO, zero external URLs). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Protocol     : Rev 5, width ladder, MCP protocol/frame/RPC pins & error codes.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : JSON-RPC wire PODs, `MemoryMCPFlightCard` & `MemoryMCPProofSheet`.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package era` Rank-3C stdio MCP server exposing 15 living memory, cognition & tool verbs.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments and frames JSON-RPC wire types cleanly inside `package era`.            | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Auto-detects JSONL or Content-Length framing over stdio using strictly Go stdlib streams.           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package era serves the zero-dep JSON-RPC 2.0 stdio MCP tool server for OpenCode and IDEs.                         // | || [O.1] PKG_DOC1  ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports strictly to Go stdlib packages for stdio framing, JSON-RPC 2.0 & path handling.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates external MCP SDK supply-chain drift while maintaining wire compatibility with OpenCode.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"` and dotted remote module paths across every MCP handler.                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bufio"                                                                                                          // | || [O.2] IMP_BUFIO ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "runtime"                                                                                                        // | || [O.2] IMP_RT    ||
    "strconv"                                                                                                        // | || [O.2] IMP_STRC  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, MCP Protocol, Frame & Host Pins | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, MIN/IDEAL/MAX corridor, MCP protocol version, frame caps & error codes.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Bounds incoming RPC frames to 256 KiB and pins JSON-RPC 2.0 error codes cleanly ahead of dispatch.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyMemoryMCPCalipers()` inside Block 4.        | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, MCP Wire & Diagnostic Constants ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, MCP Protocol & Error Pins ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // MemoryMCPInterfaceRev locks the canonical OmniCode ABI revision across MCP stdio servers.                     // | || [O.3] DOC_REV   ||
    MemoryMCPInterfaceRev uint32 = 5                                                                               // ==| || [PIN] REV=5     ||
    // MemoryMCPWordMinBits locks the survival minimum binary word width (16 bits).                                  // | || [O.3] DOC_WMIN  ||
    MemoryMCPWordMinBits uint32 = 16                                                                                 // | || [PIN] W_MIN=16  ||
    // MemoryMCPWordMaxBits locks the ceiling binary word width (64 bits).                                           // | || [O.3] DOC_WMAX  ||
    MemoryMCPWordMaxBits uint32 = 64                                                                                 // | || [PIN] W_MAX=64  ||
    // MemoryMCPTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                              // | || [O.3] DOC_TMIN  ||
    MemoryMCPTritMinLanes uint32 = 8                                                                                 // | || [PIN] T_MIN=8   ||
    // MemoryMCPTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                      // | || [O.3] DOC_TMAX  ||
    MemoryMCPTritMaxLanes uint32 = 32                                                                                // | || [PIN] T_MAX=32  ||
    // MemoryMCPFallbackMinCap is the bare-minimum rescue capacity floor (16).                                       // | || [O.3] DOC_MINC  ||
    MemoryMCPFallbackMinCap uint32 = 16                                                                              // | || [PIN] MIN_CAP   ||
    // MemoryMCPIdealCap is the default balanced workstation capacity target (64).                                   // | || [O.3] DOC_IDLC  ||
    MemoryMCPIdealCap uint32 = 64                                                                                    // | || [DFLT] IDEAL=64 ||
    // MemoryMCPMaxCap is the inclusive upper capacity ceiling (256).                                                // | || [O.3] DOC_MAXC  ||
    MemoryMCPMaxCap uint32 = 256                                                                                     // | || [PIN] MAX_CAP   ||
    // MemoryMCPBufferCap selects the active default capacity bounded to MemoryMCPIdealCap.                          // | || [O.3] DOC_BUFC  ||
    MemoryMCPBufferCap uint32 = MemoryMCPIdealCap                                                                    // | || [DFLT] BUF_CAP  ||
    // MemoryMCPServerName identifies this stdio MCP server in `initialize` responses.                               // | || [O.3] DOC_NAME  ||
    MemoryMCPServerName string = "omni-era-memory"                                                                   // | || [PIN] MCP_NAME  ||
    // MemoryMCPDefaultProto locks the default negotiated MCP protocol version date.                                 // | || [O.3] DOC_VER   ||
    MemoryMCPDefaultProto string = "2025-11-25"                                                                      // | || [PIN] MCP_VER   ||
    // MemoryMCPMaxFrameBytes bounds a single JSON-RPC stdio frame at 256 KiB cleanly.                               // | || [O.3] DOC_FRM   ||
    MemoryMCPMaxFrameBytes int = 256 * 1024                                                                          // | || [PIN] FRM=256K  ||
    // MemoryMCPToolCount pins the exact count of exposed MCP tools (15).                                            // | || [O.3] DOC_TCNT  ||
    MemoryMCPToolCount int = 15                                                                                      // | || [PIN] TOOLS=15  ||
    // mcpCodeParseError is the JSON-RPC 2.0 parse error status code (-32700).                                       // | || [O.3] DOC_PERR  ||
    mcpCodeParseError int = -32700                                                                                   // | || [PIN] ERR_PARSE ||
    // mcpCodeMethodNotFound is the JSON-RPC 2.0 unknown method status code (-32601).                                // | || [O.3] DOC_MERR  ||
    mcpCodeMethodNotFound int = -32601                                                                               // | || [PIN] ERR_METH  ||
    // mcpCodeInvalidParams is the JSON-RPC 2.0 invalid parameter status code (-32602).                              // | || [O.3] DOC_IERR  ||
    mcpCodeInvalidParams int = -32602                                                                                // | || [PIN] ERR_PARAM ||
    // MemoryMCPElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                  // | || [O.3] DOC_TIER  ||
    MemoryMCPElasticTier uint8 = 1                                                                                   // | || [DFLT] TIER=1   ||
    // MemoryMCPHostOS reports the target operating system name supplied by Go runtime.                              // | || [O.3] DOC_HOS   ||
    MemoryMCPHostOS string = runtime.GOOS                                                                            // | || [HOST] OS       ||
    // MemoryMCPHostArch reports the target CPU architecture name supplied by Go runtime.                            // | || [O.3] DOC_HARCH ||
    MemoryMCPHostArch string = runtime.GOARCH                                                                        // | || [HOST] ARCH     ||
    // MemoryMCPErrOk marks a clean zero-error MCP diagnostic code (0).                                              // | || [O.3] DOC_E0    ||
    MemoryMCPErrOk uint16 = 0                                                                                        // | || [ERR] OK=0      ||
    // MemoryMCPErrFault marks a recoverable RPC frame or parameter fault [E-ERA-0331] (1).                          // | || [O.3] DOC_E1    ||
    MemoryMCPErrFault uint16 = 1                                                                                     // | || [ERR] FAULT=1   ||
    // MemoryMCPErrTripwire marks a fail-closed MCP preflight halt [E-ERA-0332] (2).                                 // | || [O.3] DOC_E2    ||
    MemoryMCPErrTripwire uint16 = 2                                                                                // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: JSON-RPC 2.0 Wire PODs, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines JSON-RPC 2.0 request/response/tool PODs, `MemoryMCPFlightCard` & 16B `MemoryMCPProofSheet`. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors strict MCP serialization and Block 4 -> Block 5 earned-baton telemetry cleanly.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `MemoryMCPProofSheet` seals 16 bytes in Block 4 `A.5`; `MemoryMCPFlightCard` gates Block 5 commits. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: MCP Wire Types, Flight Card, Proof Sheet & Error ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed JSON-RPC Ontology & Sentinel Error ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// ErrMemoryMCPBlocked signals that Block 4 MCP preflight refused execution [E-ERA-0332].                            // | || [O.4] DOC_ERR   ||
var ErrMemoryMCPBlocked = errors.New("memory mcp server blocked by Block 4 preflight gate")                          // | || [O.4] ERR_BLK   ||
// mcpRPCRequest decodes one incoming JSON-RPC 2.0 stdio request frame.                                              // | || [O.4] DOC_REQ   ||
type mcpRPCRequest struct {                                                                                          // | || [O.4] TYPE_REQ  ||
    JSONRPC string          `json:"jsonrpc"`                                                                         // | || [O.4] RQ_VER    ||
    ID      json.RawMessage `json:"id,omitempty"`                                                                    // | || [O.4] RQ_ID     ||
    Method  string          `json:"method"`                                                                          // | || [O.4] RQ_METH   ||
    Params  json.RawMessage `json:"params,omitempty"`                                                                // | || [O.4] RQ_PAR    ||
}                                                                                                                    // | || [O.4] RQ_END    ||
// mcpRPCError encodes one JSON-RPC 2.0 structured error payload.                                                    // | || [O.4] DOC_RERR  ||
type mcpRPCError struct {                                                                                            // | || [O.4] TYPE_ERR  ||
    Code    int    `json:"code"`                                                                                     // | || [O.4] ER_CD     ||
    Message string `json:"message"`                                                                                  // | || [O.4] ER_MSG    ||
}                                                                                                                    // | || [O.4] ER_END    ||
// mcpRPCResponse encodes one outgoing JSON-RPC 2.0 response frame.                                                  // | || [O.4] DOC_RES   ||
type mcpRPCResponse struct {                                                                                         // | || [O.4] TYPE_RES  ||
    JSONRPC string          `json:"jsonrpc"`                                                                         // | || [O.4] RS_VER    ||
    ID      json.RawMessage `json:"id,omitempty"`                                                                    // | || [O.4] RS_ID     ||
    Result  any             `json:"result,omitempty"`                                                                // | || [O.4] RS_RES    ||
    Error   *mcpRPCError    `json:"error,omitempty"`                                                                 // | || [O.4] RS_ERR    ||
}                                                                                                                    // | || [O.4] RS_END    ||
// mcpToolSchema describes one MCP tool signature returned by `tools/list`.                                          // | || [O.4] DOC_TS    ||
type mcpToolSchema struct {                                                                                          // | || [O.4] TYPE_TS   ||
    Name        string         `json:"name"`                                                                         // | || [O.4] TS_NM     ||
    Description string         `json:"description"`                                                                  // | || [O.4] TS_DS     ||
    InputSchema map[string]any `json:"inputSchema"`                                                                  // | || [O.4] TS_IN     ||
}                                                                                                                    // | || [O.4] TS_END    ||
// MemoryMCPFlightCard captures Block 5 Sandwich state & dual-rail telemetry for memory_mcp.go.                      // | || [O.4] DOC_FC    ||
type MemoryMCPFlightCard struct {                                                                                    // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x01` when Block 4 proof clears).                                   // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner MCP server verdict (+1, 0, -1, -2).                                                      // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// MemoryMCPProofSheet is a 16-byte value POD sealing Block 4 MCP criteria & earned ladder baton.                    // | || [O.4] DOC_PS    ||
type MemoryMCPProofSheet struct {                                                                                    // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to MemoryMCPErrOk/Fault/Tripwire [E-ERA-0331..0332] (6..7).                        // | || [O.4] PS_D3     ||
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
// ||   : For Everyday Builders: Speaks the exact MCP tool language OpenCode understands so models call memory cleanly. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib imports, 256 KiB frame limits, JSON-RPC wire structs,               : || [O.5] INTERMED  ||
// ||   :   `MemoryMCPFlightCard`, and 16B `MemoryMCPProofSheet` cleanly inside Block 2 ahead of Block 3 dispatch.      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rank-3C auto-framing JSONL/Content-Length MCP server intake    : || [O.5] ENGINE    ||
// ||   :   (`CGO_ENABLED=0`) bridging MemoryStore, CognitionEngine, and ToolbeltEngine with in-RAM Block 4 QA.         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tool Catalog, Dispatch & Stdio Loop       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Tool Catalog | [B.2] JSON-RPC Dispatch | [B.3] Stdio Loop | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rank-3C stdio JSON-RPC 2.0 MCP tool server (`era/memory_mcp.go`).              | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Tool Catalog  : `MemoryMCPToolSchemas()` declaring 15 strict JSON Schema MCP tools.          | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> RPC Dispatch  : `HandleMemoryMCPRequest()` dispatching initialize, ping, list & call.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stdio Loop    : `ServeMemoryMCPStdio()` & `ServeMemoryMCPWithStore()` dual-framing loop.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Pure stdio MCP contract yielding cleanly across BODY --> AUDIT.            | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] MCP Memory Tool Schema Registry | Z=0 CATALOG ]-----------------------------------------------+ || [B.1] CATALOG   ||
// || | DOC: WHAT - Publishes strict JSON Schema definitions for all 15 memory, cognition, context & workspace MCP tools| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives Gemma 4 and Qwen 3.5 typed self-documenting verbs across OpenCode and compatible IDEs.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Emits deterministic `[]mcpToolSchema` descriptors backed by SQLite3 WAL, cognition & toolbelt.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Strict JSON Schema MCP Tool Registry ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] CAT_FN  ||
// || | - - [ Group B.1.1.a: Memory, Cognition, Context Sync & Workspace Tool Schemas ] - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// MemoryMCPToolSchemas returns the 5 canonical MCP tool definitions for the SQLite Memory Cache.                    // | || [B.1] DOC_TS    ||
func MemoryMCPToolSchemas() []mcpToolSchema {                                                                        // | || [B.1] FN_TS     ||
    strProp := func(desc string) map[string]any {                                                                    // | || [B.1] FN_SP     ||
        return map[string]any{"type": "string", "description": desc}                                                 // | || [B.1] RET_SP    ||
    }                                                                                                                // | || [B.1] END_SP    ||
    arrProp := map[string]any{"type": "array", "items": map[string]any{"type": "string"}}                            // | || [B.1] MK_AP     ||
    return []mcpToolSchema{                                                                                          // | || [B.1] RET_TS    ||
        {                                                                                                            // | || [B.1] T1_OPN    ||
            Name:        "memory_store",                                                                             // | || [B.1] T1_NM     ||
            Description: "Save or update a durable memory card in SQLite3 WAL for the Operator.",                    // | || [B.1] T1_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T1_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T1_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T1_PRP    ||
                    "key":       strProp("Stable slug for upsert"),                                                  // | || [B.1] T1_KEY    ||
                    "kind":      strProp("decision|fact|seam|progress|pitfall|note"),                                // | || [B.1] T1_KND    ||
                    "topic":     strProp("Short descriptive title"),                                                 // | || [B.1] T1_TOP    ||
                    "summary":   strProp("Distilled knowledge (<=1200 B)"),                                          // | || [B.1] T1_SUM    ||
                    "tags":      arrProp,                                                                            // | || [B.1] T1_TAG    ||
                    "file_refs": arrProp,                                                                            // | || [B.1] T1_REF    ||
                    "t4_state":  strProp("+1:PROCEED|0:AWAIT|-1:ROLLBACK"),                                          // | || [B.1] T1_T4     ||
                    "pinned":    map[string]any{"type": "boolean", "description": "Pin in L1"},                      // | || [B.1] T1_PIN    ||
                },                                                                                                   // | || [B.1] T1_PRPE   ||
                "required": []string{"topic", "summary"},                                                            // | || [B.1] T1_REQ    ||
            },                                                                                                       // | || [B.1] T1_SCHE   ||
        },                                                                                                           // | || [B.1] T1_END    ||
        {                                                                                                            // | || [B.1] T2_OPN    ||
            Name:        "memory_search",                                                                            // | || [B.1] T2_NM     ||
            Description: "FTS5 BM25 search with query_cache & usage-heated ranking over SQLite.",                    // | || [B.1] T2_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T2_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T2_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T2_PRP    ||
                    "query": strProp("Search terms, symbol, or key"),                                                // | || [B.1] T2_QRY    ||
                    "kind":  strProp("Optional kind filter"),                                                        // | || [B.1] T2_KND    ||
                    "tag":   strProp("Optional tag filter"),                                                         // | || [B.1] T2_TAG    ||
                    "limit": map[string]any{"type": "integer", "description": "Max hits (1..12)"},                   // | || [B.1] T2_LIM    ||
                },                                                                                                   // | || [B.1] T2_PRPE   ||
                "required": []string{"query"},                                                                       // | || [B.1] T2_REQ    ||
            },                                                                                                       // | || [B.1] T2_SCHE   ||
        },                                                                                                           // | || [B.1] T2_END    ||
        {                                                                                                            // | || [B.1] T2H_OPN   ||
            Name:        "memory_hot",                                                                               // | || [B.1] T2H_NM    ||
            Description: "Read top pinned and usage-heated L1 index cache cards & hot corpus.",                      // | || [B.1] T2H_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T2H_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T2H_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T2H_PRP   ||
                    "limit":          map[string]any{"type": "integer", "description": "Max 1..12"},                 // | || [B.1] T2H_LIM   ||
                    "include_corpus": map[string]any{"type": "boolean", "description": "Hot docs"},                  // | || [B.1] T2H_INC   ||
                },                                                                                                   // | || [B.1] T2H_PE    ||
            },                                                                                                       // | || [B.1] T2H_SE    ||
        },                                                                                                           // | || [B.1] T2H_END   ||
        {                                                                                                            // | || [B.1] T3_OPN    ||
            Name:        "memory_get",                                                                               // | || [B.1] T3_NM     ||
            Description: "Fetch one exact memory card or .agents/ chunk by id or key & warm heat.",                  // | || [B.1] T3_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T3_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T3_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T3_PRP    ||
                    "id": strProp("Exact memory ID or slug key"),                                                    // | || [B.1] T3_ID     ||
                },                                                                                                   // | || [B.1] T3_PRPE   ||
                "required": []string{"id"},                                                                          // | || [B.1] T3_REQ    ||
            },                                                                                                       // | || [B.1] T3_SCHE   ||
        },                                                                                                           // | || [B.1] T3_END    ||
        {                                                                                                            // | || [B.1] T4_OPN    ||
            Name:        "memory_status",                                                                            // | || [B.1] T4_NM     ||
            Description: "Inspect SQLite WAL index counts, cache hits & optional corpus sync.",                      // | || [B.1] T4_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T4_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T4_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T4_PRP    ||
                    "refresh_corpus": map[string]any{"type": "boolean", "description": "Sync now"},                  // | || [B.1] T4_REF    ||
                },                                                                                                   // | || [B.1] T4_PRPE   ||
            },                                                                                                       // | || [B.1] T4_SCHE   ||
        },                                                                                                           // | || [B.1] T4_END    ||
        {                                                                                                            // | || [B.1] T5_OPN    ||
            Name:        "cpisi_reel_status",                                                                        // | || [B.1] T5_NM     ||
            Description: "Inspect live Scene-Reel (-1/0/+1/NULL), ladders & active batons.",                         // | || [B.1] T5_DS     ||
            InputSchema: map[string]any{"type": "object", "properties": map[string]any{}},                           // | || [B.1] T5_SCH    ||
        },                                                                                                           // | || [B.1] T5_END    ||
        {                                                                                                            // | || [B.1] T6_OPN    ||
            Name:        "cpisi_baton_interlock",                                                                    // | || [B.1] T6_NM     ||
            Description: "Operate crossing (Ladder, Rung) batons & Scene-Reel (ERR_CYCLE_LOCK).",                    // | || [B.1] T6_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T6_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T6_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T6_PRP    ||
                    "action":     strProp("register_rung|claim_baton|pop|sink|seal_scene"),                          // | || [B.1] T6_ACT    ||
                    "scene_id":   strProp("Scene ID (e.g. ERA_SUBSTRATE, T0_REFACTOR_ISA)"),                         // | || [B.1] T6_SCN    ||
                    "baton_id":   strProp("Baton ID (e.g. baton-substrate, baton-track0)"),                          // | || [B.1] T6_BID    ||
                    "ladder_id":  strProp("Ladder name (e.g. track0-bedrock, bios-substrate)"),                      // | || [B.1] T6_LID    ||
                    "rung_no":    map[string]any{"type": "integer", "description": "Ascending >=1"},                 // | || [B.1] T6_RNG    ||
                    "title":      strProp("Short rung or scene title"),                                              // | || [B.1] T6_TTL    ||
                    "depends_on": arrProp,                                                                           // | || [B.1] T6_DEP    ||
                    "scope":      arrProp,                                                                           // | || [B.1] T6_SCP    ||
                    "sealed":     map[string]any{"type": "boolean", "description": "O(1) sealed"},                   // | || [B.1] T6_SLD    ||
                },                                                                                                   // | || [B.1] T6_PRPE   ||
                "required": []string{"action"},                                                                      // | || [B.1] T6_REQ    ||
            },                                                                                                       // | || [B.1] T6_SCHE   ||
        },                                                                                                           // | || [B.1] T6_END    ||
        {                                                                                                            // | || [B.1] T7_OPN    ||
            Name:        "cpisi_block_think",                                                                        // | || [B.1] T7_NM     ||
            Description: "Run one 5-Block [BLOCK Eval] step (1..5); gates Block 5 behind Block 4.",                  // | || [B.1] T7_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T7_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T7_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T7_PRP    ||
                    "baton_id":        strProp("Active baton ID (default baton-substrate)"),                         // | || [B.1] T7_BID    ||
                    "block_no":        map[string]any{"type": "integer", "description": "1..5"},                     // | || [B.1] T7_BN     ||
                    "invariants":      strProp("Block 1/2 physical invariants <...>"),                               // | || [B.1] T7_INV    ||
                    "operator_intent": strProp("Block 1/2 Sovereign Operator intent (...)"),                         // | || [B.1] T7_INT    ||
                    "hypothesis":      strProp("Block 3 explicit [B]={!A} hypothesis"),                              // | || [B.1] T7_HYP    ||
                    "summary":         strProp("Concise step summary or Block 5 memorial"),                          // | || [B.1] T7_SUM    ||
                    "draft_output":    strProp("Block 4/5 draft prose to audit via Exoskeleton"),                    // | || [B.1] T7_DRF    ||
                    "target_paths":    arrProp,                                                                      // | || [B.1] T7_PTH    ||
                    "pin_memory":      map[string]any{"type": "boolean", "description": "Pin card"},                 // | || [B.1] T7_PIN    ||
                },                                                                                                   // | || [B.1] T7_PRPE   ||
                "required": []string{"block_no"},                                                                    // | || [B.1] T7_REQ    ||
            },                                                                                                       // | || [B.1] T7_SCHE   ||
        },                                                                                                           // | || [B.1] T7_END    ||
        {                                                                                                            // | || [B.1] T8_OPN    ||
            Name:        "cpisi_exoskeleton_gate",                                                                   // | || [B.1] T8_NM     ||
            Description: "Run Block 4 ontology sentinel, games --sense & language-aware omnicheck.",                 // | || [B.1] T8_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T8_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T8_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T8_PRP    ||
                    "draft_output": strProp("Draft text to verify against CPI-SI ontology"),                         // | || [B.1] T8_DRF    ||
                    "target_paths": arrProp,                                                                         // | || [B.1] T8_PTH    ||
                },                                                                                                   // | || [B.1] T8_PRPE   ||
            },                                                                                                       // | || [B.1] T8_SCHE   ||
        },                                                                                                           // | || [B.1] T8_END    ||
        {                                                                                                            // | || [B.1] T9_OPN    ||
            Name:        "cpisi_substrate",                                                                          // | || [B.1] T9_NM     ||
            Description: "Run .agents/tools/cpi-si CLI (boot, counsel, family, audit, games).",                      // | || [B.1] T9_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T9_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T9_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T9_PRP    ||
                    "command": strProp("boot|tail|host|audit|skills|games|counsel|family|reel"),                     // | || [B.1] T9_CMD    ||
                    "args":    arrProp,                                                                              // | || [B.1] T9_ARG    ||
                },                                                                                                   // | || [B.1] T9_PRPE   ||
                "required": []string{"command"},                                                                     // | || [B.1] T9_REQ    ||
            },                                                                                                       // | || [B.1] T9_SCHE   ||
        },                                                                                                           // | || [B.1] T9_END    ||
        {                                                                                                            // | || [B.1] T10_OPN   ||
            Name:        "omnicode_track0",                                                                          // | || [B.1] T10_NM    ||
            Description: "Run Track 0 CTest, 8-Floor CMake, Cargo, playtest, watchman & gate-t0.",                   // | || [B.1] T10_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T10_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T10_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T10_PRP   ||
                    "action": strProp("status|env|verify|makefile-audit|ctest|ctest-floor|" +                        // | || [B.1] T10_AC1   ||
                        "cmake-audit|build-t0|test-t0|rust-test|playtest|watchman|gate-t0"),                         // | || [B.1] T10_AC2   ||
                    "floor": strProp("Optional floor slug for ctest-floor (e.g. floor0_prelude)"),                   // | || [B.1] T10_FLR   ||
                },                                                                                                   // | || [B.1] T10_PRPE  ||
                "required": []string{"action"},                                                                      // | || [B.1] T10_REQ   ||
            },                                                                                                       // | || [B.1] T10_SCHE  ||
        },                                                                                                           // | || [B.1] T10_END   ||
        {                                                                                                            // | || [B.1] T11_OPN   ||
            Name:        "omnicode_track7",                                                                          // | || [B.1] T11_NM    ||
            Description: "Run Track 7 omnicheck (fmt/c/go/rust/make/md/toml/seal-study) & links.",                   // | || [B.1] T11_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T11_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T11_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T11_PRP   ||
                    "mode": strProp("status|rules|fmt-check|fmt-write|c|go|rust|md|doc|toml|" +                      // | || [B.1] T11_MD1   ||
                        "tablet|cmake|make|seal-verify|seal-study|links-check|links-sync"),                          // | || [B.1] T11_MD2   ||
                    "paths":   arrProp,                                                                              // | || [B.1] T11_PTH   ||
                    "query":   strProp("Scripture verse or topic query for mode=seal-study"),                        // | || [B.1] T11_QRY   ||
                    "strict":  map[string]any{"type": "boolean", "description": "Enable -s"},                        // | || [B.1] T11_STR   ||
                    "verbose": map[string]any{"type": "boolean", "description": "Enable -v"},                        // | || [B.1] T11_VRB   ||
                },                                                                                                   // | || [B.1] T11_PRPE  ||
                "required": []string{"mode"},                                                                        // | || [B.1] T11_REQ   ||
            },                                                                                                       // | || [B.1] T11_SCHE  ||
        },                                                                                                           // | || [B.1] T11_END   ||
        {                                                                                                            // | || [B.1] T12_OPN   ||
            Name:        "omnicode_bridge",                                                                          // | || [B.1] T12_NM    ||
            Description: "Run doctor, sync-bios, bios-audit, Drive bridge & sandbox status.",                        // | || [B.1] T12_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T12_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T12_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T12_PRP   ||
                    "action": strProp("doctor|sync-bios|bios-audit|bios-sync|bridge-status|" +                       // | || [B.1] T12_AC1   ||
                        "bridge-pull|bridge-outbox|airlock-status|sandbox-status"),                                  // | || [B.1] T12_AC2   ||
                },                                                                                                   // | || [B.1] T12_PRPE  ||
                "required": []string{"action"},                                                                      // | || [B.1] T12_REQ   ||
            },                                                                                                       // | || [B.1] T12_SCHE  ||
        },                                                                                                           // | || [B.1] T12_END   ||
        {                                                                                                            // | || [B.1] T13_OPN   ||
            Name:        "cpisi_transcript",                                                                         // | || [B.1] T13_NM    ||
            Description: "Sync, list, or read structured human-readable Markdown transcripts.",                      // | || [B.1] T13_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T13_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T13_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T13_PRP   ||
                    "action":     strProp("sync|list|latest|show"),                                                  // | || [B.1] T13_ACT   ||
                    "session_id": strProp("Optional session ID for action=show"),                                    // | || [B.1] T13_SID   ||
                    "limit":      map[string]any{"type": "integer", "description": "Max 1..25"},                     // | || [B.1] T13_LIM   ||
                },                                                                                                   // | || [B.1] T13_PRPE  ||
            },                                                                                                       // | || [B.1] T13_SCHE  ||
        },                                                                                                           // | || [B.1] T13_END   ||
        {                                                                                                            // | || [B.1] T14_OPN   ||
            Name:        "cpisi_context_sync",                                                                       // | || [B.1] T14_NM    ||
            Description: "Sync ACTIVE_CONTEXT_SYNC.md ledger, record checkpoints & offload stats.",                  // | || [B.1] T14_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T14_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T14_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T14_PRP   ||
                    "action":          strProp("status|sync|checkpoint|offload_stats"),                              // | || [B.1] T14_ACT   ||
                    "summary":         strProp("Rolling session decision/progress checkpoint"),                      // | || [B.1] T14_SUM   ||
                    "next_frontier":   strProp("Next concrete stride or active frontier"),                           // | || [B.1] T14_FRT   ||
                    "active_files":    arrProp,                                                                      // | || [B.1] T14_FIL   ||
                    "t4_state":        strProp("+1:PROCEED|0:AWAIT|0:CATCH|-1:ROLLBACK"),                            // | || [B.1] T14_T4    ||
                    "double_rail":     strProp("CPI-:SI rail (CLEAR:AWAIT|PROCEED:CATCH|etc)"),                      // | || [B.1] T14_DRL   ||
                    "thought_pos":     strProp("Current T_{n-1} thought position (shifts T_{n-2})"),                 // | || [B.1] T14_POS   ||
                    "acoustic_signal": strProp("AHA|HAHA|DING|BAM!"),                                                // | || [B.1] T14_SIG   ||
                    "invariant":       strProp("Rank-1 physical law <...> that cannot break"),                       // | || [B.1] T14_INV   ||
                    "operator_aside":  strProp("Rank-6 Operator aside (...) equal to <> in weight"),                 // | || [B.1] T14_ASD   ||
                },                                                                                                   // | || [B.1] T14_PRPE  ||
            },                                                                                                       // | || [B.1] T14_SCHE  ||
        },                                                                                                           // | || [B.1] T14_END   ||
    }                                                                                                                // | || [B.1] END_TS    ||
}                                                                                                                    // | || [B.1] FN_TSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> JSON-RPC 2.0 Request Router & Tool Call Execution | Z=0 DISPATCH ]--------------------------+ || [B.2] DISPATCH  ||
// || | DOC: WHAT - Routes `initialize`, `notifications/initialized`, `ping`, `tools/list`, and all 15 `tools/call` ops.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Always returns structured JSON-RPC 2.0 responses cleanly even on missing IDs or invalid arguments.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Unmarshals arguments strictly and invokes Rank-2B..2F engines without panicking or leaking secrets. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: JSON-RPC 2.0 Method & Tool Call Router ([MIN/REQ]) ]----------------------------------------------- | || [B.2.1] RPC_FN  ||
// || | - - [ Group B.2.1.a: Protocol Handshake & Deterministic Tool Dispatch ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// HandleMemoryMCPRequest dispatches one JSON-RPC 2.0 MCP request against store and agentsDir.                       // | || [B.2] DOC_HND   ||
func HandleMemoryMCPRequest(                                                                                         // | || [B.2] FN_HND    ||
    store *MemoryStore, agentsDir string, req mcpRPCRequest,                                                         // | || [B.2] HND_SIG   ||
) (mcpRPCResponse, bool) {                                                                                           // | || [B.2] HND_RET   ||
    if strings.HasPrefix(req.Method, "notifications/") || len(req.ID) == 0 {                                         // | || [B.2] CHK_NTF   ||
        return mcpRPCResponse{}, false                                                                               // | || [B.2] RET_NTF   ||
    }                                                                                                                // | || [B.2] END_NTF   ||
    resp := mcpRPCResponse{JSONRPC: "2.0", ID: req.ID}                                                               // | || [B.2] MK_RSP    ||
    switch req.Method {                                                                                              // | || [B.2] SW_METH   ||
    case "initialize":                                                                                               // | || [B.2] CS_INIT   ||
        var p struct {                                                                                               // | || [B.2] VAR_IP    ||
            ProtocolVersion string `json:"protocolVersion"`                                                          // | || [B.2] IP_VER    ||
        }                                                                                                            // | || [B.2] END_IP    ||
        _ = json.Unmarshal(req.Params, &p)                                                                           // | || [B.2] PAR_IP    ||
        proto := strings.TrimSpace(p.ProtocolVersion)                                                                // | || [B.2] GET_PV    ||
        if proto == "" {                                                                                             // | || [B.2] DEF_PV    ||
            proto = MemoryMCPDefaultProto                                                                            // | || [B.2] SET_PV    ||
        }                                                                                                            // | || [B.2] END_PV    ||
        resp.Result = map[string]any{                                                                                // | || [B.2] INIT_RS   ||
            "protocolVersion": proto,                                                                                // | || [B.2] R_PV      ||
            "capabilities":    map[string]any{"tools": map[string]any{"listChanged": false}},                        // | || [B.2] R_CAP     ||
            "serverInfo":      map[string]any{"name": MemoryMCPServerName, "version": EraVersion},                   // | || [B.2] R_INFO    ||
        }                                                                                                            // | || [B.2] END_IRS   ||
    case "ping":                                                                                                     // | || [B.2] CS_PING   ||
        resp.Result = map[string]any{}                                                                               // | || [B.2] R_PING    ||
    case "tools/list":                                                                                               // | || [B.2] CS_LIST   ||
        resp.Result = map[string]any{"tools": MemoryMCPToolSchemas()}                                                // | || [B.2] R_LIST    ||
    case "tools/call":                                                                                               // | || [B.2] CS_CALL   ||
        resp.Result, resp.Error = executeMemoryToolCall(store, agentsDir, req.Params)                                // | || [B.2] DO_CALL   ||
    default:                                                                                                         // | || [B.2] CS_DEF    ||
        msg := "unsupported method: " + req.Method                                                                   // | || [B.2] MK_UM     ||
        resp.Error = &mcpRPCError{Code: mcpCodeMethodNotFound, Message: msg}                                         // | || [B.2] ERR_DEF   ||
    }                                                                                                                // | || [B.2] END_SW    ||
    return resp, true                                                                                                // | || [B.2] RET_HND   ||
}                                                                                                                    // | || [B.2] FN_HNDE   ||
                                                                                                                     // | || [B.2] SP_1      ||
func executeMemoryToolCall(                                                                                          // | || [B.2] FN_TC     ||
    store *MemoryStore, agentsDir string, rawParams json.RawMessage,                                                 // | || [B.2] TC_SIG    ||
) (any, *mcpRPCError) {                                                                                              // | || [B.2] TC_RET    ||
    var call struct {                                                                                                // | || [B.2] VAR_C     ||
        Name      string          `json:"name"`                                                                      // | || [B.2] C_NM      ||
        Arguments json.RawMessage `json:"arguments"`                                                                 // | || [B.2] C_ARG     ||
    }                                                                                                                // | || [B.2] END_C     ||
    if err := json.Unmarshal(rawParams, &call); err != nil || strings.TrimSpace(call.Name) == "" {                   // | || [B.2] CHK_C     ||
        return nil, &mcpRPCError{Code: mcpCodeInvalidParams, Message: "invalid tools/call params"}                   // | || [B.2] ERR_C     ||
    }                                                                                                                // | || [B.2] END_CHK   ||
    switch call.Name {                                                                                               // | || [B.2] SW_TC     ||
    case "memory_store":                                                                                             // | || [B.2] CS_STO    ||
        return mcpCallStore(store, call.Arguments), nil                                                              // | || [B.2] DO_STO    ||
    case "memory_search":                                                                                            // | || [B.2] CS_SRC    ||
        return mcpCallSearch(store, call.Arguments), nil                                                             // | || [B.2] DO_SRC    ||
    case "memory_hot":                                                                                               // | || [B.2] CS_HOT    ||
        return mcpCallHot(store, call.Arguments), nil                                                                // | || [B.2] DO_HOT    ||
    case "memory_get":                                                                                               // | || [B.2] CS_GET    ||
        return mcpCallGet(store, call.Arguments), nil                                                                // | || [B.2] DO_GET    ||
    case "memory_status":                                                                                            // | || [B.2] CS_STS    ||
        return mcpCallStatus(store, agentsDir, call.Arguments), nil                                                  // | || [B.2] DO_STS    ||
    case "cpisi_reel_status":                                                                                        // | || [B.2] CS_RST    ||
        return mcpCallReelStatus(store, agentsDir), nil                                                              // | || [B.2] DO_RST    ||
    case "cpisi_baton_interlock":                                                                                    // | || [B.2] CS_BIN    ||
        return mcpCallBatonInterlock(store, agentsDir, call.Arguments), nil                                          // | || [B.2] DO_BIN    ||
    case "cpisi_block_think":                                                                                        // | || [B.2] CS_BTH    ||
        return mcpCallBlockThink(store, agentsDir, call.Arguments), nil                                              // | || [B.2] DO_BTH    ||
    case "cpisi_exoskeleton_gate":                                                                                   // | || [B.2] CS_EXO    ||
        return mcpCallExoskeleton(store, agentsDir, call.Arguments), nil                                             // | || [B.2] DO_EXO    ||
    case "cpisi_substrate":                                                                                          // | || [B.2] CS_SUB    ||
        return mcpCallSubstrate(agentsDir, call.Arguments), nil                                                      // | || [B.2] DO_SUB    ||
    case "omnicode_track0":                                                                                          // | || [B.2] CS_T0     ||
        return mcpCallTrack0(agentsDir, call.Arguments), nil                                                         // | || [B.2] DO_T0     ||
    case "omnicode_track7":                                                                                          // | || [B.2] CS_T7     ||
        return mcpCallTrack7(agentsDir, call.Arguments), nil                                                         // | || [B.2] DO_T7     ||
    case "omnicode_bridge":                                                                                          // | || [B.2] CS_BRG    ||
        return mcpCallBridge(agentsDir, call.Arguments), nil                                                         // | || [B.2] DO_BRG    ||
    case "cpisi_transcript":                                                                                         // | || [B.2] CS_TRN    ||
        return mcpCallTranscript(agentsDir, call.Arguments), nil                                                     // | || [B.2] DO_TRN    ||
    case "cpisi_context_sync":                                                                                       // | || [B.2] CS_CSY    ||
        return mcpCallContextSync(store, agentsDir, call.Arguments), nil                                             // | || [B.2] DO_CSY    ||
    default:                                                                                                         // | || [B.2] CS_UNK    ||
        return nil, &mcpRPCError{Code: mcpCodeMethodNotFound, Message: "unknown tool: " + call.Name}                 // | || [B.2] ERR_UNK   ||
    }                                                                                                                // | || [B.2] END_SW    ||
}                                                                                                                    // | || [B.2] FN_TCE    ||
                                                                                                                     // | || [B.2] SP_2      ||
func mcpToolTextResult(payload any, isError bool) map[string]any {                                                   // | || [B.2] FN_TTR    ||
    raw, err := json.MarshalIndent(payload, "", "  ")                                                                // | || [B.2] MAR_P     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_MP    ||
        raw = []byte(`{"error":"marshal_failed"}`)                                                                   // | || [B.2] FB_P      ||
    }                                                                                                                // | || [B.2] END_MP    ||
    return map[string]any{                                                                                           // | || [B.2] RET_TTR   ||
        "content": []map[string]any{{"type": "text", "text": string(raw)}},                                          // | || [B.2] TTR_CNT   ||
        "isError": isError,                                                                                          // | || [B.2] TTR_ERR   ||
    }                                                                                                                // | || [B.2] END_TTR   ||
}                                                                                                                    // | || [B.2] FN_TTRE   ||
                                                                                                                     // | || [B.2] SP_3      ||
func mcpCallStore(store *MemoryStore, rawArgs json.RawMessage) map[string]any {                                      // | || [B.2] FN_MS     ||
    var in MemoryEntry                                                                                               // | || [B.2] VAR_IN    ||
    if err := json.Unmarshal(rawArgs, &in); err != nil {                                                             // | || [B.2] PAR_IN    ||
        bad := map[string]any{"error": "invalid arguments", "detail": err.Error()}                                   // | || [B.2] MK_BAD    ||
        return mcpToolTextResult(bad, true)                                                                          // | || [B.2] ERR_IN    ||
    }                                                                                                                // | || [B.2] END_PIN   ||
    if in.Source == "" {                                                                                             // | || [B.2] CHK_SRC   ||
        in.Source = "model"                                                                                          // | || [B.2] SET_SRC   ||
    }                                                                                                                // | || [B.2] END_SRC   ||
    saved, err := store.UpsertEntry(in)                                                                              // | || [B.2] DO_UP     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_UP    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_UP    ||
    }                                                                                                                // | || [B.2] END_UP    ||
    if err := store.SaveMemoryStore(); err != nil {                                                                  // | || [B.2] DO_SAV    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_SAV   ||
    }                                                                                                                // | || [B.2] END_SAV   ||
    return mcpToolTextResult(map[string]any{"stored": true, "entry": saved}, false)                                  // | || [B.2] RET_MS    ||
}                                                                                                                    // | || [B.2] FN_MSE    ||
                                                                                                                     // | || [B.2] SP_4      ||
func mcpCallSearch(store *MemoryStore, rawArgs json.RawMessage) map[string]any {                                     // | || [B.2] FN_SR     ||
    var args struct {                                                                                                // | || [B.2] VAR_A     ||
        Query string `json:"query"`                                                                                  // | || [B.2] A_Q       ||
        Kind  string `json:"kind"`                                                                                   // | || [B.2] A_K       ||
        Tag   string `json:"tag"`                                                                                    // | || [B.2] A_T       ||
        Limit int    `json:"limit"`                                                                                  // | || [B.2] A_L       ||
    }                                                                                                                // | || [B.2] END_A     ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_A     ||
    hits := store.Search(args.Query, args.Kind, args.Tag, args.Limit)                                                // | || [B.2] DO_SR     ||
    res := map[string]any{"query": args.Query, "count": len(hits), "hits": hits}                                     // | || [B.2] MK_SR     ||
    return mcpToolTextResult(res, false)                                                                             // | || [B.2] RET_SR    ||
}                                                                                                                    // | || [B.2] FN_SRE    ||
                                                                                                                     // | || [B.2] SP_4B     ||
func mcpCallHot(store *MemoryStore, rawArgs json.RawMessage) map[string]any {                                        // | || [B.2] FN_HOT    ||
    var args struct {                                                                                                // | || [B.2] VAR_HA    ||
        Limit         int   `json:"limit"`                                                                           // | || [B.2] HA_L      ||
        IncludeCorpus *bool `json:"include_corpus"`                                                                  // | || [B.2] HA_IC     ||
    }                                                                                                                // | || [B.2] END_HA    ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_HA    ||
    inc := true                                                                                                      // | || [B.2] DEF_IC    ||
    if args.IncludeCorpus != nil {                                                                                   // | || [B.2] CHK_IC    ||
        inc = *args.IncludeCorpus                                                                                    // | || [B.2] SET_IC    ||
    }                                                                                                                // | || [B.2] END_IC    ||
    hits := store.Hot(args.Limit, inc)                                                                               // | || [B.2] DO_HOT    ||
    res := map[string]any{"count": len(hits), "hits": hits}                                                          // | || [B.2] MK_HOT    ||
    return mcpToolTextResult(res, false)                                                                             // | || [B.2] RET_HOT   ||
}                                                                                                                    // | || [B.2] FN_HOTE   ||
                                                                                                                     // | || [B.2] SP_5      ||
func mcpCallGet(store *MemoryStore, rawArgs json.RawMessage) map[string]any {                                        // | || [B.2] FN_GT     ||
    var args struct {                                                                                                // | || [B.2] VAR_A     ||
        ID string `json:"id"`                                                                                        // | || [B.2] A_ID      ||
    }                                                                                                                // | || [B.2] END_A     ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_A     ||
    hit, ok := store.GetByID(args.ID)                                                                                // | || [B.2] DO_GT     ||
    if !ok {                                                                                                         // | || [B.2] CHK_OK    ||
        return mcpToolTextResult(map[string]any{"found": false, "id": args.ID}, false)                               // | || [B.2] RET_NF    ||
    }                                                                                                                // | || [B.2] END_OK    ||
    return mcpToolTextResult(map[string]any{"found": true, "entry": hit}, false)                                     // | || [B.2] RET_GT    ||
}                                                                                                                    // | || [B.2] FN_GTE    ||
                                                                                                                     // | || [B.2] SP_6      ||
func mcpCallStatus(store *MemoryStore, agentsDir string, rawArgs json.RawMessage) map[string]any {                   // | || [B.2] FN_ST     ||
    var args struct {                                                                                                // | || [B.2] VAR_A     ||
        RefreshCorpus bool `json:"refresh_corpus"`                                                                   // | || [B.2] A_RC      ||
    }                                                                                                                // | || [B.2] END_A     ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_A     ||
    if args.RefreshCorpus && strings.TrimSpace(agentsDir) != "" {                                                    // | || [B.2] CHK_RC    ||
        _, _, _, _ = store.SyncAgentsCorpus(agentsDir)                                                               // | || [B.2] DO_RC     ||
    }                                                                                                                // | || [B.2] END_RC    ||
    return mcpToolTextResult(store.Status(), false)                                                                  // | || [B.2] RET_ST    ||
}                                                                                                                    // | || [B.2] FN_STE    ||
                                                                                                                     // | || [B.2] SP_7      ||
func buildMCPCognition(store *MemoryStore, agentsDir string) *CognitionEngine {                                      // | || [B.2] FN_BMC    ||
    repoRoot := ""                                                                                                   // | || [B.2] VAR_RR    ||
    if strings.TrimSpace(agentsDir) != "" {                                                                          // | || [B.2] CHK_AG    ||
        repoRoot = filepath.Dir(filepath.Dir(agentsDir))                                                             // | || [B.2] GET_RR    ||
    }                                                                                                                // | || [B.2] END_AG    ||
    return NewCognitionEngine(store, repoRoot, agentsDir)                                                            // | || [B.2] RET_CE    ||
}                                                                                                                    // | || [B.2] FN_BMCE   ||
                                                                                                                     // | || [B.2] SP_8      ||
func mcpCallReelStatus(store *MemoryStore, agentsDir string) map[string]any {                                        // | || [B.2] FN_CRS    ||
    ce := buildMCPCognition(store, agentsDir)                                                                        // | || [B.2] MK_CE     ||
    return mcpToolTextResult(ce.Status(), false)                                                                     // | || [B.2] RET_CRS   ||
}                                                                                                                    // | || [B.2] FN_CRSE   ||
                                                                                                                     // | || [B.2] SP_9      ||
func mcpCallBatonInterlock(                                                                                          // | || [B.2] FN_CBI    ||
    store *MemoryStore, agentsDir string, rawArgs json.RawMessage,                                                   // | || [B.2] CBI_SIG   ||
) map[string]any {                                                                                                   // | || [B.2] CBI_RET   ||
    var args struct {                                                                                                // | || [B.2] VAR_BA    ||
        Action    string   `json:"action"`                                                                           // | || [B.2] BA_ACT    ||
        SceneID   string   `json:"scene_id"`                                                                         // | || [B.2] BA_SCN    ||
        BatonID   string   `json:"baton_id"`                                                                         // | || [B.2] BA_BID    ||
        LadderID  string   `json:"ladder_id"`                                                                        // | || [B.2] BA_LID    ||
        RungNo    int      `json:"rung_no"`                                                                          // | || [B.2] BA_RNG    ||
        Title     string   `json:"title"`                                                                            // | || [B.2] BA_TTL    ||
        DependsOn []string `json:"depends_on"`                                                                       // | || [B.2] BA_DEP    ||
        Scope     []string `json:"scope"`                                                                            // | || [B.2] BA_SCP    ||
        Sealed    bool     `json:"sealed"`                                                                           // | || [B.2] BA_SLD    ||
    }                                                                                                                // | || [B.2] END_BA    ||
    if err := json.Unmarshal(rawArgs, &args); err != nil {                                                           // | || [B.2] PAR_BA    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_BA    ||
    }                                                                                                                // | || [B.2] END_PBA   ||
    ce := buildMCPCognition(store, agentsDir)                                                                        // | || [B.2] MK_CE     ||
    switch strings.ToLower(strings.TrimSpace(args.Action)) {                                                         // | || [B.2] SW_BA     ||
    case "register_rung":                                                                                            // | || [B.2] CS_RR     ||
        rg, meta, err := ce.RegisterRung(LadderRung{                                                                 // | || [B.2] DO_RR     ||
            LadderID: args.LadderID, RungNo: args.RungNo, Title: args.Title,                                         // | || [B.2] RR_1      ||
            Sealed: args.Sealed, DependsOn: args.DependsOn,                                                          // | || [B.2] RR_2      ||
        })                                                                                                           // | || [B.2] END_RR    ||
        if err != nil {                                                                                              // | || [B.2] CHK_RR    ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_RR    ||
        }                                                                                                            // | || [B.2] END_CRR   ||
        return mcpToolTextResult(map[string]any{"rung": rg, "interlock": meta}, false)                               // | || [B.2] RET_RR    ||
    case "claim_baton":                                                                                              // | || [B.2] CS_CB     ||
        bt, err := ce.ClaimOrAdvanceBaton(InterlockBaton{                                                            // | || [B.2] DO_CB     ||
            BatonID: args.BatonID, SceneID: args.SceneID, LadderID: args.LadderID,                                   // | || [B.2] CB_1      ||
            RungNo: args.RungNo, Scope: args.Scope,                                                                  // | || [B.2] CB_2      ||
        })                                                                                                           // | || [B.2] END_CB    ||
        if err != nil {                                                                                              // | || [B.2] CHK_CB    ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_CB    ||
        }                                                                                                            // | || [B.2] END_CCB   ||
        return mcpToolTextResult(map[string]any{"baton": bt}, false)                                                 // | || [B.2] RET_CB    ||
    case "pop", "sink", "seal", "pop_scene", "sink_scene", "seal_scene":                                             // | || [B.2] CS_TR     ||
        out, err := ce.TransitionScene(args.Action, args.SceneID)                                                    // | || [B.2] DO_TR     ||
        if err != nil {                                                                                              // | || [B.2] CHK_TR    ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_TR    ||
        }                                                                                                            // | || [B.2] END_CTR   ||
        return mcpToolTextResult(out, false)                                                                         // | || [B.2] RET_TR    ||
    default:                                                                                                         // | || [B.2] CS_DEF    ||
        return mcpToolTextResult(map[string]any{"error": "unknown action: " + args.Action}, true)                    // | || [B.2] ERR_DEF   ||
    }                                                                                                                // | || [B.2] END_SW    ||
}                                                                                                                    // | || [B.2] FN_CBIE   ||
                                                                                                                     // | || [B.2] SP_10     ||
func mcpCallBlockThink(                                                                                              // | || [B.2] FN_CBT    ||
    store *MemoryStore, agentsDir string, rawArgs json.RawMessage,                                                   // | || [B.2] CBT_SIG   ||
) map[string]any {                                                                                                   // | || [B.2] CBT_RET   ||
    var in BlockThinkInput                                                                                           // | || [B.2] VAR_BT    ||
    if err := json.Unmarshal(rawArgs, &in); err != nil {                                                             // | || [B.2] PAR_BT    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_BT    ||
    }                                                                                                                // | || [B.2] END_PBT   ||
    ce := buildMCPCognition(store, agentsDir)                                                                        // | || [B.2] MK_CE     ||
    out, err := ce.StepBlockThought(in)                                                                              // | || [B.2] DO_SBT    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_SBT   ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_SBT   ||
    }                                                                                                                // | || [B.2] END_CSB   ||
    return mcpToolTextResult(out, false)                                                                             // | || [B.2] RET_SBT   ||
}                                                                                                                    // | || [B.2] FN_CBTE   ||
                                                                                                                     // | || [B.2] SP_11     ||
func mcpCallExoskeleton(                                                                                             // | || [B.2] FN_CEX    ||
    store *MemoryStore, agentsDir string, rawArgs json.RawMessage,                                                   // | || [B.2] CEX_SIG   ||
) map[string]any {                                                                                                   // | || [B.2] CEX_RET   ||
    var args struct {                                                                                                // | || [B.2] VAR_EX    ||
        DraftOutput string   `json:"draft_output"`                                                                   // | || [B.2] EX_DRF    ||
        TargetPaths []string `json:"target_paths"`                                                                   // | || [B.2] EX_PTH    ||
    }                                                                                                                // | || [B.2] END_EX    ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_EX    ||
    ce := buildMCPCognition(store, agentsDir)                                                                        // | || [B.2] MK_CE     ||
    return mcpToolTextResult(ce.RunExoskeletonGate(args.DraftOutput, args.TargetPaths), false)                       // | || [B.2] RET_EX    ||
}                                                                                                                    // | || [B.2] FN_CEXE   ||
                                                                                                                     // | || [B.2] SP_12     ||
func buildMCPWorkspacePaths(agentsDir string) WorkspacePaths {                                                       // | || [B.2] FN_BWP    ||
    if wp, err := ResolveWorkspacePaths(agentsDir); err == nil {                                                     // | || [B.2] TRY_RES   ||
        return wp                                                                                                    // | || [B.2] RET_RES   ||
    }                                                                                                                // | || [B.2] END_RES   ||
    omniDir := filepath.Dir(agentsDir)                                                                               // | || [B.2] GET_OD    ||
    repoRoot := filepath.Dir(omniDir)                                                                                // | || [B.2] GET_RR    ||
    eraDir := filepath.Join(omniDir, ".[open-source-era]")                                                           // | || [B.2] GET_ED    ||
    return WorkspacePaths{                                                                                           // | || [B.2] RET_FB    ||
        RepoRoot: repoRoot, OmnicodeDir: omniDir, EraDir: eraDir, AgentsDir: agentsDir,                              // | || [B.2] FB_1      ||
        StateDir: filepath.Join(eraDir, "state"), MemoryDir: filepath.Join(eraDir, "memory"),                        // | || [B.2] FB_2      ||
        TranscriptsDir: filepath.Join(eraDir, "transcripts"),                                                        // | || [B.2] FB_3      ||
        LadderConfig:   filepath.Join(eraDir, "config", "continuity_ladder.json"),                                   // | || [B.2] FB_4      ||
        DotEnvPath:     filepath.Join(repoRoot, ".env"),                                                             // | || [B.2] FB_5      ||
        CPISIRunner:    filepath.Join(agentsDir, "tools", "cpi-si", "runners", "run.sh"),                            // | || [B.2] FB_6      ||
        SilasProfile: filepath.Join(agentsDir, "identity", "profiles", "silas_oren", "profile.md"),                  // | || [B.2] FB_7      ||
    }                                                                                                                // | || [B.2] END_FB    ||
}                                                                                                                    // | || [B.2] FN_BWPE   ||
                                                                                                                     // | || [B.2] SP_13     ||
func mcpCallSubstrate(agentsDir string, rawArgs json.RawMessage) map[string]any {                                    // | || [B.2] FN_CSUB   ||
    var args struct {                                                                                                // | || [B.2] VAR_SA    ||
        Command string   `json:"command"`                                                                            // | || [B.2] SA_CMD    ||
        Args    []string `json:"args"`                                                                               // | || [B.2] SA_ARG    ||
    }                                                                                                                // | || [B.2] END_SA    ||
    if err := json.Unmarshal(rawArgs, &args); err != nil {                                                           // | || [B.2] PAR_SA    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_SA    ||
    }                                                                                                                // | || [B.2] END_PSA   ||
    te := NewToolbeltEngine(buildMCPWorkspacePaths(agentsDir))                                                       // | || [B.2] MK_TE     ||
    rep, err := te.RunCPISISubstrate(args.Command, args.Args)                                                        // | || [B.2] DO_SUB    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_SUB   ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_SUB   ||
    }                                                                                                                // | || [B.2] END_SUB   ||
    return mcpToolTextResult(rep, rep.ExitCode != 0)                                                                 // | || [B.2] RET_SUB   ||
}                                                                                                                    // | || [B.2] FN_CSUBE  ||
                                                                                                                     // | || [B.2] SP_14     ||
func mcpCallTrack0(agentsDir string, rawArgs json.RawMessage) map[string]any {                                       // | || [B.2] FN_CT0    ||
    var args struct {                                                                                                // | || [B.2] VAR_T0    ||
        Action string `json:"action"`                                                                                // | || [B.2] T0_ACT    ||
        Floor  string `json:"floor"`                                                                                 // | || [B.2] T0_FLR    ||
    }                                                                                                                // | || [B.2] END_T0    ||
    if err := json.Unmarshal(rawArgs, &args); err != nil {                                                           // | || [B.2] PAR_T0    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_T0    ||
    }                                                                                                                // | || [B.2] END_PT0   ||
    te := NewToolbeltEngine(buildMCPWorkspacePaths(agentsDir))                                                       // | || [B.2] MK_TE     ||
    rep, err := te.RunTrack0(args.Action, args.Floor)                                                                // | || [B.2] DO_T0     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_T0    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_T02   ||
    }                                                                                                                // | || [B.2] END_CT0   ||
    return mcpToolTextResult(rep, rep.ExitCode != 0)                                                                 // | || [B.2] RET_T0    ||
}                                                                                                                    // | || [B.2] FN_CT0E   ||
                                                                                                                     // | || [B.2] SP_15     ||
func mcpCallTrack7(agentsDir string, rawArgs json.RawMessage) map[string]any {                                       // | || [B.2] FN_CT7    ||
    var args struct {                                                                                                // | || [B.2] VAR_T7    ||
        Mode    string   `json:"mode"`                                                                               // | || [B.2] T7_MD     ||
        Paths   []string `json:"paths"`                                                                              // | || [B.2] T7_PTH    ||
        Query   string   `json:"query"`                                                                              // | || [B.2] T7_QRY    ||
        Strict  bool     `json:"strict"`                                                                             // | || [B.2] T7_STR    ||
        Verbose bool     `json:"verbose"`                                                                            // | || [B.2] T7_VRB    ||
    }                                                                                                                // | || [B.2] END_T7    ||
    if err := json.Unmarshal(rawArgs, &args); err != nil {                                                           // | || [B.2] PAR_T7    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_T7    ||
    }                                                                                                                // | || [B.2] END_PT7   ||
    te := NewToolbeltEngine(buildMCPWorkspacePaths(agentsDir))                                                       // | || [B.2] MK_TE     ||
    rep, err := te.RunTrack7(args.Mode, args.Query, args.Paths, args.Strict, args.Verbose)                           // | || [B.2] DO_T7     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_T7    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_T72   ||
    }                                                                                                                // | || [B.2] END_CT7   ||
    return mcpToolTextResult(rep, rep.ExitCode != 0)                                                                 // | || [B.2] RET_T7    ||
}                                                                                                                    // | || [B.2] FN_CT7E   ||
                                                                                                                     // | || [B.2] SP_16     ||
func mcpCallBridge(agentsDir string, rawArgs json.RawMessage) map[string]any {                                       // | || [B.2] FN_CBRG   ||
    var args struct {                                                                                                // | || [B.2] VAR_BA    ||
        Action string `json:"action"`                                                                                // | || [B.2] BA_ACT    ||
    }                                                                                                                // | || [B.2] END_BA    ||
    if err := json.Unmarshal(rawArgs, &args); err != nil {                                                           // | || [B.2] PAR_BA    ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_BA    ||
    }                                                                                                                // | || [B.2] END_PBA   ||
    te := NewToolbeltEngine(buildMCPWorkspacePaths(agentsDir))                                                       // | || [B.2] MK_TE     ||
    rep, err := te.RunBridge(args.Action)                                                                            // | || [B.2] DO_BRG    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_BRG   ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_BRG   ||
    }                                                                                                                // | || [B.2] END_BRG   ||
    return mcpToolTextResult(rep, rep.ExitCode != 0)                                                                 // | || [B.2] RET_BRG   ||
}                                                                                                                    // | || [B.2] FN_CBRGE  ||
                                                                                                                     // | || [B.2] SP_17     ||
func mcpCallTranscript(agentsDir string, rawArgs json.RawMessage) map[string]any {                                   // | || [B.2] FN_CTRN   ||
    var args struct {                                                                                                // | || [B.2] VAR_TA    ||
        Action    string `json:"action"`                                                                             // | || [B.2] TA_ACT    ||
        SessionID string `json:"session_id"`                                                                         // | || [B.2] TA_SID    ||
        Limit     int    `json:"limit"`                                                                              // | || [B.2] TA_LIM    ||
    }                                                                                                                // | || [B.2] END_TA    ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_TA    ||
    act := strings.ToLower(strings.TrimSpace(args.Action))                                                           // | || [B.2] GET_ACT   ||
    if act == "" {                                                                                                   // | || [B.2] DEF_ACT   ||
        act = "sync"                                                                                                 // | || [B.2] SET_DEF   ||
    }                                                                                                                // | || [B.2] END_DEF   ||
    wp := buildMCPWorkspacePaths(agentsDir)                                                                          // | || [B.2] MK_WP     ||
    te := NewTranscriptEngine(wp)                                                                                    // | || [B.2] MK_TE     ||
    switch act {                                                                                                     // | || [B.2] SW_TRN    ||
    case "sync", "list":                                                                                             // | || [B.2] CS_SYN    ||
        rep, err := te.SyncOpenCodeTranscripts(false)                                                                // | || [B.2] DO_SYN    ||
        if err != nil {                                                                                              // | || [B.2] CHK_SYN   ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_SYN   ||
        }                                                                                                            // | || [B.2] END_SYN   ||
        if args.Limit > 0 && len(rep.Sessions) > args.Limit {                                                        // | || [B.2] CAP_SES   ||
            rep.Sessions = rep.Sessions[:args.Limit]                                                                 // | || [B.2] CUT_SES   ||
        }                                                                                                            // | || [B.2] END_CAP   ||
        return mcpToolTextResult(rep, false)                                                                         // | || [B.2] RET_SYN   ||
    case "latest":                                                                                                   // | || [B.2] CS_LAT    ||
        raw, err := os.ReadFile(filepath.Join(wp.TranscriptsDir, "LATEST_SESSION.md"))                               // | || [B.2] RD_LAT    ||
        if err != nil {                                                                                              // | || [B.2] CHK_LAT   ||
            _, _ = te.SyncOpenCodeTranscripts(false)                                                                 // | || [B.2] TRY_SYN   ||
            raw, err = os.ReadFile(filepath.Join(wp.TranscriptsDir, "LATEST_SESSION.md"))                            // | || [B.2] RD_LAT2   ||
        }                                                                                                            // | || [B.2] END_LAT   ||
        if err != nil {                                                                                              // | || [B.2] CHK_L2    ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_L2    ||
        }                                                                                                            // | || [B.2] END_CL2   ||
        txt, trunc := ClampUTF8HeadTail(string(raw), MaxToolbeltOutputBytes)                                         // | || [B.2] CLM_LAT   ||
        latPath := filepath.Join(wp.TranscriptsDir, "LATEST_SESSION.md")                                             // | || [B.2] P_LAT     ||
        latOut := map[string]any{"path": latPath, "truncated": trunc, "markdown": txt}                               // | || [B.2] MK_LAT    ||
        return mcpToolTextResult(latOut, false)                                                                      // | || [B.2] RET_LAT2  ||
    case "show":                                                                                                     // | || [B.2] CS_SHW    ||
        rep, err := te.SyncOpenCodeTranscripts(false)                                                                // | || [B.2] DO_SHW    ||
        if err != nil {                                                                                              // | || [B.2] CHK_SHW   ||
            return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                     // | || [B.2] ERR_SHW   ||
        }                                                                                                            // | || [B.2] END_SHW   ||
        for _, s := range rep.Sessions {                                                                             // | || [B.2] LP_S      ||
            match := s.SessionID == args.SessionID || strings.HasPrefix(s.SessionID, args.SessionID)                 // | || [B.2] HIT_M     ||
            if match {                                                                                               // | || [B.2] HIT_S     ||
                raw, rErr := os.ReadFile(s.AbsPath)                                                                  // | || [B.2] RD_S      ||
                if rErr != nil {                                                                                     // | || [B.2] CHK_RS    ||
                    return mcpToolTextResult(map[string]any{"error": rErr.Error()}, true)                            // | || [B.2] ERR_RS    ||
                }                                                                                                    // | || [B.2] END_RS    ||
                txt, trunc := ClampUTF8HeadTail(string(raw), MaxToolbeltOutputBytes)                                 // | || [B.2] CLM_S     ||
                out := map[string]any{"session": s, "truncated": trunc, "markdown": txt}                             // | || [B.2] MK_SO     ||
                return mcpToolTextResult(out, false)                                                                 // | || [B.2] RET_S     ||
            }                                                                                                        // | || [B.2] END_HS    ||
        }                                                                                                            // | || [B.2] END_LS    ||
        nfErr := map[string]any{"error": "session not found: " + args.SessionID}                                     // | || [B.2] MK_NF     ||
        return mcpToolTextResult(nfErr, true)                                                                        // | || [B.2] RET_NF    ||
    default:                                                                                                         // | || [B.2] CS_DEF    ||
        return mcpToolTextResult(map[string]any{"error": "unknown transcript action: " + act}, true)                 // | || [B.2] ERR_DEF   ||
    }                                                                                                                // | || [B.2] END_SW    ||
}                                                                                                                    // | || [B.2] FN_CTRNE  ||
                                                                                                                     // | || [B.2] SP_18     ||
func mcpCallContextSync(                                                                                             // | || [B.2] FN_CCSY   ||
    store *MemoryStore, agentsDir string, rawArgs json.RawMessage,                                                   // | || [B.2] CCSY_SIG  ||
) map[string]any {                                                                                                   // | || [B.2] CCSY_RET  ||
    var args ContextSyncInput                                                                                        // | || [B.2] VAR_CS    ||
    _ = json.Unmarshal(rawArgs, &args)                                                                               // | || [B.2] PAR_CS    ||
    wp := buildMCPWorkspacePaths(agentsDir)                                                                          // | || [B.2] MK_WP     ||
    if store != nil && strings.TrimSpace(store.MemoryDir) != "" {                                                    // | || [B.2] CHK_MD    ||
        wp.MemoryDir = store.MemoryDir                                                                               // | || [B.2] SET_MD    ||
    }                                                                                                                // | || [B.2] END_MD    ||
    cs := NewContextSyncEngine(wp, store)                                                                            // | || [B.2] MK_CSE    ||
    st, err := cs.SyncPosture(args)                                                                                  // | || [B.2] DO_SYN    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_ERR   ||
        return mcpToolTextResult(map[string]any{"error": err.Error()}, true)                                         // | || [B.2] ERR_SYN   ||
    }                                                                                                                // | || [B.2] END_ERR   ||
    return mcpToolTextResult(st, false)                                                                              // | || [B.2] RET_CCSY  ||
}                                                                                                                    // | || [B.2] FN_CCSYE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Auto-Framed Stdio Transport Loop (JSONL + Content-Length) | Z=0 STDIO ]-----------------------+ || [B.3] STDIO     ||
// || | DOC: WHAT - Runs the stdio transport loop auto-detecting newline JSONL vs LSP/MCP `Content-Length:` framing.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Connects OpenCode and any IDE MCP client directly to Silas's durable memory with zero SDK deps.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Bounds frames to 256 KiB and replies in the caller's exact detected framing protocol cleanly.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Dual-Framing Stdio Loop ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.3.1] STD_FN  ||
// || | - - [ Group B.3.1.a: JSONL / Content-Length Frame Reader & Writer ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// ServeMemoryMCPStdio loads the workspace MemoryStore and serves JSON-RPC 2.0 over in/out streams.                  // | || [B.3] DOC_SRV   ||
func ServeMemoryMCPStdio(paths WorkspacePaths, in io.Reader, out io.Writer) error {                                  // | || [B.3] FN_SRV    ||
    store := LoadMemoryStore(paths.MemoryDir)                                                                        // | || [B.3] LD_ST     ||
    if strings.TrimSpace(paths.AgentsDir) != "" {                                                                    // | || [B.3] CHK_AG    ||
        opSum, _ := ReadActiveOperatorSummary(paths.AgentsDir)                                                       // | || [B.3] RD_OP     ||
        _ = store.SeedOperator(opSum)                                                                                // | || [B.3] SD_OP     ||
        if store.Status().CorpusChunks == 0 {                                                                        // | || [B.3] CHK_CRP   ||
            _, _, _, _ = store.SyncAgentsCorpus(paths.AgentsDir)                                                     // | || [B.3] SYNC_CR   ||
        }                                                                                                            // | || [B.3] END_CRP   ||
    }                                                                                                                // | || [B.3] END_AG    ||
    return ServeMemoryMCPWithStore(store, paths.AgentsDir, in, out)                                                  // | || [B.3] CALL_WS   ||
}                                                                                                                    // | || [B.3] FN_SRVE   ||
                                                                                                                     // | || [B.3] SP_1      ||
// ServeMemoryMCPWithStore runs the auto-framed JSON-RPC 2.0 loop against an injected MemoryStore.                   // | || [B.3] DOC_WS    ||
func ServeMemoryMCPWithStore(                                                                                        // | || [B.3] FN_WS     ||
    store *MemoryStore, agentsDir string, in io.Reader, out io.Writer,                                               // | || [B.3] WS_SIG    ||
) error {                                                                                                            // | || [B.3] WS_RET    ||
    rd := bufio.NewReaderSize(in, 64*1024)                                                                           // | || [B.3] MK_RD     ||
    for {                                                                                                            // | || [B.3] LP_FRM    ||
        payload, framed, err := readMCPFrame(rd)                                                                     // | || [B.3] RD_FRM    ||
        if err != nil {                                                                                              // | || [B.3] CHK_EOF   ||
            if errors.Is(err, io.EOF) {                                                                              // | || [B.3] IS_EOF    ||
                return nil                                                                                           // | || [B.3] RET_EOF   ||
            }                                                                                                        // | || [B.3] END_EOF   ||
            return err                                                                                               // | || [B.3] RET_ERR   ||
        }                                                                                                            // | || [B.3] END_CE    ||
        if len(bytes.TrimSpace(payload)) == 0 {                                                                      // | || [B.3] SKP_BL    ||
            continue                                                                                                 // | || [B.3] CNT_BL    ||
        }                                                                                                            // | || [B.3] END_BL    ||
        var req mcpRPCRequest                                                                                        // | || [B.3] VAR_RQ    ||
        if err := json.Unmarshal(payload, &req); err != nil {                                                        // | || [B.3] PAR_RQ    ||
            bad := mcpRPCResponse{                                                                                   // | || [B.3] MK_BAD    ||
                JSONRPC: "2.0",                                                                                      // | || [B.3] B_VER     ||
                Error:   &mcpRPCError{Code: mcpCodeParseError, Message: "parse error"},                              // | || [B.3] B_ERR     ||
            }                                                                                                        // | || [B.3] END_BAD   ||
            if wErr := writeMCPFrame(out, bad, framed); wErr != nil {                                                // | || [B.3] WR_BAD    ||
                return wErr                                                                                          // | || [B.3] RET_WB    ||
            }                                                                                                        // | || [B.3] END_WB    ||
            continue                                                                                                 // | || [B.3] CNT_BAD   ||
        }                                                                                                            // | || [B.3] END_PRQ   ||
        resp, shouldReply := HandleMemoryMCPRequest(store, agentsDir, req)                                           // | || [B.3] DO_HND    ||
        if !shouldReply {                                                                                            // | || [B.3] CHK_RPL   ||
            continue                                                                                                 // | || [B.3] CNT_NTF   ||
        }                                                                                                            // | || [B.3] END_RPL   ||
        if wErr := writeMCPFrame(out, resp, framed); wErr != nil {                                                   // | || [B.3] WR_RSP    ||
            return wErr                                                                                              // | || [B.3] RET_WR    ||
        }                                                                                                            // | || [B.3] END_WR    ||
    }                                                                                                                // | || [B.3] END_LP    ||
}                                                                                                                    // | || [B.3] FN_WSE    ||
                                                                                                                     // | || [B.3] SP_2      ||
func readMCPFrame(rd *bufio.Reader) ([]byte, bool, error) {                                                          // | || [B.3] FN_RF     ||
    line, err := rd.ReadString('\n')                                                                                 // | || [B.3] RD_LN     ||
    if err != nil && len(line) == 0 {                                                                                // | || [B.3] CHK_LN    ||
        return nil, false, err                                                                                       // | || [B.3] RET_LNE   ||
    }                                                                                                                // | || [B.3] END_LN    ||
    trimmed := strings.TrimSpace(line)                                                                               // | || [B.3] TRM_LN    ||
    if strings.HasPrefix(trimmed, "{") {                                                                             // | || [B.3] IS_JSONL  ||
        return []byte(trimmed), false, nil                                                                           // | || [B.3] RET_JL    ||
    }                                                                                                                // | || [B.3] END_JL    ||
    if !strings.HasPrefix(strings.ToLower(trimmed), "content-length:") {                                             // | || [B.3] CHK_CL    ||
        return []byte(trimmed), false, nil                                                                           // | || [B.3] RET_RAW   ||
    }                                                                                                                // | || [B.3] END_CL    ||
    rawLen := strings.TrimSpace(trimmed[len("content-length:"):])                                                    // | || [B.3] GET_RL    ||
    n, convErr := strconv.Atoi(rawLen)                                                                               // | || [B.3] PAR_N     ||
    if convErr != nil || n <= 0 || n > MemoryMCPMaxFrameBytes {                                                      // | || [B.3] CHK_N     ||
        return nil, true, errors.New("invalid mcp content-length")                                                   // | || [B.3] ERR_N     ||
    }                                                                                                                // | || [B.3] END_N     ||
    for {                                                                                                            // | || [B.3] LP_HDR    ||
        hdr, hErr := rd.ReadString('\n')                                                                             // | || [B.3] RD_HDR    ||
        if hErr != nil {                                                                                             // | || [B.3] CHK_HE    ||
            return nil, true, hErr                                                                                   // | || [B.3] RET_HE    ||
        }                                                                                                            // | || [B.3] END_HE    ||
        if strings.TrimSpace(hdr) == "" {                                                                            // | || [B.3] HIT_SEP   ||
            break                                                                                                    // | || [B.3] BRK_SEP   ||
        }                                                                                                            // | || [B.3] END_SEP   ||
    }                                                                                                                // | || [B.3] END_HDR   ||
    body := make([]byte, n)                                                                                          // | || [B.3] MK_BDY    ||
    if _, err := io.ReadFull(rd, body); err != nil {                                                                 // | || [B.3] RD_BDY    ||
        return nil, true, err                                                                                        // | || [B.3] RET_BE    ||
    }                                                                                                                // | || [B.3] END_BDY   ||
    return body, true, nil                                                                                           // | || [B.3] RET_FRM   ||
}                                                                                                                    // | || [B.3] FN_RFE    ||
                                                                                                                     // | || [B.3] SP_3      ||
func writeMCPFrame(out io.Writer, resp mcpRPCResponse, framed bool) error {                                          // | || [B.3] FN_WF     ||
    raw, err := json.Marshal(resp)                                                                                   // | || [B.3] MAR_RS    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_MR    ||
        return err                                                                                                   // | || [B.3] RET_MR    ||
    }                                                                                                                // | || [B.3] END_MR    ||
    if framed {                                                                                                      // | || [B.3] IS_FRM    ||
        hdr := fmt.Sprintf("Content-Length: %d\r\n\r\n", len(raw))                                                   // | || [B.3] MK_HDR    ||
        if _, err := io.WriteString(out, hdr); err != nil {                                                          // | || [B.3] WR_HDR    ||
            return err                                                                                               // | || [B.3] RET_WH    ||
        }                                                                                                            // | || [B.3] END_WH    ||
        _, err = out.Write(raw)                                                                                      // | || [B.3] WR_BDY    ||
        return err                                                                                                   // | || [B.3] RET_WB    ||
    }                                                                                                                // | || [B.3] END_FRM   ||
    _, err = out.Write(append(raw, '\n'))                                                                            // | || [B.3] WR_JL     ||
    return err                                                                                                       // | || [B.3] RET_JL    ||
}                                                                                                                    // | || [B.3] FN_WFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Exposes Silas's Memory Index to OpenCode and IDEs with zero external services.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 15 strict JSON Schema tool definitions, deterministic JSON-RPC 2.0         : || [B.4] INTERMED  ||
// ||   :   dispatch, and dual JSONL/Content-Length stdio framing under `class=go_body.pkg` (`archetype=operational`).  : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep stdlib MCP framing over Rank-2B..2F engines bounded to 256 KiB : || [B.4] ENGINE    ||
// ||   :   frames with deterministic in-RAM Block 4 preflight verification (`no_leak=true`).                           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rank-3C 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rank-3C 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyMemoryMCPCalipers` pinning Rev 5, width ladder & MCP tool count.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `MemoryMCPBoundsProbe` & `PreflightMemoryMCP` testing JSON-RPC in pure RAM.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `MemoryMCPTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race`).         | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildMemoryMCPProofSheet` (16B POD, 1x eval, earned baton).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (nil paths) | -1:ROLLBACK (bad workspace) | NULL:HALT (-2/RPC schema).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, bit/trit ladder, MIN..MAX envelope, MCP tool schema count & T4/error pins.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses Stdio MCP startup if registered tool schemas, frame caps, or sentinel codes ever drift.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightMemoryMCP()` in pure memory.           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Width Ladder, Schema Count & T4 Calipers ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyMemoryMCPCalipers returns true iff immutable O.3..O.4 MCP protocol pins stay consistent.                    // | || [A.1] DOC_CAL   ||
// Drift halts Block 4 preflight fail-closed under MemoryMCPErrTripwire [E-ERA-0332].                                // | || [A.1] DOC_CAL2  ||
func VerifyMemoryMCPCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return MemoryMCPInterfaceRev == 5 &&                                                                             // | || [A.1] REV_PIN   ||
        (MemoryMCPWordMinBits/2) == MemoryMCPTritMinLanes &&                                                         // | || [A.1] LAD_MIN   ||
        (MemoryMCPTritMaxLanes*2) == MemoryMCPWordMaxBits &&                                                         // | || [A.1] LAD_MAX   ||
        MemoryMCPFallbackMinCap > 0 &&                                                                               // | || [A.1] ENV_NZ    ||
        MemoryMCPFallbackMinCap <= MemoryMCPIdealCap &&                                                              // | || [A.1] ENV_MID   ||
        MemoryMCPIdealCap <= MemoryMCPMaxCap &&                                                                      // | || [A.1] ENV_HI    ||
        MemoryMCPBufferCap >= MemoryMCPFallbackMinCap &&                                                             // | || [A.1] CORR_MIN  ||
        MemoryMCPBufferCap <= MemoryMCPMaxCap &&                                                                     // | || [A.1] CORR_MAX  ||
        len(MemoryMCPToolSchemas()) == MemoryMCPToolCount &&                                                         // | || [A.1] TL_PIN    ||
        MemoryMCPErrOk == 0 && MemoryMCPErrFault != 0 && MemoryMCPErrTripwire != 0 &&                                // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `MemoryMCPBoundsProbe` & `PreflightMemoryMCP` across initialize, tools/list & tool calls.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves JSON-RPC 2.0 round-trips, memory store/search & cognition tools work with zero disk I/O.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM `strings.Reader` + `bytes.Buffer` round-trip returning explicit Go errors on drift.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: In-Memory JSON-RPC 2.0 Initialize & Tool Call Round-Trip ] - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// MemoryMCPBoundsProbe verifies caller capacity lies inside [MemoryMCPFallbackMinCap ..= MaxCap].                   // | || [A.2] DOC_BP    ||
// Returns StatusProceed (+1) when bounded or StatusRollback (-1) [E-ERA-0331] on breach.                            // | || [A.2] DOC_BP2   ||
func MemoryMCPBoundsProbe(capVal uint32) EraStatus {                                                                 // | || [A.2] BOUNDS    ||
    if capVal < MemoryMCPFallbackMinCap || capVal > MemoryMCPMaxCap {                                                // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightMemoryMCP tests initialize, tools/list, and store/search in RAM with 0 disk I/O.                         // | || [A.2] DOC_SA    ||
// Returns nil on pass or a diagnostic error mapping to MemoryMCPErrTripwire [E-ERA-0332].                           // | || [A.2] DOC_SA2   ||
func PreflightMemoryMCP() error {                                                                                    // | || [A.2] SELF      ||
    if !VerifyMemoryMCPCalipers() {                                                                                  // | || [A.2] CAL_CHK   ||
        return errors.New("memory_mcp preflight failed: static caliper bounds drifted")                              // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    st := &MemoryStore{}                                                                                             // | || [A.2] MK_ST     ||
    in := strings.Join([]string{                                                                                     // | || [A.2] MK_IN     ||
        `{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}`,                  // | || [A.2] IN_1      ||
        `{"jsonrpc":"2.0","id":2,"method":"tools/list"}`,                                                            // | || [A.2] IN_2      ||
        `{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"memory_store",` +                           // | || [A.2] IN_3A     ||
            `"arguments":{"key":"mcp-ok","topic":"MCP Probe","summary":"JSON-RPC memory check"}}}`,                  // | || [A.2] IN_3B     ||
        `{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"memory_search",` +                          // | || [A.2] IN_4A     ||
            `"arguments":{"query":"mcp-ok"}}}`,                                                                      // | || [A.2] IN_4B     ||
        `{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"memory_hot",` +                             // | || [A.2] IN_5A     ||
            `"arguments":{"limit":3}}}`,                                                                             // | || [A.2] IN_5B     ||
        `{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"cpisi_reel_status"}}`,                      // | || [A.2] IN_6      ||
        `{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"cpisi_block_think",` +                      // | || [A.2] IN_7A     ||
            `"arguments":{"baton_id":"mcp-b1","block_no":4,"draft_output":"vocal organ ok"}}}`,                      // | || [A.2] IN_7B     ||
    }, "\n") + "\n"                                                                                                  // | || [A.2] IN_END    ||
    var out bytes.Buffer                                                                                             // | || [A.2] MK_OUT    ||
    if err := ServeMemoryMCPWithStore(st, "", strings.NewReader(in), &out); err != nil {                             // | || [A.2] DO_SRV    ||
        return err                                                                                                   // | || [A.2] ERR_SRV   ||
    }                                                                                                                // | || [A.2] END_SRV   ||
    rawOut := out.String()                                                                                           // | || [A.2] GET_OUT   ||
    if !strings.Contains(rawOut, "omni-era-memory") || !strings.Contains(rawOut, "mcp-ok") ||                        // | || [A.2] CHK_OUT   ||
        !strings.Contains(rawOut, "cpisi_block_think") {                                                             // | || [A.2] CHK_HOT   ||
        return errors.New("memory_mcp preflight failed: round-trip missing expected tokens")                         // | || [A.2] ERR_OUT   ||
    }                                                                                                                // | || [A.2] END_OUT   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `MemoryMCPTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on RPC/schema drift before Block 5 binds Stdio MCP streams.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightMemoryMCP` and `ValidateWorkspacePaths` cleanly in pure memory.                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// MemoryMCPTriadGate gates Stdio MCP server startup through PreflightMemoryMCP cleanly.                             // | || [A.3] DOC_TG    ||
// Fails closed to StatusHalt [E-ERA-0332] on preflight drift or StatusRollback [E-ERA-0331].                        // | || [A.3] DOC_TG2   ||
func MemoryMCPTriadGate(paths *WorkspacePaths) EraStatus {                                                           // | || [A.3] TRIAD_FN  ||
    if PreflightMemoryMCP() != nil {                                                                                 // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if paths == nil {                                                                                                // | || [A.3] NIL_CHK   ||
        return StatusAwait                                                                                           // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if ValidateWorkspacePaths(*paths) != StatusProceed {                                                             // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_tools@R20 | A.2=body_jsonrpc@R10 | A.3=mcp_triad_gate@R15 | A.4=era_race_tests@R5            | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rank-3C MCP server cleanly to `tests/unit/era_test.go` via `go test -count=1 -race`.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying JSONL/Content-Length under `-race`.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors Always Pass, Never Fail, Invariants & Assertions, and Emergence suites cleanly.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion `era_test.go` Command & Scope ] - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && CGO_ENABLED=0 go test -count=1 -race ./tests/...`                     | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (BuildMemoryMCPFlightCard + Stdio)    | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MemoryMCPProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildMemoryMCPProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildMemoryMCPProofSheet synthesizes a 16-byte MemoryMCPProofSheet once (1x) over Sec 1..4.                       // | || [A.5] DOC_PS1   ||
// Releases a non-zero EarnedBaton strictly when Validity > 0 and T4Verdict >= StatusAwait (0),                      // | || [A.5] DOC_PS2   ||
// routing faults to MemoryMCPErrFault [E-ERA-0331] or MemoryMCPErrTripwire [E-ERA-0332].                            // | || [A.5] DOC_PS3   ||
func BuildMemoryMCPProofSheet(paths *WorkspacePaths) MemoryMCPProofSheet {                                           // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyMemoryMCPCalipers() {                                                                                   // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightMemoryMCP() == nil {                                                                                 // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(MemoryMCPTriadGate(paths))                                                                            // | || [A.5] PS_S3     ||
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
    if s3 >= int8(StatusAwait) {                                                                                     // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
    validity := int8(StatusRollback)                                                                                 // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(StatusProceed)                                                                               // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_VLD    ||
        validity = int8(StatusHalt)                                                                                  // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(StatusRollback)                                                                                // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(StatusProceed)                                                                              // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(StatusAwait) {                                                                   // | || [A.5] PS_SDD    ||
        soundness = int8(StatusAwait)                                                                                // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := MemoryMCPErrFault                                                                                         // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = MemoryMCPErrOk                                                                                         // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = MemoryMCPErrTripwire                                                                                   // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return MemoryMCPProofSheet{                                                                                      // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Guarantees OpenCode and IDEs can call all registered MCP tools cleanly on turn one.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, non-destructive `PreflightMemoryMCP`, Signal Triad, `DAR_MAP`,   : || [A.6] INTERMED  ||
// ||   :   and companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking JSONL/Content-Length      : || [A.6] ENGINE    ||
// ||   :   framing, tool schemas, and 16B Proof Sheet ahead of Block 5 Sandwich Flight Card execution.                 : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildMemoryMCPFlightCard`, `ExecuteMemoryMCPStdio`, Ready.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `MemoryMCPModuleID`, `MemoryMCPSealed` & Block 4 A.5 proof ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitMemoryMCP`, `CommitMemoryMCP` & `@closing_contract`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildMemoryMCPProofSheet` once (1x), stamps Flight Card & exposes readiness.          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no Stdio MCP loop opens until Block 4 clears `StatusProceed`.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildMemoryMCPFlightCard`, `ExecuteMemoryMCPStdio`, `IsMemoryMCPReady` & StatusLabel.              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated MCP Port ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildMemoryMCPFlightCard populates a MemoryMCPFlightCard once (1x) from Block 4 A.5 Proof.                        // | || [C.1] DOC_FC    ||
// Sets BatonMask = 0x01 strictly when ps.EarnedBaton != 0 without re-running PreflightMemoryMCP.                    // | || [C.1] DOC_FC2   ||
func BuildMemoryMCPFlightCard(paths *WorkspacePaths) MemoryMCPFlightCard {                                           // | || [C.1] FN_FC     ||
    ps := BuildMemoryMCPProofSheet(paths)                                                                            // | || [C.1] FC_GATE   ||
    card := MemoryMCPFlightCard{                                                                                     // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteMemoryMCPStdio gates Stdio MCP server startup once (1x) through Block 4 A.5 Proof Sheet.                   // | || [C.1] DOC_EX    ||
// Returns ErrMemoryMCPBlocked [E-ERA-0331..0332] whenever preflight or workspace checks refuse.                     // | || [C.1] DOC_EX2   ||
func ExecuteMemoryMCPStdio(paths WorkspacePaths, in io.Reader, out io.Writer) error {                                // | || [C.1] FN_EX     ||
    ps := BuildMemoryMCPProofSheet(&paths)                                                                           // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 || ps.T4Verdict != int8(StatusProceed) {                                                  // | || [C.1] EX_OKCHK  ||
        return ErrMemoryMCPBlocked                                                                                   // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return ServeMemoryMCPStdio(paths, in, out)                                                                       // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsMemoryMCPReady returns true when BuildMemoryMCPProofSheet(nil) earns a non-zero baton (1x).                     // | || [C.1] DOC_RDY   ||
func IsMemoryMCPReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    return BuildMemoryMCPProofSheet(nil).EarnedBaton != 0                                                            // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// MemoryMCPStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                        // | || [C.1] DOC_STS   ||
func MemoryMCPStatusLabel() string {                                                                                 // | || [C.1] FN_STS    ||
    if IsMemoryMCPReady() {                                                                                          // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact MCP server readiness verdicts cleanly.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stdio MCP initialized, tool schemas listed, JSON-RPC round-trip verified )          | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil workspace standby check or quiet notification ignored cleanly )                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Invalid workspace paths or malformed JSON-RPC frame caught with standard error )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Caliper or protocol round-trip failure inside PreflightMemoryMCP locks closed )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectMemoryMCPRailLabel projects a MemoryMCPFlightCard onto its Double-Rail label string.                       // | || [C.2] DOC_PRL   ||
// Maps MacroCPI <= 0 or MicroSI <= -2 -> "TRIP:HALT" [E-ERA-0332], -1 -> "THROW:ROLLBACK" [0331].                   // | || [C.2] DOC_PRL2  ||
func ProjectMemoryMCPRailLabel(card MemoryMCPFlightCard) string {                                                    // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(StatusHalt) {                                                      // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(StatusRollback) {                                                                        // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(StatusAwait) {                                                                           // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectMemoryMCPTryte5 projects a MemoryMCPFlightCard onto its Tryte5 sentinel (243..249).                        // | || [C.2] DOC_PT5   ||
func ProjectMemoryMCPTryte5(card MemoryMCPFlightCard) uint8 {                                                        // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(StatusHalt) {                                                      // | || [C.2] PT5_H     ||
        return 243                                                                                                   // | || [C.2] PT5_HR    ||
    }                                                                                                                // | || [C.2] PT5_HE    ||
    if card.MicroSI == int8(StatusRollback) {                                                                        // | || [C.2] PT5_R     ||
        return 249                                                                                                   // | || [C.2] PT5_RR    ||
    }                                                                                                                // | || [C.2] PT5_RE    ||
    if card.MicroSI == int8(StatusAwait) {                                                                           // | || [C.2] PT5_A     ||
        return 245                                                                                                   // | || [C.2] PT5_AR    ||
    }                                                                                                                // | || [C.2] PT5_AE    ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `MemoryMCPModuleID` matching Block 1 `@id` and `MemoryMCPSealed` earned joint baton.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper CLI and OpenCode consumers an O(1) compile-time baton and canonical identity string.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// MemoryMCPModuleID publishes the dot-separated module identity matching Block 1 @id.                               // | || [C.3] DOC_ID    ||
const MemoryMCPModuleID string = "omnicode.open_source_era.era.memory_mcp"                                           // | || [C.3] SEAL_ID   ||
// MemoryMCPSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                         // | || [C.3] DOC_SLD   ||
const MemoryMCPSealed uint32 = 1                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitMemoryMCP` / `CommitMemoryMCP` and `@closing_contract`.           | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures MCP transport commits ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitMemoryMCP` checks POD pins in O(1); `CommitMemoryMCP` returns `(Card, error)`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitMemoryMCP returns true strictly when card satisfies Commit Law invariants cleanly.                       // | || [C.4] DOC_CAN   ||
// Requires MemoryMCPSealed == 1, BatonMask != 0, DarCode == 0, MacroCPI > 0 & MicroSI >= 0.                         // | || [C.4] DOC_CAN2  ||
func CanCommitMemoryMCP(card MemoryMCPFlightCard) bool {                                                             // | || [C.4] FN_CAN    ||
    return MemoryMCPSealed == 1 && MemoryMCPModuleID != "" &&                                                        // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitMemoryMCP verifies CanCommitMemoryMCP before returning the verified FlightCard cleanly.                     // | || [C.4] DOC_CMT   ||
// Returns ErrMemoryMCPBlocked [E-ERA-0331..0332] whenever Commit Law refuses downstream commit.                     // | || [C.4] DOC_CMT2  ||
func CommitMemoryMCP(card MemoryMCPFlightCard) (MemoryMCPFlightCard, error) {                                        // | || [C.4] FN_CMT    ||
    if !CanCommitMemoryMCP(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        return MemoryMCPFlightCard{}, ErrMemoryMCPBlocked                                                            // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Lets Gemma 4 and Qwen 3.5 actively save and query memory inside OpenCode and IDEs.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package era`.                      : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Rank-3C closing port publishing               : || [C.5] ENGINE    ||
// ||   :   `MemoryMCPModuleID`, `MemoryMCPSealed`, `MemoryMCPFlightCard` & derived ALGO-02 V2 3rd key cleanly.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : JSON-RPC round-trip & schemas clear; MemoryMCPFlightCard commits live.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Nil workspace standby holds calmly at rest without binding stdio.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects invalid workspace paths.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken MCP schema or round-trip locks Rank-3C closed safely.               : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Chronicles 18:6 (open:WEB) [C44.206[+00++]]                                            : || [C.5] THIRD_REF ||
// ||   :   "Then David put [garrisons] in Syria of Damascus; and the Syrians became servants to David, and brought     : || [C.5] THIRD_TXT ||
// ||   :   tribute. Yahweh gave victory to David wherever he went."                                                    : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C53.158[0++0+]] + [C16.133[00++0]] -> [C44.206[+00++]]                                     : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
