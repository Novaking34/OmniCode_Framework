// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | OPEN-SOURCE-ERA CONTINUITY PROXY (Option A 143+1 LF = 144 B Go)       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | RANK 3B HYBRID ONLINE/OFFLINE CONTINUITY ROUTER & SSE STREAMER (0-DEP GO) ]=================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          omnicode/.[open-source-era]/era/proxy.go                                                         | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.open_source_era.era.proxy                                                               | ||                 ||
// || | @group         omnicode.open_source_era                                                                         | ||                 ||
// || | @layer         Workspace Bridge Rank 3B - Hybrid Online/Offline HTTP Continuity Proxy                           | ||                 ||
// || | @archetype     operational | continuity_proxy                                                                   | ||                 ||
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
// || | @system        OmniCode Open-Source-Era Continuity Router & .agents/ BIOS Bridge (`omni-era`)                   | ||                 ||
// || | @role          Serve /v1/chat/completions, /v1/continuity & /api/chat With Automatic Online -> Local Fall-Down  | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 net/http stdlib | CGO_ENABLED=0 | chunk-flushing SSE                       | ||                 ||
// || | @scale         O(R) bounded rung walk per request + zero-copy chunk flush streaming                             | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge lang:go pkg:era rank:3b http:openai_ollama sse:streaming                           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: OpenCode/Cline/HTTP clients | out: Google AI Studio / Cloud / Local Ollama :11434            | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active code; 80 banner).  | ||                 ||
// || |                2. Automatically falls down to local Ollama on dial/DNS/timeout/401/403/404/429/5xx pre-flush.   | ||                 ||
// || |                3. Stamps X-Omni-Era-{Rung,Model,Location,Fell-Down} headers and never exposes API keys.         | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 42:16                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And I will bring the blind by a way that they knew not; I will lead them in paths that they have not       : ||                 ||
// ||   :   known: I will make darkness light before them, and crooked things straight. These things will I do unto     : ||                 ||
// ||   :   them, and not forsake them." [C76.28[-0--0]]                                                                : ||                 ||
// ||   : @scripture_web 1 Samuel 6:12                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "The cows took the straight way by the way to Beth Shemesh; they went along the highway, lowing as they     : ||                 ||
// ||   :   went, and didn't turn aside to the right hand or to the left; and the lords of the Philistines went after   : ||                 ||
// ||   :   them to the border of Beth Shemesh." [C30.53[-0+++]]                                                        : ||                 ||
// ||   :   Coordinates: [C76.28[-0--0]] (Isaiah 42:16) | [C30.53[-0+++]] (1 Samuel 6:12) dual-witness anchor           : ||                 ||
// ||   : @principle     When cloud links drop, the router walks a straight path down to local weights without failing. : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:547775ab61c99605c690d0dc:15cc55aad8971465d892618d5fb680c67fd9c281899c1a3b      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Runs at `http://127.0.0.1:11435` so OpenCode, Cline, or scripts talk to one address  : || [M.8] HUMAN     ||
// ||   :     that uses Gemma 4 online when available and seamlessly falls back to local Gemma 4 / Qwen 3.5 offline.    : ||                 ||
// ||   :   For Systems Programmers & Architects: Implements non-mutating OpenAI `/v1` and native Ollama `/api/chat`    : || [M.8] ENGINE    ||
// ||   :     handlers with bounded connect/header timeouts, AIza/AQ. pre-filtering, RAM ctx clamps, and SSE flushing.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PROXY IMPORTS, PINS & SERVER     | [Z:+1] THRES    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Docs | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Types | O.7 Model |O.8 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Anchor & Dual-Audience GoDoc | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] PKG_DOC   ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "context"                                                                                                        // | || [O.2] STD_CTX   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "io"                                                                                                             // | || [O.2] STD_IO    ||
    "net"                                                                                                            // | || [O.2] STD_NET   ||
    "net/http"                                                                                                       // | || [O.2] STD_HTTP  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strconv"                                                                                                        // | || [O.2] STD_STRC  ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "sync"                                                                                                           // | || [O.2] STD_SYNC  ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Revision, Width Ladder & Body Cap Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    ProxyInterfaceRev  uint32 = 5                                                                                  // ==| || [PIN] REV=5     ||
    ProxyWordMinBits   uint32 = 16                                                                                   // | || [PIN] W_MIN=16  ||
    ProxyWordMaxBits   uint32 = 64                                                                                   // | || [PIN] W_MAX=64  ||
    ProxyTritMinLanes  uint32 = 8                                                                                    // | || [O.3] T_MIN=8   ||
    ProxyTritMaxLanes  uint32 = 32                                                                                   // | || [O.3] T_MAX=32  ||
    // MaxProxyRequestBytes caps inbound multimodal payloads at 32 MiB to prevent RAM exhaustion.                    // | || [O.3] DOC_MAXR  ||
    MaxProxyRequestBytes int64 = 32 * 1024 * 1024                                                                    // | || [PIN] REQ<=32M  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & Flush Buffer Sizing | Z=0 ENVELOPE ]---------------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_OPEN  ||
    ProxyFallbackMinCap uint32 = 16                                                                                  // | || [PIN] MIN_CAP   ||
    ProxyIdealCap       uint32 = 64                                                                                  // | || [DFLT] IDEAL=64 ||
    ProxyMaxCap         uint32 = 256                                                                                 // | || [PIN] MAX_CAP   ||
    ProxyBufferCap      uint32 = ProxyIdealCap                                                                       // | || [DFLT] BUF_CAP  ||
    StreamFlushBufBytes int    = 4096                                                                                // | || [DFLT] FLUSH4K  ||
)                                                                                                                    // | || [O.4] ENV_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Runtime Architecture & Elastic Tier Latches | Z=0 HOST ]------------------------------------------+ || [O.5] HOST      ||
const ProxyElasticTier uint8 = 1                                                                                     // | || [DFLT] TIER=1   ||
const ProxyHostOS string = runtime.GOOS                                                                              // | || [HOST] OS       ||
const ProxyHostArch string = runtime.GOARCH                                                                          // | || [HOST] ARCH     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: ContinuityProxy Struct & Sentinel Errors | Z=0 ONTOLOGY ]----------------------------------------------+ || [O.6] ONTOLOGY  ||
type rungCooldown struct {                                                                                           // | || [O.6] TYPE_RCD  ||
    until  time.Time                                                                                                 // | || [O.6] RCD_UNT   ||
    reason string                                                                                                    // | || [O.6] RCD_RSN   ||
}                                                                                                                    // | || [O.6] RCD_END   ||
                                                                                                                     // | || [O.6] SP_0      ||
// ContinuityProxy serves OpenAI /v1 and Ollama /api with Online -> Offline fall-down.                               // | || [O.6] DOC_CP    ||
type ContinuityProxy struct {                                                                                        // | || [O.6] TYPE_CP   ||
    Paths        WorkspacePaths                                                                                      // | || [O.6] CP_PATH   ||
    Ladder       LadderDoc                                                                                           // | || [O.6] CP_LAD    ||
    MeminfoPath  string                                                                                              // | || [O.6] CP_MEM    ||
    GPUSysfsPath string                                                                                              // | || [O.6] CP_GPU    ||
    OnlineClient *http.Client                                                                                        // | || [O.6] CP_ONL    ||
    LocalClient  *http.Client                                                                                        // | || [O.6] CP_LOC    ||
    TagCache     *OllamaTagCache                                                                                     // | || [O.6] CP_TAG    ||
    Memory       *MemoryStore                                                                                        // | || [O.6] CP_STOR   ||
    mu           sync.RWMutex                                                                                        // | || [O.6] CP_MU     ||
    lastRoute    *RouteReceipt                                                                                       // | || [O.6] CP_LAST   ||
    cooldowns    map[string]rungCooldown                                                                             // | || [O.6] CP_COOL   ||
}                                                                                                                    // | || [O.6] CP_END    ||
                                                                                                                     // | || [O.6] SP_1      ||
