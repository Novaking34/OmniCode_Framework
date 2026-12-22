// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | OPEN-SOURCE-ERA STDIO MCP MEMORY SERVER (Option A 143+1 LF = 144 B Go) | [Z:+1] OUTER HULL|| [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | RANK 3C ZERO-DEP GO JSON-RPC 2.0 STDIO MCP MEMORY INDEX SERVER ]============================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          omnicode/.[open-source-era]/era/memory_mcp.go                                                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.open_source_era.era.memory_mcp                                                          | ||                 ||
// || | @group         omnicode.open_source_era                                                                         | ||                 ||
// || | @layer         Workspace Bridge Rank 3C - Native Stdio MCP Server for Durable Memory Indexing                   | ||                 ||
// || | @archetype     operational | stdio_mcp_server                                                                   | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-12-19                                                                                       | ||                 ||
// || | @updated       2026-12-19                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Open-Source-Era Continuity Router & Durable Memory Index (`omni-era`)                   | ||                 ||
// || | @role          Expose 5 SQLite Living Memory Index Tools Over Stdio MCP JSON-RPC 2.0                            | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | dual JSONL + Content-Length stdio framing    | ||                 ||
// || | @scale         O(1) JSON-RPC dispatch over 5 bounded SQLite memory tools with <=256 KiB per-frame ceilings      | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge lang:go pkg:era rank:3c mcp:stdio memory:tools jsonrpc:2.0                         | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: era/memory.go + OpenCode v2.6.5 / IDE stdio | out: JSON-RPC 2.0 tool results                 | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active code).             | ||                 ||
// || |                2. Zero stdout log pollution: stdout carries strict MCP JSON-RPC frames only.                    | ||                 ||
// || |                3. Supports newline JSONL and Content-Length headers, echoing matching response framing.         | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 8:8                                                                                        : || [KJV 0] ANCHOR  ||
// ||   :   "For enquire, I pray thee, of the former age, and prepare thyself to the search of their fathers:"          : ||                 ||
// ||   :   [C53.158[0++0+]]                                                                                            : ||                 ||
// ||   : @scripture_web Numbers 10:33                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "They set forward from the Mount of Yahweh three days' journey; and the ark of the covenant of Yahweh went  : ||                 ||
// ||   :   before them three days' journey, to seek out a resting place for them." [C16.133[00++0]]                    : ||                 ||
// ||   :   Coordinates: [C53.158[0++0+]] (Job 8:8) | [C16.133[00++0]] (Numbers 10:33) dual-witness anchor              : ||                 ||
// ||   : @principle     Disciplined inquiry searches stored generations by structured call rather than carrying all.   : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fa96a9bf709420da2aee647d:6b5c876f70541051675737c6fa45940e19598af2cb158833      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Plugs Silas's Durable Memory Index directly into OpenCode and IDEs so Gemma 4 and    : || [M.8] HUMAN     ||
// ||   :     Qwen 3.5 can save and recall facts on demand with zero external servers or Python dependencies.           : ||                 ||
// ||   :   For Systems Programmers & Architects: Implements JSON-RPC 2.0 MCP initialize/tools/list/tools/call over     : || [M.8] ENGINE    ||
// ||   :     auto-detected JSONL or Content-Length stdio streams, backed directly by Rank-2B `MemoryStore`.            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | MCP IMPORTS, FRAMES & SCHEMAS    | [Z:+1] THRES    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Docs | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Types | O.7 Model |O.8 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Anchor & Dual-Audience GoDoc | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] PKG_DOC   ||
// ||   + - [ DOC: Rank-3C Stdio MCP Memory Server Inside Package era ] - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Gives OpenCode and local/cloud models 5 native tools to read/write the SQLite Memory Index Cache.   : ||                 ||
// ||   : Systems : Pure Go stdlib JSON-RPC 2.0 dispatcher with strict frame caps and in-memory Block 4 self-audit.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Architectural Pins & Width-Ladder Calibration | Z=0 PINS ]---------------------------------------------+ || [O.3] PINS      ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    MemoryMCPInterfaceRev uint32 = 5                                                                               // ==| || [PIN] REV=5     ||
    MemoryMCPWordMinBits  uint32 = 16                                                                                // | || [PIN] W_MIN=16  ||
    MemoryMCPWordMaxBits  uint32 = 64                                                                                // | || [PIN] W_MAX=64  ||
    MemoryMCPTritMinLanes uint32 = 8                                                                                 // | || [O.3] T_MIN=8   ||
    MemoryMCPTritMaxLanes uint32 = 32                                                                                // | || [O.3] T_MAX=32  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & JSON-RPC Protocol Constants | Z=0 ENVELOPE ]-------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_OPEN  ||
    MemoryMCPFallbackMinCap uint32 = 16                                                                              // | || [PIN] MIN_CAP   ||
    MemoryMCPIdealCap       uint32 = 64                                                                              // | || [DFLT] IDEAL=64 ||
    MemoryMCPMaxCap         uint32 = 256                                                                             // | || [PIN] MAX_CAP   ||
    MemoryMCPBufferCap      uint32 = MemoryMCPIdealCap                                                               // | || [DFLT] BUF_CAP  ||
    MemoryMCPServerName     string = "omni-era-memory"                                                               // | || [PIN] MCP_NAME  ||
    MemoryMCPDefaultProto   string = "2025-11-25"                                                                    // | || [PIN] MCP_VER   ||
    MemoryMCPMaxFrameBytes  int    = 256 * 1024                                                                      // | || [PIN] FRM=256K  ||
    MemoryMCPToolCount      int    = 15                                                                              // | || [PIN] TOOLS=15  ||
    mcpCodeParseError       int    = -32700                                                                          // | || [PIN] ERR_PARSE ||
    mcpCodeMethodNotFound   int    = -32601                                                                          // | || [PIN] ERR_METH  ||
    mcpCodeInvalidParams    int    = -32602                                                                          // | || [PIN] ERR_PARAM ||
)                                                                                                                    // | || [O.4] ENV_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Runtime Architecture & Elastic Tier Latches | Z=0 HOST ]------------------------------------------+ || [O.5] HOST      ||
const MemoryMCPElasticTier uint8 = 1                                                                                 // | || [DFLT] TIER=1   ||
const MemoryMCPHostOS string = runtime.GOOS                                                                          // | || [HOST] OS       ||
const MemoryMCPHostArch string = runtime.GOARCH                                                                      // | || [HOST] ARCH     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: JSON-RPC 2.0 Wire Envelopes & Tool Definitions | Z=0 ONTOLOGY ]----------------------------------------+ || [O.6] ONTOLOGY  ||
var ErrMemoryMCPBlocked = errors.New("memory mcp server blocked by Block 4 preflight gate")                          // | || [O.6] ERR_BLK   ||
                                                                                                                     // | || [O.6] SP_0      ||