// ErrProxyNotReady signals a failed proxy preflight or nil receiver before serving traffic.                         // | || [O.6] DOC_ERR   ||
var ErrProxyNotReady = errors.New("continuity proxy failed readiness gate")                                          // | || [O.6] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Exposes one steady local port so CLI and IDE tools keep working online or offline.     : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pairs separate online/local HTTP transports with 2s TagCache and mutex. : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|cgo=false|python=false|egress=true|read_only=false                : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ chambers=O.1..O.8|omit=none                                                                  : || [O.8] POSTURE2  ||
// ||   : Static Intake Hemisphere settled (O.1..O.8 ordered); yielding cleanly across OPENING --> BODY.                : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung Selection, Forwarding & HTTP Server  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Constructor & Rungs | [B.2] Forwarding & SSE | [B.3] Handlers | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Constructor/Rungs : `NewContinuityProxy()`, `SelectRungs()`, `FilterLocalRungs()`.           | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Forward & Stream  : `forwardOpenAIRequest()`, `streamUpstreamSuccess()`, `copyFlush()`.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   HTTP Handlers     : `/health`, `/v1/continuity`, `/v1/models`, `/v1/chat/completions`, etc.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract    : Rank-3B HTTP router boundary yielding cleanly across BODY --> AUDIT.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Proxy Constructor & Continuity Rung Selector | Z=0 SELECTION ]--------------------------------+ || [B.1] SELECT    ||
// ||   + - [ DOC: Separate Online vs Local Transports & Alias-to-Rung Mapping ] - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Picks fast timeouts for cloud checks so outages drop cleanly to local Gemma 4 / Qwen 3.5 weights.   : ||                 ||
// ||   : Systems : Maps `silas-gemma`, `silas-qwen`, `silas-local-*`, and raw Ollama tags deterministically.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// NewContinuityProxy constructs a ContinuityProxy with bounded online and local HTTP transports.                    // | || [B.1] DOC_NCP   ||
func NewContinuityProxy(paths WorkspacePaths, ladder LadderDoc) *ContinuityProxy {                                   // | || [B.1] FN_NCP    ||
    norm := NormalizeLadderDoc(ladder)                                                                               // | || [B.1] DO_NORM   ||
    d := norm.Block2.RouterDefaults                                                                                  // | || [B.1] GET_DEF   ||
    onlineTr := &http.Transport{                                                                                     // | || [B.1] MK_OTR    ||
        DialContext: (&net.Dialer{                                                                                   // | || [B.1] O_DIAL    ||
            Timeout:   time.Duration(d.OnlineConnectTimeoutSec) * time.Second,                                       // | || [B.1] O_TO      ||
            KeepAlive: 30 * time.Second,                                                                             // | || [B.1] O_KA      ||
        }).DialContext,                                                                                              // | || [B.1] O_DE      ||
        TLSHandshakeTimeout:   time.Duration(d.OnlineConnectTimeoutSec) * time.Second,                               // | || [B.1] O_TLS     ||
        ResponseHeaderTimeout: time.Duration(d.OnlineHeaderTimeoutSec) * time.Second,                                // | || [B.1] O_HDR     ||
        MaxIdleConns:          16,                                                                                   // | || [B.1] O_MIC     ||
        MaxIdleConnsPerHost:   8,                                                                                    // | || [B.1] O_MIPH    ||
        IdleConnTimeout:       90 * time.Second,                                                                     // | || [B.1] O_ICT     ||
        ForceAttemptHTTP2:     true,                                                                                 // | || [B.1] O_H2      ||
    }                                                                                                                // | || [B.1] END_OTR   ||
    localDialer := &net.Dialer{Timeout: 3 * time.Second, KeepAlive: 30 * time.Second}                                // | || [B.1] L_DLR     ||
    localTr := &http.Transport{                                                                                      // | || [B.1] MK_LTR    ||
        DialContext:           localDialer.DialContext,                                                              // | || [B.1] L_DIAL    ||
        ResponseHeaderTimeout: time.Duration(d.LocalHeaderTimeoutSec) * time.Second,                                 // | || [B.1] L_HDR     ||
        MaxIdleConns:          16,                                                                                   // | || [B.1] L_MIC     ||
        MaxIdleConnsPerHost:   16,                                                                                   // | || [B.1] L_MIPH    ||
        IdleConnTimeout:       120 * time.Second,                                                                    // | || [B.1] L_ICT     ||
    }                                                                                                                // | || [B.1] END_LTR   ||
    return &ContinuityProxy{                                                                                         // | || [B.1] RET_CP    ||
        Paths:        paths,                                                                                         // | || [B.1] F_P       ||
        Ladder:       norm,                                                                                          // | || [B.1] F_L       ||
        OnlineClient: &http.Client{Transport: onlineTr},                                                             // | || [B.1] F_OC      ||
        LocalClient:  &http.Client{Transport: localTr},                                                              // | || [B.1] F_LC      ||
        TagCache:     NewOllamaTagCache(DefaultTagCacheTTL),                                                         // | || [B.1] F_TC      ||
        Memory:       LoadMemoryStore(paths.MemoryDir),                                                              // | || [B.1] F_MEM     ||
        cooldowns:    map[string]rungCooldown{},                                                                     // | || [B.1] F_CLD     ||
    }                                                                                                                // | || [B.1] END_CP    ||
}                                                                                                                    // | || [B.1] FN_NCPE   ||
                                                                                                                     // | || [B.1] SP_1      ||
// SelectRungs resolves a requested model alias into its track name and ordered candidate rungs.                     // | || [B.1] DOC_SR    ||
func (p *ContinuityProxy) SelectRungs(requestedModel string) (string, []RungConfig) {                                // | || [B.1] FN_SR     ||
    m := strings.TrimPrefix(strings.ToLower(strings.TrimSpace(requestedModel)), "omni-era/")                         // | || [B.1] NORM_M    ||
    tracks := p.Ladder.Block3.Tracks                                                                                 // | || [B.1] GET_TRK   ||
    switch m {                                                                                                       // | || [B.1] SW_M      ||
    case "", "silas-auto", "silas-gemma", "gemma":                                                                   // | || [B.1] CS_GEM    ||
        if tr, ok := tracks["gemma"]; ok {                                                                           // | || [B.1] HIT_GEM   ||
            return "gemma", tr.Rungs                                                                                 // | || [B.1] RET_GEM   ||
        }                                                                                                            // | || [B.1] END_GEM   ||
    case "silas-gemma-fast", "gemma-fast":                                                                           // | || [B.1] CS_GF     ||
        if tr, ok := tracks["gemma"]; ok {                                                                           // | || [B.1] HIT_GF    ||
            return "gemma-fast", prioritizeFastMoERungs(tr.Rungs)                                                    // | || [B.1] RET_GF    ||
        }                                                                                                            // | || [B.1] END_GF    ||
    case "silas-qwen", "qwen":                                                                                       // | || [B.1] CS_QWN    ||
        if tr, ok := tracks["qwen"]; ok {                                                                            // | || [B.1] HIT_QWN   ||
            return "qwen", tr.Rungs                                                                                  // | || [B.1] RET_QWN   ||
        }                                                                                                            // | || [B.1] END_QWN   ||
    case "silas-local-gemma4":                                                                                       // | || [B.1] CS_LG     ||
        if tr, ok := tracks["gemma"]; ok {                                                                           // | || [B.1] HIT_LG    ||
            return "gemma-local", FilterLocalRungs(tr.Rungs)                                                         // | || [B.1] RET_LG    ||
        }                                                                                                            // | || [B.1] END_LG    ||
    case "silas-local-qwen35":                                                                                       // | || [B.1] CS_LQ     ||
        if tr, ok := tracks["qwen"]; ok {                                                                            // | || [B.1] HIT_LQ    ||
            return "qwen-local", FilterLocalRungs(tr.Rungs)                                                          // | || [B.1] RET_LQ    ||
        }                                                                                                            // | || [B.1] END_LQ    ||
    default:                                                                                                         // | || [B.1] CS_DIR    ||
        return "direct-local", []RungConfig{{                                                                        // | || [B.1] RET_DIR   ||
            ID:       "direct_local_ollama",                                                                         // | || [B.1] D_ID      ||
            Location: "local",                                                                                       // | || [B.1] D_LOC     ||
            Provider: "ollama_local",                                                                                // | || [B.1] D_PRV     ||
            BaseURL:  strings.TrimRight(p.ollamaBaseURL(), "/") + "/v1",                                             // | || [B.1] D_URL     ||
            Model:    requestedModel,                                                                                // | || [B.1] D_MOD     ||
        }}                                                                                                           // | || [B.1] END_DIR   ||
    }                                                                                                                // | || [B.1] SW_END    ||
    for name, tr := range tracks {                                                                                   // | || [B.1] LP_FB     ||
        return name, tr.Rungs                                                                                        // | || [B.1] RET_FB    ||
    }                                                                                                                // | || [B.1] END_FB    ||
    return "fallback", nil                                                                                           // | || [B.1] RET_NIL   ||
}                                                                                                                    // | || [B.1] FN_SRE    ||
                                                                                                                     // | || [B.1] SP_2      ||
// FilterLocalRungs keeps only offline local Ollama rungs for strict local-only model aliases.                       // | || [B.1] DOC_FLR   ||
func FilterLocalRungs(in []RungConfig) []RungConfig {                                                                // | || [B.1] FN_FLR    ||
    var out []RungConfig                                                                                             // | || [B.1] VAR_OUT   ||
    for _, r := range in {                                                                                           // | || [B.1] LP_IN     ||
        if r.Location == "local" {                                                                                   // | || [B.1] CHK_LOC   ||
            out = append(out, r)                                                                                     // | || [B.1] ADD_LOC   ||
        }                                                                                                            // | || [B.1] END_LOC   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return out                                                                                                       // | || [B.1] RET_OUT   ||
}                                                                                                                    // | || [B.1] FN_FLRE   ||
                                                                                                                     // | || [B.1] SP_3      ||
func prioritizeFastMoERungs(in []RungConfig) []RungConfig {                                                          // | || [B.1] FN_PMOE   ||
    out := make([]RungConfig, len(in))                                                                               // | || [B.1] MK_OUT    ||
    for i, r := range in {                                                                                           // | || [B.1] LP_R      ||
        if r.Provider == "google_ai_studio" && r.FallbackModel != "" {                                               // | || [B.1] HIT_AIS   ||
            r.Model, r.FallbackModel = r.FallbackModel, r.Model                                                      // | || [B.1] SWP_MOD   ||
        }                                                                                                            // | || [B.1] END_AIS   ||
        out[i] = r                                                                                                   // | || [B.1] SET_R     ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return out                                                                                                       // | || [B.1] RET_PMOE  ||
}                                                                                                                    // | || [B.1] FN_PMOEE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Upstream Request Forwarding & Real-Time SSE Streaming | Z=0 FORWARD ]-----------------------+ || [B.2] FORWARD   ||
// ||   + - [ DOC: Pre-Header Fall-Down Safety & Real-Time Chunk Flush ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Tests each rung cleanly before streaming so a dead cloud link never breaks your active terminal.    : ||                 ||
// ||   : Systems : Delegates payload adaptation to Rank 3A, checks HTTP 2xx pre-flush, and flushes 4 KiB SSE chunks.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// RecordRungCooldown latches a bounded cooldown window on an upstream rung/model candidate.                         // | || [B.2] DOC_RRC   ||
func (p *ContinuityProxy) RecordRungCooldown(rungID, model string, code int, dur time.Duration) {                    // | || [B.2] FN_RRC    ||
    if p == nil || dur <= 0 {                                                                                        // | || [B.2] CHK_RRC   ||
        return                                                                                                       // | || [B.2] RET_RRC   ||
    }                                                                                                                // | || [B.2] END_RRC   ||
    key := rungID + "/" + model                                                                                      // | || [B.2] MK_KEY    ||
    rsn := fmt.Sprintf("HTTP %d", code)                                                                              // | || [B.2] MK_RSN    ||
    p.mu.Lock()                                                                                                      // | || [B.2] LK_RC     ||
    if p.cooldowns == nil {                                                                                          // | || [B.2] INIT_CD   ||
        p.cooldowns = map[string]rungCooldown{}                                                                      // | || [B.2] MK_CD     ||
    }                                                                                                                // | || [B.2] END_ICD   ||
    p.cooldowns[key] = rungCooldown{until: time.Now().Add(dur), reason: rsn}                                         // | || [B.2] PUT_CD    ||
    p.mu.Unlock()                                                                                                    // | || [B.2] UNL_RC    ||
}                                                                                                                    // | || [B.2] FN_RRCE   ||
                                                                                                                     // | || [B.2] SP_0A     ||
func (p *ContinuityProxy) clearRungCooldown(rungID, model string) {                                                  // | || [B.2] FN_CRC    ||
    key := rungID + "/" + model                                                                                      // | || [B.2] MK_CKEY   ||
    p.mu.Lock()                                                                                                      // | || [B.2] LK_CC     ||
    delete(p.cooldowns, key)                                                                                         // | || [B.2] DEL_CD    ||
    p.mu.Unlock()                                                                                                    // | || [B.2] UNL_CC    ||
}                                                                                                                    // | || [B.2] FN_CRCE   ||
                                                                                                                     // | || [B.2] SP_0A2    ||
func isTransientStatus(code int) bool {                                                                              // | || [B.2] FN_ITS    ||
    return code == http.StatusBadGateway || code == http.StatusServiceUnavailable ||                                 // | || [B.2] ITS_1     ||
        code == http.StatusGatewayTimeout || code == 529                                                             // | || [B.2] ITS_2     ||
}                                                                                                                    // | || [B.2] FN_ITSE   ||
                                                                                                                     // | || [B.2] SP_0B     ||
func (p *ContinuityProxy) checkRungCooldown(rungID, model string) (string, bool) {                                   // | || [B.2] FN_CHKCD  ||
    key := rungID + "/" + model                                                                                      // | || [B.2] MK_K2     ||
    now := time.Now()                                                                                                // | || [B.2] NOW_CD    ||
    p.mu.RLock()                                                                                                     // | || [B.2] RLK_CD    ||
    cd, ok := p.cooldowns[key]                                                                                       // | || [B.2] GET_CD    ||
    p.mu.RUnlock()                                                                                                   // | || [B.2] RUNL_CD   ||
    if !ok {                                                                                                         // | || [B.2] NO_CD     ||
        return "", false                                                                                             // | || [B.2] RET_NCD   ||
    }                                                                                                                // | || [B.2] END_NCD   ||
    rem := cd.until.Sub(now)                                                                                         // | || [B.2] REM_CD    ||
    if rem <= 0 {                                                                                                    // | || [B.2] EXP_CD    ||
        p.clearRungCooldown(rungID, model)                                                                           // | || [B.2] CLR_EXP   ||
        return "", false                                                                                             // | || [B.2] RET_EXP   ||
    }                                                                                                                // | || [B.2] END_EXP   ||
    sec := int(rem.Seconds()) + 1                                                                                    // | || [B.2] SEC_CD    ||
    return fmt.Sprintf("%s; %ds left", cd.reason, sec), true                                                         // | || [B.2] RET_ACD   ||
}                                                                                                                    // | || [B.2] FN_CHKCDE ||
                                                                                                                     // | || [B.2] SP_0C     ||
// ActiveCooldowns returns a human-readable snapshot of currently active provider cooldowns.                         // | || [B.2] DOC_ACD   ||
func (p *ContinuityProxy) ActiveCooldowns() map[string]string {                                                      // | || [B.2] FN_ACD    ||
    if p == nil {                                                                                                    // | || [B.2] CHK_PN    ||
        return nil                                                                                                   // | || [B.2] RET_PN    ||
    }                                                                                                                // | || [B.2] END_PN    ||
    now := time.Now()                                                                                                // | || [B.2] NOW_A     ||
    p.mu.RLock()                                                                                                     // | || [B.2] RLK_A     ||
    defer p.mu.RUnlock()                                                                                             // | || [B.2] RUNL_A    ||
    out := map[string]string{}                                                                                       // | || [B.2] MK_OUT    ||
    for k, cd := range p.cooldowns {                                                                                 // | || [B.2] LP_CD     ||
        if rem := cd.until.Sub(now); rem > 0 {                                                                       // | || [B.2] HIT_A     ||
            out[k] = fmt.Sprintf("%s (%ds left)", cd.reason, int(rem.Seconds())+1)                                   // | || [B.2] SET_A     ||
        }                                                                                                            // | || [B.2] END_HA    ||
    }                                                                                                                // | || [B.2] END_LCD   ||
    if len(out) == 0 {                                                                                               // | || [B.2] CHK_EM    ||
        return nil                                                                                                   // | || [B.2] RET_EM    ||
    }                                                                                                                // | || [B.2] END_EM    ||
    return out                                                                                                       // | || [B.2] RET_A     ||
}                                                                                                                    // | || [B.2] FN_ACDE   ||
                                                                                                                     // | || [B.2] SP_0D     ||
func (p *ContinuityProxy) forwardOpenAIRequest(                                                                      // | || [B.2] FN_FWD    ||
    ctx context.Context, client *http.Client, rung RungConfig,                                                       // | || [B.2] FWD_SIG1  ||
    targetModel, apiKey string, origReq map[string]any, mem MemorySnapshot,                                          // | || [B.2] FWD_SIG2  ||
) (*http.Response, CompactionReceipt, int, string) {                                                                 // | || [B.2] FWD_RET   ||
    ep := p.Ladder.Block2.EnvelopePolicy                                                                             // | || [B.2] GET_EP    ||
    payload, cRec, err := PrepareCorridorPayloadWithMemory(                                                          // | || [B.2] DO_PREP   ||
        rung, targetModel, origReq, mem, ep, p.Memory,                                                               // | || [B.2] DO_PREP2  ||
    )                                                                                                                // | || [B.2] DO_PREPE  ||
    if err != nil {                                                                                                  // | || [B.2] CHK_PR    ||
        return nil, cRec, 0, "payload adapt error"                                                                   // | || [B.2] RET_PR    ||
    }                                                                                                                // | || [B.2] END_PR    ||
    const projSlot = "{GOOGLE_CLOUD_PROJECT}"                                                                        // | || [B.2] PRJ_SLOT  ||
    endpointBase := strings.TrimRight(rung.BaseURL, "/")                                                             // | || [B.2] BASE_EP   ||
    if rung.Provider == "vertex_express" && strings.Contains(endpointBase, projSlot) {                               // | || [B.2] CHK_VTX   ||
        proj, ok := LookupEnvSecret(p.Paths.DotEnvPath, "GOOGLE_CLOUD_PROJECT")                                      // | || [B.2] LK_PRJ    ||
        if !ok {                                                                                                     // | || [B.2] NO_PRJ    ||
            return nil, cRec, 0, "GOOGLE_CLOUD_PROJECT unset"                                                        // | || [B.2] RET_NPRJ  ||
        }                                                                                                            // | || [B.2] END_NPRJ  ||
        endpointBase = strings.ReplaceAll(endpointBase, projSlot, proj)                                              // | || [B.2] SET_PRJ   ||
    }                                                                                                                // | || [B.2] END_VTX   ||
    endpoint := endpointBase + "/chat/completions"                                                                   // | || [B.2] MK_ENDP   ||
    req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(payload))                 // | || [B.2] MK_REQ    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_REQ   ||
        return nil, cRec, 0, "invalid upstream url"                                                                  // | || [B.2] RET_REQ   ||
    }                                                                                                                // | || [B.2] END_REQ   ||
    req.Header.Set("Content-Type", "application/json")                                                               // | || [B.2] SET_CT    ||
    if apiKey != "" {                                                                                                // | || [B.2] CHK_KEY   ||
        req.Header.Set("Authorization", "Bearer "+apiKey)                                                            // | || [B.2] SET_AUTH  ||
        // Google AI Studio AQ. Auth Keys require x-goog-api-key at the outer edge gateway                           // | || [B.2] WHY_G1    ||
        // alongside Authorization: Bearer at the inner /v1beta/openai compatibility handler.                        // | || [B.2] WHY_G2    ||
        if rung.Provider == "google_ai_studio" {                                                                     // | || [B.2] CHK_GAIS  ||
            req.Header.Set("x-goog-api-key", apiKey)                                                                 // | || [B.2] SET_XGG   ||
        }                                                                                                            // | || [B.2] END_GAIS  ||
    }                                                                                                                // | || [B.2] END_KEY   ||
    resp, err := client.Do(req)                                                                                      // | || [B.2] DO_HTTP   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_DO    ||
        return nil, cRec, 0, SanitizeUpstreamError(err.Error(), apiKey)                                              // | || [B.2] RET_DO    ||
    }                                                                                                                // | || [B.2] END_DO    ||
    if resp.StatusCode < 200 || resp.StatusCode >= 300 {                                                             // | || [B.2] CHK_2XX   ||
        rawErr, _ := io.ReadAll(io.LimitReader(resp.Body, 256))                                                      // | || [B.2] RD_ERR    ||
        _ = resp.Body.Close()                                                                                        // | || [B.2] CLS_ERR   ||
        snip := SanitizeUpstreamError(strings.TrimSpace(string(rawErr)), apiKey)                                     // | || [B.2] SCR_ERR   ||
        if snip == "" {                                                                                              // | || [B.2] CHK_SN    ||
            return nil, cRec, resp.StatusCode, fmt.Sprintf("HTTP %d", resp.StatusCode)                               // | || [B.2] RET_ST    ||
        }                                                                                                            // | || [B.2] END_SN    ||
        return nil, cRec, resp.StatusCode, fmt.Sprintf("HTTP %d (%s)", resp.StatusCode, snip)                        // | || [B.2] RET_STE   ||
    }                                                                                                                // | || [B.2] END_2XX   ||
    return resp, cRec, resp.StatusCode, ""                                                                           // | || [B.2] RET_OK    ||
}                                                                                                                    // | || [B.2] FN_FWDE   ||
                                                                                                                     // | || [B.2] SP_1      ||