type mcpRPCRequest struct {                                                                                          // | || [O.6] TYPE_REQ  ||
    JSONRPC string          `json:"jsonrpc"`                                                                         // | || [O.6] RQ_VER    ||
    ID      json.RawMessage `json:"id,omitempty"`                                                                    // | || [O.6] RQ_ID     ||
    Method  string          `json:"method"`                                                                          // | || [O.6] RQ_METH   ||
    Params  json.RawMessage `json:"params,omitempty"`                                                                // | || [O.6] RQ_PAR    ||
}                                                                                                                    // | || [O.6] RQ_END    ||
                                                                                                                     // | || [O.6] SP_1      ||
type mcpRPCError struct {                                                                                            // | || [O.6] TYPE_ERR  ||
    Code    int    `json:"code"`                                                                                     // | || [O.6] ER_CD     ||
    Message string `json:"message"`                                                                                  // | || [O.6] ER_MSG    ||
}                                                                                                                    // | || [O.6] ER_END    ||
                                                                                                                     // | || [O.6] SP_2      ||
type mcpRPCResponse struct {                                                                                         // | || [O.6] TYPE_RES  ||
    JSONRPC string          `json:"jsonrpc"`                                                                         // | || [O.6] RS_VER    ||
    ID      json.RawMessage `json:"id,omitempty"`                                                                    // | || [O.6] RS_ID     ||
    Result  any             `json:"result,omitempty"`                                                                // | || [O.6] RS_RES    ||
    Error   *mcpRPCError    `json:"error,omitempty"`                                                                 // | || [O.6] RS_ERR    ||
}                                                                                                                    // | || [O.6] RS_END    ||
                                                                                                                     // | || [O.6] SP_3      ||