func (p *ContinuityProxy) streamUpstreamSuccess(                                                                     // | || [B.2] FN_STR    ||
    w http.ResponseWriter, resp *http.Response, isStream bool,                                                       // | || [B.2] STR_SIG1  ||
    receipt RouteReceipt, reqMap map[string]any,                                                                     // | || [B.2] STR_SIG2  ||
) {                                                                                                                  // | || [B.2] STR_OPN   ||
    defer func() { _ = resp.Body.Close() }()                                                                         // | || [B.2] DEF_CLS   ||
    p.recordReceipt(receipt)                                                                                         // | || [B.2] REC_RT    ||
    ct := resp.Header.Get("Content-Type")                                                                            // | || [B.2] GET_CT    ||
    if ct == "" {                                                                                                    // | || [B.2] CHK_CT    ||
        if isStream {                                                                                                // | || [B.2] IS_SSE    ||
            ct = "text/event-stream"                                                                                 // | || [B.2] SET_SSE   ||
        } else {                                                                                                     // | || [B.2] IS_JSON   ||
            ct = "application/json"                                                                                  // | || [B.2] SET_JSON  ||
        }                                                                                                            // | || [B.2] END_SSE   ||
    }                                                                                                                // | || [B.2] END_CT    ||
    w.Header().Set("Content-Type", ct)                                                                               // | || [B.2] HDR_CT    ||
    w.Header().Set("X-Omni-Era-Rung", receipt.ActiveRungID)                                                          // | || [B.2] HDR_RNG   ||
    w.Header().Set("X-Omni-Era-Model", receipt.ModelUsed)                                                            // | || [B.2] HDR_MOD   ||
    w.Header().Set("X-Omni-Era-Location", receipt.ActiveLocation)                                                    // | || [B.2] HDR_LOC   ||
    if receipt.CorridorTier != "" {                                                                                  // | || [B.2] CHK_TR    ||
        w.Header().Set("X-Omni-Era-Tier", receipt.CorridorTier)                                                      // | || [B.2] HDR_TR    ||
    }                                                                                                                // | || [B.2] END_TR    ||
    if receipt.CompactionMode != "" {                                                                                // | || [B.2] CHK_CM    ||
        w.Header().Set("X-Omni-Era-Compaction", receipt.CompactionMode)                                              // | || [B.2] HDR_CM    ||
    }                                                                                                                // | || [B.2] END_CM    ||
    if receipt.FellDown {                                                                                            // | || [B.2] CHK_FD    ||
        w.Header().Set("X-Omni-Era-Fell-Down", "true")                                                               // | || [B.2] HDR_FD1   ||
    } else {                                                                                                         // | || [B.2] EL_FD     ||
        w.Header().Set("X-Omni-Era-Fell-Down", "false")                                                              // | || [B.2] HDR_FD0   ||
    }                                                                                                                // | || [B.2] END_FD    ||
    if isStream {                                                                                                    // | || [B.2] CHK_CC    ||
        w.Header().Set("Cache-Control", "no-cache")                                                                  // | || [B.2] HDR_CC    ||
    }                                                                                                                // | || [B.2] END_CC    ||
    w.WriteHeader(resp.StatusCode)                                                                                   // | || [B.2] WR_CODE   ||
    capBytes := copyFlushCapture(w, resp.Body, MaxLiveCaptureBytes)                                                  // | || [B.2] DO_CPY    ||
    _ = AppendLiveRouterTurn(p.Paths, receipt, reqMap, capBytes)                                                     // | || [B.2] TAP_TRN   ||
}                                                                                                                    // | || [B.2] FN_STRE   ||
                                                                                                                     // | || [B.2] SP_2      ||
func copyFlushCapture(w http.ResponseWriter, src io.Reader, maxCap int) []byte {                                     // | || [B.2] FN_CF     ||
    flusher, canFlush := w.(http.Flusher)                                                                            // | || [B.2] CHK_FL    ||
    buf := make([]byte, StreamFlushBufBytes)                                                                         // | || [B.2] MK_BUF    ||
    var capBuf bytes.Buffer                                                                                          // | || [B.2] MK_CAP    ||
    for {                                                                                                            // | || [B.2] LP_CPY    ||
        n, err := src.Read(buf)                                                                                      // | || [B.2] RD_BUF    ||
        if n > 0 {                                                                                                   // | || [B.2] CHK_N     ||
            _, _ = w.Write(buf[:n])                                                                                  // | || [B.2] WR_BUF    ||
            if canFlush {                                                                                            // | || [B.2] DO_FL     ||
                flusher.Flush()                                                                                      // | || [B.2] FLUSH     ||
            }                                                                                                        // | || [B.2] END_FL    ||
            if maxCap > 0 && capBuf.Len() < maxCap {                                                                 // | || [B.2] CHK_CAP   ||
                rem := maxCap - capBuf.Len()                                                                         // | || [B.2] GET_REM   ||
                if n < rem {                                                                                         // | || [B.2] CMP_REM   ||
                    rem = n                                                                                          // | || [B.2] SET_REM   ||
                }                                                                                                    // | || [B.2] END_REM   ||
                _, _ = capBuf.Write(buf[:rem])                                                                       // | || [B.2] WR_CAP    ||
            }                                                                                                        // | || [B.2] END_CAP   ||
        }                                                                                                            // | || [B.2] END_N     ||
        if err != nil {                                                                                              // | || [B.2] CHK_ERR   ||
            return capBuf.Bytes()                                                                                    // | || [B.2] RET_CF    ||
        }                                                                                                            // | || [B.2] END_ERR   ||
    }                                                                                                                // | || [B.2] END_LP    ||
}                                                                                                                    // | || [B.2] FN_CFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} HTTP Router Endpoints & Automatic Continuity Ladder Walk | Z=0 SERVER ]-----------------------+ || [B.3] SERVER    ||
// ||   + - [ DOC: /health, /v1/continuity, /v1/models, /v1/chat/completions & /api/chat ] - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Serves both OpenAI clients (OpenCode/Cline) and Ollama clients through one resilient local address. : ||                 ||
// ||   : Systems : Walks online rungs (dual-header AQ. Auth Keys) down to local Ollama while enforcing RAM guards.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// Handler mounts all ContinuityProxy HTTP routes onto an isolated stdlib ServeMux.                                  // | || [B.3] DOC_HND   ||
func (p *ContinuityProxy) Handler() http.Handler {                                                                   // | || [B.3] FN_HND    ||
    mux := http.NewServeMux()                                                                                        // | || [B.3] MK_MUX    ||
    mux.HandleFunc("/health", p.handleHealth)                                                                        // | || [B.3] R_HLT     ||
    mux.HandleFunc("/v1/continuity", p.handleContinuityHUD)                                                          // | || [B.3] R_HUD     ||
    mux.HandleFunc("/v1/memory/status", p.handleMemoryStatus)                                                        // | || [B.3] R_MST     ||
    mux.HandleFunc("/v1/memory/search", p.handleMemorySearch)                                                        // | || [B.3] R_MSR     ||
    mux.HandleFunc("/v1/memory/hot", p.handleMemoryHot)                                                              // | || [B.3] R_MHOT    ||
    mux.HandleFunc("/v1/memory/store", p.handleMemoryStore)                                                          // | || [B.3] R_MWR     ||
    mux.HandleFunc("/v1/cognition/status", p.handleCognitionStatus)                                                  // | || [B.3] R_COG     ||
    mux.HandleFunc("/v1/context/status", p.handleContextStatus)                                                      // | || [B.3] R_CTX     ||
    mux.HandleFunc("/v1/transcripts", p.handleTranscriptsStatus)                                                     // | || [B.3] R_TRN     ||
    mux.HandleFunc("/v1/models", p.handleModels)                                                                     // | || [B.3] R_MOD     ||
    mux.HandleFunc("/api/tags", p.handleOllamaTags)                                                                  // | || [B.3] R_TAG     ||
    mux.HandleFunc("/v1/chat/completions", p.handleOpenAIChat)                                                       // | || [B.3] R_OAI     ||
    mux.HandleFunc("/api/chat", p.handleOllamaChat)                                                                  // | || [B.3] R_OLL     ||
    mux.HandleFunc("/", p.handleRoot)                                                                                // | || [B.3] R_ROOT    ||
    return mux                                                                                                       // | || [B.3] RET_MUX   ||
}                                                                                                                    // | || [B.3] FN_HNDE   ||
                                                                                                                     // | || [B.3] SP_1      ||
func (p *ContinuityProxy) handleRoot(w http.ResponseWriter, r *http.Request) {                                       // | || [B.3] FN_RT     ||
    if r.URL.Path != "/" {                                                                                           // | || [B.3] CHK_404   ||
        http.NotFound(w, r)                                                                                          // | || [B.3] DO_404    ||
        return                                                                                                       // | || [B.3] RET_404   ||
    }                                                                                                                // | || [B.3] END_404   ||
    p.handleHealth(w, r)                                                                                             // | || [B.3] CALL_H    ||
}                                                                                                                    // | || [B.3] FN_RTE    ||
                                                                                                                     // | || [B.3] SP_2      ||
func (p *ContinuityProxy) handleHealth(w http.ResponseWriter, _ *http.Request) {                                     // | || [B.3] FN_HH     ||
    mem := ProbeMemoryGuard(p.MeminfoPath, p.Ladder.Block2.HardwareGuards)                                           // | || [B.3] PRB_M     ||
    gpu := ProbePassiveDGPU(p.GPUSysfsPath, p.Ladder.Block2.HardwareGuards)                                          // | || [B.3] PRB_G     ||
    writeJSON(w, http.StatusOK, map[string]any{                                                                      // | || [B.3] WR_H      ||
        "status":     "ok",                                                                                          // | || [B.3] H_ST      ||
        "service":    "omni-era",                                                                                    // | || [B.3] H_SV      ||
        "version":    EraVersion,                                                                                    // | || [B.3] H_VR      ||
        "memory":     mem,                                                                                           // | || [B.3] H_MEM     ||
        "gpu":        gpu,                                                                                           // | || [B.3] H_GPU     ||
        "last_route": p.getLastRoute(),                                                                              // | || [B.3] H_LR      ||
    })                                                                                                               // | || [B.3] END_WRH   ||
}                                                                                                                    // | || [B.3] FN_HHE    ||
                                                                                                                     // | || [B.3] SP_3      ||
func (p *ContinuityProxy) handleContinuityHUD(w http.ResponseWriter, r *http.Request) {                              // | || [B.3] FN_HUD    ||
    mem := ProbeMemoryGuard(p.MeminfoPath, p.Ladder.Block2.HardwareGuards)                                           // | || [B.3] HUD_M     ||
    gpu := ProbePassiveDGPU(p.GPUSysfsPath, p.Ladder.Block2.HardwareGuards)                                          // | || [B.3] HUD_G     ||
    tags := p.fetchLocalOllamaTags(r.Context())                                                                      // | || [B.3] HUD_T     ||
    hostCal, hasHost := ReadHostCalibration(p.Paths.AgentsDir)                                                       // | || [B.3] HUD_HC    ||
    payload := map[string]any{                                                                                       // | || [B.3] WR_HUD    ||
        "service":          "omni-era",                                                                              // | || [B.3] U_SV      ||
        "version":          EraVersion,                                                                              // | || [B.3] U_VR      ||
        "memory":           mem,                                                                                     // | || [B.3] U_MEM     ||
        "gpu":              gpu,                                                                                     // | || [B.3] U_GPU     ||
        "local_models":     tags,                                                                                    // | || [B.3] U_TAG     ||
        "tracks":           p.Ladder.Block3.Tracks,                                                                  // | || [B.3] U_TRK     ||
        "active_cooldowns": p.ActiveCooldowns(),                                                                     // | || [B.3] U_CLD     ||
        "last_route":       p.getLastRoute(),                                                                        // | || [B.3] U_LR      ||
    }                                                                                                                // | || [B.3] END_HUD   ||
    if hasHost {                                                                                                     // | || [B.3] CHK_HC    ||
        payload["host"] = hostCal                                                                                    // | || [B.3] U_HC      ||
    }                                                                                                                // | || [B.3] END_HC    ||
    writeJSON(w, http.StatusOK, payload)                                                                             // | || [B.3] SEND_HUD  ||
}                                                                                                                    // | || [B.3] FN_HUDE   ||
                                                                                                                     // | || [B.3] SP_4      ||
func (p *ContinuityProxy) handleModels(w http.ResponseWriter, r *http.Request) {                                     // | || [B.3] FN_MOD    ||
    now := time.Now().Unix()                                                                                         // | || [B.3] GET_TS    ||
    models := []map[string]any{                                                                                      // | || [B.3] MK_LIST   ||
        {"id": "silas-gemma", "object": "model", "created": now, "owned_by": "omni-era"},                            // | || [B.3] M_1       ||
        {"id": "silas-gemma-fast", "object": "model", "created": now, "owned_by": "omni-era"},                       // | || [B.3] M_1B      ||
        {"id": "silas-qwen", "object": "model", "created": now, "owned_by": "omni-era"},                             // | || [B.3] M_2       ||
        {"id": "silas-local-gemma4", "object": "model", "created": now, "owned_by": "omni-era"},                     // | || [B.3] M_3       ||
        {"id": "silas-local-qwen35", "object": "model", "created": now, "owned_by": "omni-era"},                     // | || [B.3] M_4       ||
    }                                                                                                                // | || [B.3] END_LST   ||
    for _, localName := range p.fetchLocalOllamaTags(r.Context()) {                                                  // | || [B.3] LP_LOC    ||
        models = append(models, map[string]any{                                                                      // | || [B.3] ADD_LOC   ||
            "id": localName, "object": "model", "created": now, "owned_by": "ollama-local",                          // | || [B.3] LOC_ITM   ||
        })                                                                                                           // | || [B.3] END_ADD   ||
    }                                                                                                                // | || [B.3] END_LP    ||
    writeJSON(w, http.StatusOK, map[string]any{"object": "list", "data": models})                                    // | || [B.3] WR_MOD    ||
}                                                                                                                    // | || [B.3] FN_MODE   ||
                                                                                                                     // | || [B.3] SP_5      ||
func (p *ContinuityProxy) handleOllamaTags(w http.ResponseWriter, r *http.Request) {                                 // | || [B.3] FN_OT     ||
    items := []map[string]any{                                                                                       // | || [B.3] MK_ITMS   ||
        {"name": "silas-gemma", "model": "silas-gemma"},                                                             // | || [B.3] T_1       ||
        {"name": "silas-gemma-fast", "model": "silas-gemma-fast"},                                                   // | || [B.3] T_1B      ||
        {"name": "silas-qwen", "model": "silas-qwen"},                                                               // | || [B.3] T_2       ||
        {"name": "silas-local-gemma4", "model": "silas-local-gemma4"},                                               // | || [B.3] T_3       ||
        {"name": "silas-local-qwen35", "model": "silas-local-qwen35"},                                               // | || [B.3] T_4       ||
    }                                                                                                                // | || [B.3] END_ITM   ||
    for _, localName := range p.fetchLocalOllamaTags(r.Context()) {                                                  // | || [B.3] LP_OT     ||
        items = append(items, map[string]any{"name": localName, "model": localName})                                 // | || [B.3] ADD_OT    ||
    }                                                                                                                // | || [B.3] END_LOT   ||
    writeJSON(w, http.StatusOK, map[string]any{"models": items})                                                     // | || [B.3] WR_OT     ||
}                                                                                                                    // | || [B.3] FN_OTE    ||
                                                                                                                     // | || [B.3] SP_5B     ||
func (p *ContinuityProxy) memoryStore() *MemoryStore {                                                               // | || [B.3] FN_MS     ||
    if p.Memory == nil {                                                                                             // | || [B.3] CHK_MS    ||
        p.Memory = LoadMemoryStore(p.Paths.MemoryDir)                                                                // | || [B.3] LD_MS     ||
    }                                                                                                                // | || [B.3] END_MS    ||
    return p.Memory                                                                                                  // | || [B.3] RET_MS    ||
}                                                                                                                    // | || [B.3] FN_MSE    ||
                                                                                                                     // | || [B.3] SP_5C     ||
func (p *ContinuityProxy) handleMemoryStatus(w http.ResponseWriter, _ *http.Request) {                               // | || [B.3] FN_HMST   ||
    writeJSON(w, http.StatusOK, p.memoryStore().Status())                                                            // | || [B.3] WR_HMST   ||
}                                                                                                                    // | || [B.3] FN_HMSTE  ||
                                                                                                                     // | || [B.3] SP_5D     ||
func (p *ContinuityProxy) handleMemorySearch(w http.ResponseWriter, r *http.Request) {                               // | || [B.3] FN_HMSR   ||
    q := r.URL.Query()                                                                                               // | || [B.3] GET_Q     ||
    lim, _ := strconv.Atoi(q.Get("limit"))                                                                           // | || [B.3] GET_LIM   ||
    hits := p.memoryStore().Search(q.Get("q"), q.Get("kind"), q.Get("tag"), lim)                                     // | || [B.3] DO_SRC    ||
    res := map[string]any{"query": q.Get("q"), "count": len(hits), "hits": hits}                                     // | || [B.3] MK_HMSR   ||
    writeJSON(w, http.StatusOK, res)                                                                                 // | || [B.3] WR_HMSR   ||
}                                                                                                                    // | || [B.3] FN_HMSRE  ||
                                                                                                                     // | || [B.3] SP_5DB    ||
func (p *ContinuityProxy) handleMemoryHot(w http.ResponseWriter, r *http.Request) {                                  // | || [B.3] FN_HMHT   ||
    q := r.URL.Query()                                                                                               // | || [B.3] GET_HQ    ||
    lim, _ := strconv.Atoi(q.Get("limit"))                                                                           // | || [B.3] GET_HL    ||
    rawInc := strings.ToLower(strings.TrimSpace(q.Get("include_corpus")))                                            // | || [B.3] GET_HIC   ||
    inc := rawInc != "0" && rawInc != "false"                                                                        // | || [B.3] SET_HIC   ||
    hits := p.memoryStore().Hot(lim, inc)                                                                            // | || [B.3] DO_HOT    ||
    writeJSON(w, http.StatusOK, map[string]any{"count": len(hits), "hits": hits})                                    // | || [B.3] WR_HMHT   ||
}                                                                                                                    // | || [B.3] FN_HMHTE  ||
                                                                                                                     // | || [B.3] SP_5DC    ||
func (p *ContinuityProxy) handleCognitionStatus(w http.ResponseWriter, _ *http.Request) {                            // | || [B.3] FN_HCS    ||
    ce := NewCognitionEngine(p.memoryStore(), p.Paths.RepoRoot, p.Paths.AgentsDir)                                   // | || [B.3] MK_CE     ||
    writeJSON(w, http.StatusOK, ce.Status())                                                                         // | || [B.3] WR_HCS    ||
}                                                                                                                    // | || [B.3] FN_HCSE   ||
                                                                                                                     // | || [B.3] SP_5DC2   ||
func (p *ContinuityProxy) handleContextStatus(w http.ResponseWriter, _ *http.Request) {                              // | || [B.3] FN_HCTX   ||
    cs := NewContextSyncEngine(p.Paths, p.memoryStore())                                                             // | || [B.3] MK_CS     ||
    st, err := cs.Sync("status", "", "", "", nil)                                                                    // | || [B.3] DO_CS     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_CS    ||
        writeJSON(w, http.StatusOK, map[string]any{"error": err.Error(), "t4_state": "0:AWAIT"})                     // | || [B.3] ERR_CS    ||
        return                                                                                                       // | || [B.3] RET_CS    ||
    }                                                                                                                // | || [B.3] END_CS    ||
    writeJSON(w, http.StatusOK, st)                                                                                  // | || [B.3] WR_HCTX   ||
}                                                                                                                    // | || [B.3] FN_HCTXE  ||
                                                                                                                     // | || [B.3] SP_5DD    ||
func (p *ContinuityProxy) handleTranscriptsStatus(w http.ResponseWriter, _ *http.Request) {                          // | || [B.3] FN_HTS    ||
    te := NewTranscriptEngine(p.Paths)                                                                               // | || [B.3] MK_TE     ||
    rep, err := te.SyncOpenCodeTranscripts(false)                                                                    // | || [B.3] DO_SYN    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_ERR   ||
        writeJSON(w, http.StatusOK, map[string]any{"transcripts_dir": p.Paths.TranscriptsDir,                        // | || [B.3] WR_ERR1   ||
            "error": err.Error(), "t4_state": "0:AWAIT"})                                                            // | || [B.3] WR_ERR2   ||
        return                                                                                                       // | || [B.3] RET_ERR   ||
    }                                                                                                                // | || [B.3] END_ERR   ||
    writeJSON(w, http.StatusOK, rep)                                                                                 // | || [B.3] WR_HTS    ||
}                                                                                                                    // | || [B.3] FN_HTSE   ||
                                                                                                                     // | || [B.3] SP_5E     ||
func (p *ContinuityProxy) handleMemoryStore(w http.ResponseWriter, r *http.Request) {                                // | || [B.3] FN_HMWR   ||
    if r.Method != http.MethodPost {                                                                                 // | || [B.3] CHK_MPST  ||
        http.Error(w, "method not allowed", http.StatusMethodNotAllowed)                                             // | || [B.3] RET_405   ||
        return                                                                                                       // | || [B.3] END_405   ||
    }                                                                                                                // | || [B.3] END_MPST  ||
    raw, err := io.ReadAll(io.LimitReader(r.Body, 64*1024))                                                          // | || [B.3] RD_MW     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_RMW   ||
        writeJSON(w, http.StatusBadRequest, openAIError("failed to read memory body"))                               // | || [B.3] ERR_RMW   ||
        return                                                                                                       // | || [B.3] RET_RMW   ||
    }                                                                                                                // | || [B.3] END_RMW   ||
    var in MemoryEntry                                                                                               // | || [B.3] VAR_IN    ||
    if json.Unmarshal(raw, &in) != nil {                                                                             // | || [B.3] PAR_IN    ||
        writeJSON(w, http.StatusBadRequest, openAIError("invalid memory entry json"))                                // | || [B.3] ERR_PIN   ||
        return                                                                                                       // | || [B.3] RET_PIN   ||
    }                                                                                                                // | || [B.3] END_PIN   ||
    st := p.memoryStore()                                                                                            // | || [B.3] GET_ST    ||
    saved, uErr := st.UpsertEntry(in)                                                                                // | || [B.3] DO_UP     ||
    if uErr != nil {                                                                                                 // | || [B.3] CHK_UP    ||
        writeJSON(w, http.StatusBadRequest, openAIError(uErr.Error()))                                               // | || [B.3] ERR_UP    ||
        return                                                                                                       // | || [B.3] RET_UP    ||
    }                                                                                                                // | || [B.3] END_UP    ||
    if sErr := st.SaveMemoryStore(); sErr != nil {                                                                   // | || [B.3] DO_SAV    ||
        writeJSON(w, http.StatusInternalServerError, openAIError(sErr.Error()))                                      // | || [B.3] ERR_SAV   ||
        return                                                                                                       // | || [B.3] RET_SAV   ||
    }                                                                                                                // | || [B.3] END_SAV   ||
    writeJSON(w, http.StatusOK, map[string]any{"stored": true, "entry": saved})                                      // | || [B.3] WR_HMWR   ||
}                                                                                                                    // | || [B.3] FN_HMWRE  ||
                                                                                                                     // | || [B.3] SP_6      ||