type mcpToolSchema struct {                                                                                          // | || [O.6] TYPE_TS   ||
    Name        string         `json:"name"`                                                                         // | || [O.6] TS_NM     ||
    Description string         `json:"description"`                                                                  // | || [O.6] TS_DS     ||
    InputSchema map[string]any `json:"inputSchema"`                                                                  // | || [O.6] TS_IN     ||
}                                                                                                                    // | || [O.6] TS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Speaks the exact MCP tool language OpenCode understands so models call memory cleanly. : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Auto-frames JSONL and Content-Length RPC without external packages.     : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|cgo=false|python=false|egress=false|read_only=false               : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ chambers=O.1..O.8|omit=none                                                                  : || [O.8] POSTURE2  ||
// ||   : Static Intake Hemisphere settled (O.1..O.8 ordered); yielding cleanly across OPENING --> BODY.                : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tool Catalog, Dispatch & Stdio Loop       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Tool Catalog | [B.2] JSON-RPC Dispatch | [B.3] Stdio Loop | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Tool Catalog  : `MemoryMCPToolSchemas()` declaring 5 strict JSON Schema memory tools.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> RPC Dispatch  : `HandleMemoryMCPRequest()` dispatching initialize, ping, list & call.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Stdio Loop    : `ServeMemoryMCPStdio()` & `ServeMemoryMCPWithStore()` dual-framing loop.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Gate    : Pure stdio MCP contract yielding cleanly across BODY --> AUDIT.              | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] MCP Memory Tool Schema Registry | Z=0 CATALOG ]-----------------------------------------------+ || [B.1] CATALOG   ||
// ||   + - [ DOC: Five Minimal, High-Signal Living Memory Tools for Gemma 4 & Qwen 3.5 ] - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Gives models simple verbs to save, search, read hot cache, fetch IDs, and inspect index health.     : ||                 ||
// ||   : Systems : Emits strict JSON Schema objects for memory_store, search, hot, get, and status over SQLite3 WAL.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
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
            Description: "Run .agents/tools/cpi-si CLI (boot, tail, host, audit, games, sandbox).",                  // | || [B.1] T9_DS     ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T9_SCH    ||
                "type": "object",                                                                                    // | || [B.1] T9_TYP    ||
                "properties": map[string]any{                                                                        // | || [B.1] T9_PRP    ||
                    "command": strProp("boot|tail|host|audit|skills|games|signal|sandbox|reel"),                     // | || [B.1] T9_CMD    ||
                    "args":    arrProp,                                                                              // | || [B.1] T9_ARG    ||
                },                                                                                                   // | || [B.1] T9_PRPE   ||
                "required": []string{"command"},                                                                     // | || [B.1] T9_REQ    ||
            },                                                                                                       // | || [B.1] T9_SCHE   ||
        },                                                                                                           // | || [B.1] T9_END    ||
        {                                                                                                            // | || [B.1] T10_OPN   ||
            Name:        "omnicode_track0",                                                                          // | || [B.1] T10_NM    ||
            Description: "Run Track 0 CTest, 7-Floor CMake, Cargo, playtest, watchman & gate-t0.",                   // | || [B.1] T10_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T10_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T10_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T10_PRP   ||
                    "action": strProp("status|env|ctest|ctest-verify|ctest-validate|ctest-config|" +                 // | || [B.1] T10_AC1   ||
                        "ctest-floor|cmake-audit|build-t0|test-t0|rust-test|playtest|gate-t0"),                      // | || [B.1] T10_AC2   ||
                    "floor": strProp("Optional floor slug for ctest-floor (e.g. floor0_prelude)"),                   // | || [B.1] T10_FLR   ||
                },                                                                                                   // | || [B.1] T10_PRPE  ||
                "required": []string{"action"},                                                                      // | || [B.1] T10_REQ   ||
            },                                                                                                       // | || [B.1] T10_SCHE  ||
        },                                                                                                           // | || [B.1] T10_END   ||
        {                                                                                                            // | || [B.1] T11_OPN   ||
            Name:        "omnicode_track7",                                                                          // | || [B.1] T11_NM    ||
            Description: "Run Track 7 omnicheck (fmt/c/go/rust/md/toml/seal-study) & links.",                        // | || [B.1] T11_DS    ||
            InputSchema: map[string]any{                                                                             // | || [B.1] T11_SCH   ||
                "type": "object",                                                                                    // | || [B.1] T11_TYP   ||
                "properties": map[string]any{                                                                        // | || [B.1] T11_PRP   ||
                    "mode": strProp("status|rules|fmt-check|fmt-write|c|go|rust|md|doc|toml|" +                      // | || [B.1] T11_MD1   ||
                        "tablet|cmake|seal-verify|seal-study|links-check|links-sync"),                               // | || [B.1] T11_MD2   ||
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
// ||   + - [ DOC: Protocol Negotiation & Safe Tool Result Serialization ] - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Runs memory tools cleanly and always returns valid structured JSON even on missing IDs.             : ||                 ||
// ||   : Systems : Handles initialize, notifications/initialized, ping, tools/list, and tools/call deterministically.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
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
// ||   + - [ DOC: Dual-Framing MCP Transport Loop Compatible with OpenCode & IDEs ] - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Connects stdin/stdout cleanly so any MCP client speaks to Silas's Memory Index out of the box.      : ||                 ||
// ||   : Systems : Auto-detects JSONL (`\n`) vs LSP/MCP `Content-Length:` framing and replies in the matching format.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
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
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Exposes Silas's Memory Index to OpenCode and IDEs with zero external services.         : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure stdlib JSON-RPC 2.0 MCP framing over Rank-2B MemoryStore.          : || [B.4] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=4|zero_deps=true|cgo=false                                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cell-Level DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Const Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Test Bench Spec    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Bounds Calipers       : `VerifyMemoryMCPCalipers()` pins Rev 5, frame cap & 5 MCP tools.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `MemoryMCPBoundsProbe()` & `PreflightMemoryMCP()` test RPC in RAM.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : `MemoryMCPTriadGate()` enforces +1 / 0 / -1 / NULL-HALT interlock.   | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   External Test Spec    : `tests/unit/era_test.go` (`go test -race`) & `@audit_contract`.      | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification Helper | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
// VerifyMemoryMCPCalipers returns true iff immutable O.3..O.4 MCP protocol pins stay consistent.                    // | || [A.1] DOC_CAL   ||
func VerifyMemoryMCPCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return MemoryMCPInterfaceRev == 5 &&                                                                             // | || [A.1] REV_PIN   ||
        (MemoryMCPWordMinBits/2) == MemoryMCPTritMinLanes &&                                                         // | || [A.1] LAD_MIN   ||
        (MemoryMCPTritMaxLanes*2) == MemoryMCPWordMaxBits &&                                                         // | || [A.1] LAD_MAX   ||
        MemoryMCPFallbackMinCap > 0 &&                                                                               // | || [A.1] ENV_NZ    ||
        MemoryMCPFallbackMinCap <= MemoryMCPIdealCap &&                                                              // | || [A.1] ENV_MID   ||
        MemoryMCPIdealCap <= MemoryMCPMaxCap &&                                                                      // | || [A.1] ENV_HI    ||
        len(MemoryMCPToolSchemas()) == MemoryMCPToolCount                                                          // ==| || [A.1] TL_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive In-Memory MCP JSON-RPC Self-Audit | Z=0 RUNTIME PROBE ]---------------------+ || [A.2] AUDIT     ||
// MemoryMCPBoundsProbe verifies caller capacity lies inside [MemoryMCPFallbackMinCap ..= MaxCap].                   // | || [A.2] DOC_BP    ||
func MemoryMCPBoundsProbe(capVal uint32) EraStatus {                                                                 // | || [A.2] BOUNDS    ||
    if capVal < MemoryMCPFallbackMinCap || capVal > MemoryMCPMaxCap {                                                // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
                                                                                                                     // | || [A.2] SP_1      ||
// PreflightMemoryMCP tests initialize, tools/list, and store/search in RAM with 0 disk I/O.                         // | || [A.2] DOC_SA    ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// MemoryMCPTriadGate gates Stdio MCP server startup through PreflightMemoryMCP cleanly.                             // | || [A.3] DOC_TG    ||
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
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on valid workspace or Await (0) on nil dry standby.          : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects invalid workspace paths cleanly with StatusRollback (-1).                 : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : RPC or schema regression inside PreflightMemoryMCP traps closed (-2).             : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Bench & Audit Contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | Validate external tests cleanly under `tests/unit/era_test.go` via `go test -count=1 -race ./tests/...`:        | || [A.4] TEST_CMD  ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Guarantees OpenCode and IDEs can call all 5 memory tools cleanly on turn one.          : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Verifies JSONL/Content-Length framing & 5 schemas under `-race`.        : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=go_qa_bench|verify=calipers|validate=go_test_race                                   : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ non_destructive=true|no_leak=true                                                            : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, READINESS & 3RD KEY | AUDIT --> CLOSING         | [Z:+1] CLOSE           || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec Procedures | [C.2] Readiness | [C.3] T4 Switch | [C.4] Seal | [C.5] 3rd Key || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Exec Procedures & Entry   : `ExecuteMemoryMCPStdio()` gating MCP startup behind TriadGate.       | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status        : `IsMemoryMCPReady()`, `MemoryMCPStatusLabel()` ("READY"/"UNAVAIL").   | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch Positions   : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & batons.    | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal & WHY      : `MemoryMCPModuleID` + Dual-Audience WHY + `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key (Triadic)        : Derived `@scripture_third_key` (`open:WEB`) in SANCTUARY.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Audit-Gated Stdio MCP Server Entry | Z=0 EXEC ]-------------------------------------------------+ || [C.1] EXEC      ||
// ExecuteMemoryMCPStdio gates Stdio MCP server startup behind Block 4 MemoryMCPTriadGate cleanly.                   // | || [C.1] DOC_EX    ||
func ExecuteMemoryMCPStdio(paths WorkspacePaths, in io.Reader, out io.Writer) error {                                // | || [C.1] FN_EX     ||
    if MemoryMCPTriadGate(&paths) != StatusProceed {                                                                 // | || [C.1] EX_GATE   ||
        return ErrMemoryMCPBlocked                                                                                   // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return ServeMemoryMCPStdio(paths, in, out)                                                                       // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsMemoryMCPReady returns true when PreflightMemoryMCP() passes cleanly.                                           // | || [C.2] DOC_RDY   ||
func IsMemoryMCPReady() bool {                                                                                       // | || [C.2] FN_RDY    ||
    return PreflightMemoryMCP() == nil                                                                               // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] FN_RDYE   ||
                                                                                                                     // | || [C.2] SP_1      ||
// MemoryMCPStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                        // | || [C.2] DOC_STS   ||
func MemoryMCPStatusLabel() string {                                                                                 // | || [C.2] FN_STS    ||
    if IsMemoryMCPReady() {                                                                                          // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Stdio MCP initialized, 5 memory tools listed, JSON-RPC round-trip verified )        | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil workspace standby check or quiet notification ignored cleanly )                 | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Invalid workspace paths or malformed JSON-RPC frame caught with standard error )    | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Caliper or protocol round-trip failure inside PreflightMemoryMCP locks closed )     | || [C.3] POS_4     ||
// || | - batons   : era/cli.go | opencode.json (mcp.servers.omni-memory) | tests/unit/era_test.go                      | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// MemoryMCPModuleID publishes the dot-separated module identity matching Block 1 @id.                               // | || [C.4] DOC_ID    ||
const MemoryMCPModuleID string = "omnicode.open_source_era.era.memory_mcp"                                           // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Lets Gemma 4 and Qwen 3.5 actively save and query memory inside OpenCode and IDEs.     : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Hosts ExecuteMemoryMCPStdio, IsMemoryMCPReady, StatusLabel & ID.         : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key 1 Chronicles 18:6 (open:WEB) [C44.206[+00++]]                                            : || [C.5] THIRD_REF ||
// ||   :   "Then David put [garrisons] in Syria of Damascus; and the Syrians became servants to David, and brought     : || [C.5] THIRD_TXT ||
// ||   :   tribute. Yahweh gave victory to David wherever he went."                                                    : ||                 ||
// ||   :   Triadic origin: [C53.158[0++0+]] + [C16.133[00++0]] -> [C44.206[+00++]]                                     : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