func (p *ContinuityProxy) handleOpenAIChat(w http.ResponseWriter, r *http.Request) {                                 // | || [B.3] FN_OAI    ||
    if r.Method != http.MethodPost {                                                                                 // | || [B.3] CHK_POST  ||
        http.Error(w, "method not allowed", http.StatusMethodNotAllowed)                                             // | || [B.3] RET_405   ||
        return                                                                                                       // | || [B.3] END_405   ||
    }                                                                                                                // | || [B.3] END_PST   ||
    rawBody, err := io.ReadAll(io.LimitReader(r.Body, MaxProxyRequestBytes))                                         // | || [B.3] RD_BDY    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_RD    ||
        writeJSON(w, http.StatusBadRequest, openAIError("failed to read request body"))                              // | || [B.3] ERR_RD    ||
        return                                                                                                       // | || [B.3] RET_RD    ||
    }                                                                                                                // | || [B.3] END_RD    ||
    var reqMap map[string]any                                                                                        // | || [B.3] VAR_MAP   ||
    if err := json.Unmarshal(rawBody, &reqMap); err != nil {                                                         // | || [B.3] UNM_REQ   ||
        writeJSON(w, http.StatusBadRequest, openAIError("invalid JSON request payload"))                             // | || [B.3] ERR_UNM   ||
        return                                                                                                       // | || [B.3] RET_UNM   ||
    }                                                                                                                // | || [B.3] END_UNM   ||
    reqModel, _ := reqMap["model"].(string)                                                                          // | || [B.3] GET_MOD   ||
    reqModel = strings.TrimSpace(reqModel)                                                                           // | || [B.3] TRM_MOD   ||
    isStream, _ := reqMap["stream"].(bool)                                                                           // | || [B.3] GET_STR   ||
    trackName, rungs := p.SelectRungs(reqModel)                                                                      // | || [B.3] SEL_RNG   ||
    mem := ProbeMemoryCorridor(                                                                                      // | || [B.3] PRB_MEM   ||
        p.MeminfoPath, p.Ladder.Block2.HardwareGuards, p.Ladder.Block2.EnvelopePolicy,                               // | || [B.3] PRB_MEM2  ||
    )                                                                                                                // | || [B.3] PRB_MEME  ||
    localTags := p.fetchLocalOllamaTagsMap(r.Context())                                                              // | || [B.3] GET_TAG   ||
    var notes []string                                                                                               // | || [B.3] VAR_NOT   ||
    attemptedOnline := false                                                                                         // | || [B.3] VAR_ONL   ||
    for rIdx, rung := range rungs {                                                                                  // | || [B.3] LP_RNG    ||
        if rung.Location == "online" {                                                                               // | || [B.3] IS_ONL    ||
            apiKey, ok := LookupEnvSecret(p.Paths.DotEnvPath, rung.APIKeyEnv)                                        // | || [B.3] LK_KEY    ||
            if !ok {                                                                                                 // | || [B.3] NO_KEY    ||
                notes = append(notes, fmt.Sprintf("skip %s (%s unset)", rung.ID, rung.APIKeyEnv))                    // | || [B.3] NOT_NK    ||
                continue                                                                                             // | || [B.3] CNT_NK    ||
            }                                                                                                        // | || [B.3] END_NK    ||
            attemptedOnline = true                                                                                   // | || [B.3] SET_ONL   ||
            cands := CandidateModels(rung)                                                                           // | || [B.3] GET_CND   ||
            for cIdx, cand := range cands {                                                                          // | || [B.3] LP_OCND   ||
                hasFallback := rIdx < len(rungs)-1 || cIdx < len(cands)-1                                            // | || [B.3] CHK_FB    ||
                if hasFallback {                                                                                     // | || [B.3] DO_CLD    ||
                    if cdWhy, cooling := p.checkRungCooldown(rung.ID, cand); cooling {                               // | || [B.3] HIT_CLD   ||
                        cdNote := fmt.Sprintf("cooldown %s/%s (%s)", rung.ID, cand, cdWhy)                           // | || [B.3] NOT_CL1   ||
                        notes = append(notes, cdNote)                                                                // | || [B.3] NOT_CLD   ||
                        continue                                                                                     // | || [B.3] SKP_CLD   ||
                    }                                                                                                // | || [B.3] END_HCD   ||
                }                                                                                                    // | || [B.3] END_CLD   ||
                resp, cRec, statusCode, why := p.forwardOpenAIRequest(                                               // | || [B.3] FWD_ONL   ||
                    r.Context(), p.OnlineClient, rung, cand, apiKey, reqMap, mem,                                    // | || [B.3] FWD_ONL2  ||
                )                                                                                                    // | || [B.3] FWD_ONLE  ||
                if resp != nil {                                                                                     // | || [B.3] HIT_ONL   ||
                    p.clearRungCooldown(rung.ID, cand)                                                               // | || [B.3] CLR_CD    ||
                    p.streamUpstreamSuccess(w, resp, isStream, RouteReceipt{                                         // | || [B.3] STR_ONL   ||
                        TimestampUTC:    time.Now().UTC().Format(time.RFC3339),                                      // | || [B.3] O_TS      ||
                        RequestedModel:  reqModel,                                                                   // | || [B.3] O_REQ     ||
                        ResolvedTrack:   trackName,                                                                  // | || [B.3] O_TRK     ||
                        ActiveRungID:    rung.ID,                                                                    // | || [B.3] O_ID      ||
                        ActiveLocation:  "online",                                                                   // | || [B.3] O_LOC     ||
                        ModelUsed:       cand,                                                                       // | || [B.3] O_MOD     ||
                        FellDown:        len(notes) > 0,                                                             // | || [B.3] O_FD      ||
                        FallDownNotes:   notes,                                                                      // | || [B.3] O_NOT     ||
                        MemAvailableMB:  mem.MemAvailableMB,                                                         // | || [B.3] O_MEM     ||
                        ClampedLocalCtx: mem.RecommendedCtx,                                                         // | || [B.3] O_CTX     ||
                        CorridorTier:    cRec.Tier,                                                                  // | || [B.3] O_TIER    ||
                        CompactionMode:  cRec.Mode,                                                                  // | || [B.3] O_CMP     ||
                        T4State:         "+1:PROCEED",                                                               // | || [B.3] O_T4      ||
                    }, reqMap)                                                                                       // | || [B.3] END_SO    ||
                    return                                                                                           // | || [B.3] RET_ONL   ||
                }                                                                                                    // | || [B.3] END_HON   ||
                if statusCode == http.StatusTooManyRequests {                                                        // | || [B.3] CD_429    ||
                    dur := time.Duration(DefaultQuotaCooldownSec) * time.Second                                      // | || [B.3] D_429     ||
                    p.RecordRungCooldown(rung.ID, cand, statusCode, dur)                                             // | || [B.3] L_429     ||
                } else if isTransientStatus(statusCode) {                                                            // | || [B.3] CD_5XX    ||
                    dur := time.Duration(DefaultTransientCooldownSec) * time.Second                                  // | || [B.3] D_5XX     ||
                    p.RecordRungCooldown(rung.ID, cand, statusCode, dur)                                             // | || [B.3] L_5XX     ||
                }                                                                                                    // | || [B.3] END_CD    ||
                notes = append(notes, fmt.Sprintf("fall-down %s/%s: %s", rung.ID, cand, why))                        // | || [B.3] ADD_FDN   ||
            }                                                                                                        // | || [B.3] END_OCN   ||
            continue                                                                                                 // | || [B.3] CNT_ONL   ||
        }                                                                                                            // | || [B.3] END_ONL   ||
        for _, cand := range ResolveLocalCandidates(rung, localTags) {                                               // | || [B.3] LP_LCND   ||
            resp, cRec, _, why := p.forwardOpenAIRequest(                                                            // | || [B.3] FWD_LOC   ||
                r.Context(), p.LocalClient, rung, cand, "", reqMap, mem,                                             // | || [B.3] FWD_LOC2  ||
            )                                                                                                        // | || [B.3] FWD_LOCE  ||
            if resp != nil {                                                                                         // | || [B.3] HIT_LOC   ||
                fellDown := attemptedOnline || len(notes) > 0                                                        // | || [B.3] SET_LFD   ||
                t4 := "+1:PROCEED"                                                                                   // | || [B.3] SET_LT4   ||
                if fellDown {                                                                                        // | || [B.3] CHK_LFD   ||
                    t4 = "0:CATCH"                                                                                   // | || [B.3] SET_CAT   ||
                }                                                                                                    // | || [B.3] END_LFD   ||
                p.streamUpstreamSuccess(w, resp, isStream, RouteReceipt{                                             // | || [B.3] STR_LOC   ||
                    TimestampUTC:    time.Now().UTC().Format(time.RFC3339),                                          // | || [B.3] L_TS      ||
                    RequestedModel:  reqModel,                                                                       // | || [B.3] L_REQ     ||
                    ResolvedTrack:   trackName,                                                                      // | || [B.3] L_TRK     ||
                    ActiveRungID:    rung.ID,                                                                        // | || [B.3] L_ID      ||
                    ActiveLocation:  "local",                                                                        // | || [B.3] L_LOC     ||
                    ModelUsed:       cand,                                                                           // | || [B.3] L_MOD     ||
                    FellDown:        fellDown,                                                                       // | || [B.3] L_FD      ||
                    FallDownNotes:   notes,                                                                          // | || [B.3] L_NOT     ||
                    MemAvailableMB:  mem.MemAvailableMB,                                                             // | || [B.3] L_MEM     ||
                    ClampedLocalCtx: mem.RecommendedCtx,                                                             // | || [B.3] L_CTX     ||
                    CorridorTier:    cRec.Tier,                                                                      // | || [B.3] L_TIER    ||
                    CompactionMode:  cRec.Mode,                                                                      // | || [B.3] L_CMP     ||
                    T4State:         t4,                                                                             // | || [B.3] L_T4      ||
                }, reqMap)                                                                                           // | || [B.3] END_SL    ||
                return                                                                                               // | || [B.3] RET_LOC   ||
            }                                                                                                        // | || [B.3] END_HL    ||
            notes = append(notes, fmt.Sprintf("local-miss %s/%s: %s", rung.ID, cand, why))                           // | || [B.3] ADD_LM    ||
        }                                                                                                            // | || [B.3] END_LCN   ||
    }                                                                                                                // | || [B.3] END_LR    ||
    p.recordReceipt(RouteReceipt{                                                                                    // | || [B.3] REC_EXH   ||
        TimestampUTC:    time.Now().UTC().Format(time.RFC3339),                                                      // | || [B.3] E_TS      ||
        RequestedModel:  reqModel,                                                                                   // | || [B.3] E_REQ     ||
        ResolvedTrack:   trackName,                                                                                  // | || [B.3] E_TRK     ||
        ActiveRungID:    "exhausted",                                                                                // | || [B.3] E_ID      ||
        ActiveLocation:  "none",                                                                                     // | || [B.3] E_LOC     ||
        FellDown:        true,                                                                                       // | || [B.3] E_FD      ||
        FallDownNotes:   notes,                                                                                      // | || [B.3] E_NOT     ||
        MemAvailableMB:  mem.MemAvailableMB,                                                                         // | || [B.3] E_MEM     ||
        ClampedLocalCtx: mem.RecommendedCtx,                                                                         // | || [B.3] E_CTX     ||
        T4State:         "-1:ROLLBACK",                                                                              // | || [B.3] E_T4      ||
    })                                                                                                               // | || [B.3] END_EXH   ||
    exhMsg := "all continuity rungs exhausted: " + strings.Join(notes, "; ")                                         // | || [B.3] MSG_502   ||
    writeJSON(w, http.StatusBadGateway, openAIError(exhMsg))                                                         // | || [B.3] WR_502    ||
}                                                                                                                    // | || [B.3] FN_OAIE   ||
                                                                                                                     // | || [B.3] SP_7      ||
func (p *ContinuityProxy) handleOllamaChat(w http.ResponseWriter, r *http.Request) {                                 // | || [B.3] FN_OC     ||
    if r.Method != http.MethodPost {                                                                                 // | || [B.3] OC_POST   ||
        http.Error(w, "method not allowed", http.StatusMethodNotAllowed)                                             // | || [B.3] OC_405    ||
        return                                                                                                       // | || [B.3] OC_R405   ||
    }                                                                                                                // | || [B.3] OC_ENDP   ||
    rawBody, err := io.ReadAll(io.LimitReader(r.Body, MaxProxyRequestBytes))                                         // | || [B.3] OC_RD     ||
    if err != nil {                                                                                                  // | || [B.3] OC_CRD    ||
        writeJSON(w, http.StatusBadRequest, map[string]string{"error": "read body failed"})                          // | || [B.3] OC_ERD    ||
        return                                                                                                       // | || [B.3] OC_RRD    ||
    }                                                                                                                // | || [B.3] OC_ECRD   ||
    var reqMap map[string]any                                                                                        // | || [B.3] OC_MAP    ||
    if err := json.Unmarshal(rawBody, &reqMap); err != nil {                                                         // | || [B.3] OC_UNM    ||
        writeJSON(w, http.StatusBadRequest, map[string]string{"error": "invalid json"})                              // | || [B.3] OC_EUNM   ||
        return                                                                                                       // | || [B.3] OC_RUNM   ||
    }                                                                                                                // | || [B.3] OC_EUN    ||
    mem := ProbeMemoryCorridor(                                                                                      // | || [B.3] OC_MEM    ||
        p.MeminfoPath, p.Ladder.Block2.HardwareGuards, p.Ladder.Block2.EnvelopePolicy,                               // | || [B.3] OC_MEM2   ||
    )                                                                                                                // | || [B.3] OC_MEME   ||
    modelName, _ := reqMap["model"].(string)                                                                         // | || [B.3] OC_MOD    ||
    resolved := ResolveNativeOllamaModel(modelName, p.fetchLocalOllamaTagsMap(r.Context()))                          // | || [B.3] OC_RES    ||
    reqMap["model"] = resolved                                                                                       // | || [B.3] OC_SETM   ||
    opts, _ := reqMap["options"].(map[string]any)                                                                    // | || [B.3] OC_OPT    ||
    if opts == nil {                                                                                                 // | || [B.3] OC_NOPT   ||
        opts = map[string]any{}                                                                                      // | || [B.3] OC_MOPT   ||
    }                                                                                                                // | || [B.3] OC_ENOP   ||
    curCtx, ok := opts["num_ctx"].(float64)                                                                          // | || [B.3] GET_CTX   ||
    if !ok || int(curCtx) > mem.RecommendedCtx || curCtx <= 0 {                                                      // | || [B.3] OC_CLMP   ||
        opts["num_ctx"] = mem.RecommendedCtx                                                                         // | || [B.3] OC_SCTX   ||
    }                                                                                                                // | || [B.3] OC_ECMP   ||
    reqMap["options"] = opts                                                                                         // | || [B.3] OC_SOPT   ||
    encoded, err := json.Marshal(reqMap)                                                                             // | || [B.3] OC_MAR    ||
    if err != nil {                                                                                                  // | || [B.3] OC_EMAR   ||
        writeJSON(w, http.StatusInternalServerError, map[string]string{"error": "encode failed"})                    // | || [B.3] OC_500    ||
        return                                                                                                       // | || [B.3] OC_R500   ||
    }                                                                                                                // | || [B.3] OC_EEMR   ||
    url := strings.TrimRight(p.ollamaBaseURL(), "/") + "/api/chat"                                                   // | || [B.3] OC_URL    ||
    bodyRdr := bytes.NewReader(encoded)                                                                              // | || [B.3] OC_BRDR   ||
    upReq, err := http.NewRequestWithContext(r.Context(), http.MethodPost, url, bodyRdr)                             // | || [B.3] OC_REQ    ||
    if err != nil {                                                                                                  // | || [B.3] OC_EREQ   ||
        writeJSON(w, http.StatusBadGateway, map[string]string{"error": err.Error()})                                 // | || [B.3] OC_502A   ||
        return                                                                                                       // | || [B.3] OC_R502   ||
    }                                                                                                                // | || [B.3] OC_EERQ   ||
    upReq.Header.Set("Content-Type", "application/json")                                                             // | || [B.3] OC_CT     ||
    resp, err := p.LocalClient.Do(upReq)                                                                             // | || [B.3] OC_DO     ||
    if err != nil {                                                                                                  // | || [B.3] OC_EDO    ||
        errMsg := "local ollama unreachable: " + err.Error()                                                         // | || [B.3] OC_EMSG   ||
        writeJSON(w, http.StatusBadGateway, map[string]string{"error": errMsg})                                      // | || [B.3] OC_502B   ||
        return                                                                                                       // | || [B.3] OC_R502B  ||
    }                                                                                                                // | || [B.3] OC_EEDO   ||
    defer func() { _ = resp.Body.Close() }()                                                                         // | || [B.3] OC_CLS    ||
    if ct := resp.Header.Get("Content-Type"); ct != "" {                                                             // | || [B.3] OC_HCT    ||
        w.Header().Set("Content-Type", ct)                                                                           // | || [B.3] OC_SHCT   ||
    }                                                                                                                // | || [B.3] OC_EHCT   ||
    w.Header().Set("X-Omni-Era-Rung", "local_ollama_native")                                                         // | || [B.3] OC_HRNG   ||
    w.Header().Set("X-Omni-Era-Model", resolved)                                                                     // | || [B.3] OC_HMOD   ||
    w.WriteHeader(resp.StatusCode)                                                                                   // | || [B.3] OC_WST    ||
    capBytes := copyFlushCapture(w, resp.Body, MaxLiveCaptureBytes)                                                  // | || [B.3] OC_CPY    ||
    locRec := RouteReceipt{ActiveRungID: "local_ollama_native", ActiveLocation: "local",                             // | || [B.3] OC_TAP1   ||
        ModelUsed: resolved, CorridorTier: mem.ActiveTier}                                                           // | || [B.3] OC_TAP2   ||
    _ = AppendLiveRouterTurn(p.Paths, locRec, reqMap, capBytes)                                                      // | || [B.3] OC_TAP3   ||
}                                                                                                                    // | || [B.3] FN_OCE    ||
                                                                                                                     // | || [B.3] SP_8      ||
func (p *ContinuityProxy) recordReceipt(rec RouteReceipt) {                                                          // | || [B.3] FN_RR     ||
    p.mu.Lock()                                                                                                      // | || [B.3] RR_LK     ||
    cp := rec                                                                                                        // | || [B.3] RR_CP     ||
    p.lastRoute = &cp                                                                                                // | || [B.3] RR_SET    ||
    p.mu.Unlock()                                                                                                    // | || [B.3] RR_UNLK   ||
    RecordRouteFlight(p.Paths.StateDir, rec)                                                                         // | || [B.3] RR_DISK   ||
}                                                                                                                    // | || [B.3] FN_RRE    ||
                                                                                                                     // | || [B.3] SP_9      ||
func (p *ContinuityProxy) getLastRoute() *RouteReceipt {                                                             // | || [B.3] FN_GLR    ||
    p.mu.RLock()                                                                                                     // | || [B.3] GLR_LK    ||
    defer p.mu.RUnlock()                                                                                             // | || [B.3] GLR_UNL   ||
    if p.lastRoute == nil {                                                                                          // | || [B.3] GLR_NIL   ||
        return nil                                                                                                   // | || [B.3] GLR_RN    ||
    }                                                                                                                // | || [B.3] GLR_EN    ||
    cp := *p.lastRoute                                                                                               // | || [B.3] GLR_CP    ||
    return &cp                                                                                                       // | || [B.3] GLR_RET   ||
}                                                                                                                    // | || [B.3] FN_GLRE   ||
                                                                                                                     // | || [B.3] SP_10     ||
func (p *ContinuityProxy) ollamaBaseURL() string {                                                                   // | || [B.3] FN_OBU    ||
    if u := strings.TrimSpace(p.Ladder.Block2.RouterDefaults.OllamaBaseURL); u != "" {                               // | || [B.3] OBU_CHK   ||
        return u                                                                                                     // | || [B.3] OBU_RET   ||
    }                                                                                                                // | || [B.3] OBU_END   ||
    return DefaultOllamaBaseURL                                                                                      // | || [B.3] OBU_DEF   ||
}                                                                                                                    // | || [B.3] FN_OBUE   ||
                                                                                                                     // | || [B.3] SP_11     ||
func (p *ContinuityProxy) fetchLocalOllamaTags(ctx context.Context) []string {                                       // | || [B.3] FN_FLT    ||
    return p.TagCache.FetchTags(ctx, p.LocalClient, p.ollamaBaseURL())                                               // | || [B.3] FLT_RET   ||
}                                                                                                                    // | || [B.3] FN_FLTE   ||
                                                                                                                     // | || [B.3] SP_12     ||
func (p *ContinuityProxy) fetchLocalOllamaTagsMap(ctx context.Context) map[string]bool {                             // | || [B.3] FN_FLTM   ||
    return p.TagCache.FetchTagsMap(ctx, p.LocalClient, p.ollamaBaseURL())                                            // | || [B.3] FLTM_R    ||
}                                                                                                                    // | || [B.3] FN_FLTME  ||
                                                                                                                     // | || [B.3] SP_13     ||
func openAIError(message string) map[string]any {                                                                    // | || [B.3] FN_OERR   ||
    inner := map[string]any{"message": message, "type": "omni_era_continuity_error"}                                 // | || [B.3] OERR_IN   ||
    return map[string]any{"error": inner}                                                                            // | || [B.3] OERR_R    ||
}                                                                                                                    // | || [B.3] FN_OERRE  ||
                                                                                                                     // | || [B.3] SP_14     ||
func writeJSON(w http.ResponseWriter, code int, payload any) {                                                       // | || [B.3] FN_WJ     ||
    w.Header().Set("Content-Type", "application/json")                                                               // | || [B.3] WJ_CT     ||
    w.WriteHeader(code)                                                                                              // | || [B.3] WJ_ST     ||
    _ = json.NewEncoder(w).Encode(payload)                                                                           // | || [B.3] WJ_ENC    ||
}                                                                                                                    // | || [B.3] FN_WJE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Routes AI traffic smoothly online first and falls down to local models if offline.     : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Encapsulates all HTTP continuity endpoints, fall-down walking, and SSE  : || [B.4] ENGINE    ||
// ||   :   flushing cleanly above Rank-3A wire adapters with zero external modules or CGO dependencies.                : ||                 ||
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
// || | - [A.1] [VERIFY]   Bounds Calipers       : `VerifyProxyCalipers()` pins Rev 5, width ladder & 32 MiB cap.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `ProxyBoundsProbe()` & `PreflightProxy()` verify rung filtering.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : `ProxyTriadGate()` enforces +1 / 0 / -1 / NULL-HALT T4 interlock.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   External Test Spec    : `tests/unit/era_test.go` (`go test -race`) & `@audit_contract`.      | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification Helper | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
// VerifyProxyCalipers returns true iff all immutable proxy bounds remain consistent.                                // | || [A.1] DOC_CAL   ||
func VerifyProxyCalipers() bool {                                                                                    // | || [A.1] FN_CAL    ||
    return ProxyInterfaceRev == 5 &&                                                                                 // | || [A.1] REV_PIN   ||
        (ProxyWordMinBits/2) == ProxyTritMinLanes &&                                                                 // | || [A.1] LAD_MIN   ||
        (ProxyTritMaxLanes*2) == ProxyWordMaxBits &&                                                                 // | || [A.1] LAD_MAX   ||
        ProxyFallbackMinCap > 0 &&                                                                                   // | || [A.1] ENV_NZ    ||
        ProxyFallbackMinCap <= ProxyIdealCap &&                                                                      // | || [A.1] ENV_MID   ||
        ProxyIdealCap <= ProxyMaxCap &&                                                                              // | || [A.1] ENV_HI    ||
        MaxProxyRequestBytes == 32*1024*1024 &&                                                                      // | || [A.1] REQ_PIN   ||
        StreamFlushBufBytes == 4096                                                                                // ==| || [A.1] BUF_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Proxy Self-Audit | Z=0 RUNTIME PROBE ]--------------------------------------+ || [A.2] AUDIT     ||
// ProxyBoundsProbe verifies caller capacity lies inside [ProxyFallbackMinCap ..= ProxyMaxCap].                      // | || [A.2] DOC_BP    ||
func ProxyBoundsProbe(capVal uint32) EraStatus {                                                                     // | || [A.2] BOUNDS    ||
    if capVal < ProxyFallbackMinCap || capVal > ProxyMaxCap {                                                        // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
                                                                                                                     // | || [A.2] SP_1      ||
// PreflightProxy verifies calipers, strict local-rung filtering, and Rank-3A adapter readiness.                     // | || [A.2] DOC_SA    ||
func PreflightProxy() error {                                                                                        // | || [A.2] SELF      ||
    if !VerifyProxyCalipers() {                                                                                      // | || [A.2] CAL_CHK   ||
        return errors.New("proxy preflight failed: static caliper bounds drifted")                                   // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    if err := PreflightProxyAdapt(); err != nil {                                                                    // | || [A.2] ADP_CHK   ||
        return err                                                                                                   // | || [A.2] ADP_ERR   ||
    }                                                                                                                // | || [A.2] ADP_END   ||
    sample := []RungConfig{{ID: "c1", Location: "online"}, {ID: "l1", Location: "local"}}                            // | || [A.2] FLR_IN    ||
    localOnly := FilterLocalRungs(sample)                                                                            // | || [A.2] FLR_TST   ||
    if len(localOnly) != 1 || localOnly[0].ID != "l1" {                                                              // | || [A.2] CHK_FLR   ||
        return errors.New("proxy preflight failed: strict local rung filter drifted")                                // | || [A.2] ERR_FLR   ||
    }                                                                                                                // | || [A.2] END_FLR   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// ProxyTriadGate gates HTTP handler construction through PreflightProxy and ladder validation.                      // | || [A.3] DOC_TG    ||
func ProxyTriadGate(p *ContinuityProxy) EraStatus {                                                                  // | || [A.3] TRIAD_FN  ||
    if PreflightProxy() != nil {                                                                                     // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if p == nil {                                                                                                    // | || [A.3] NIL_CHK   ||
        return StatusAwait                                                                                           // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if ValidateLadderDoc(p.Ladder) != nil {                                                                          // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on validated proxy or Await (0) on nil standby.              : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects invalid ContinuityProxy ladders cleanly with StatusRollback (-1).         : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : PreflightProxy or Rank-3A adapter failure traps closed cleanly with Halt (-2).    : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Bench & Audit Contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | Validate external tests cleanly under `tests/unit/era_test.go` via `go test -count=1 -race ./tests/...`:        | || [A.4] TEST_CMD  ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms online-to-offline switching works smoothly before serving live chat traffic.  : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Chains Rank-3A adapter preflight and httptest mock fall-down suites     : || [A.4] ENGINE    ||
// ||   :   under `-race` before AUDIT --> CLOSING clears Block 5 handler exposure.                                     : ||                 ||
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
// || | - [C.1] [EXEC] Exec Procedures & Entry   : `ExecuteProxyHandler()` gating `Handler()` behind `ProxyTriadGate`.  | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status        : `IsProxyReady()`, `ProxyStatusLabel()` ("READY" / "UNAVAILABLE").     | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch Positions   : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & batons.    | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal & WHY      : `ProxyModuleID` + Dual-Audience WHY + `@closing_contract`.           | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key (Triadic)        : Derived `@scripture_third_key` (`open:WEB`) in SANCTUARY.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Live Audit-Gated HTTP Handler Exposure | Z=0 EXEC ]---------------------------------------------+ || [C.1] EXEC      ||
// ExecuteProxyHandler gates ContinuityProxy.Handler() through Block 4 ProxyTriadGate cleanly.                       // | || [C.1] DOC_EX    ||
func ExecuteProxyHandler(p *ContinuityProxy) (http.Handler, error) {                                                 // | || [C.1] FN_EX     ||
    st := ProxyTriadGate(p)                                                                                          // | || [C.1] EX_GATE   ||
    if st != StatusProceed {                                                                                         // | || [C.1] EX_OKCHK  ||
        return nil, ErrProxyNotReady                                                                                 // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return p.Handler(), nil                                                                                          // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsProxyReady returns true when PreflightProxy() passes cleanly.                                                   // | || [C.2] DOC_RDY   ||
func IsProxyReady() bool {                                                                                           // | || [C.2] FN_RDY    ||
    return PreflightProxy() == nil                                                                                   // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] FN_RDYE   ||
                                                                                                                     // | || [C.2] SP_1      ||
// ProxyStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                            // | || [C.2] DOC_STS   ||
func ProxyStatusLabel() string {                                                                                     // | || [C.2] FN_STS    ||
    if IsProxyReady() {                                                                                              // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Primary online or local rung answered 200 OK with clean X-Omni-Era-* telemetry )    | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Online rung unavailable; automatic fall-down delivered 200 OK via local Ollama )    | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( All online and local rungs exhausted or invalid ladder rejected with HTTP 502 )     | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( PreflightProxy caliper or adapter sanitizer failure locks handler gate closed )     | || [C.3] POS_4     ||
// || | - batons   : era/cli.go | http://127.0.0.1:11435 | OpenCode v2.6 | Cline | tests/unit/era_test.go               | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// ProxyModuleID publishes the dot-separated module identity matching Block 1 @id.                                   // | || [C.4] DOC_ID    ||
const ProxyModuleID string = "omnicode.open_source_era.era.proxy"                                                    // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Exposes one dependable local server URL that stays alive online and offline.           : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Hosts ExecuteProxyHandler, IsProxyReady, ProxyStatusLabel & ModuleID.    : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Genesis 16:15 (open:WEB) [C1.153[0++--]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "Hagar bore a son for Abram. Abram called the name of his son, whom Hagar bore, Ishmael."                   : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C76.28[-0--0] + [C30.54[-+---] -> [C1.153[0++--]]                                          : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
