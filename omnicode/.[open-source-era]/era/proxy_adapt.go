// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | OPEN-SOURCE-ERA WIRE ADAPTER & CACHE (Option A 143+1 LF = 144 B Go)   | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | RANK 3A UPSTREAM PAYLOAD ADAPTER, 2S TAG CACHE & FLIGHT RECORDER (0-DEP GO) ]===============+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          omnicode/.[open-source-era]/era/proxy_adapt.go                                                   | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.open_source_era.era.proxy_adapt                                                         | ||                 ||
// || | @group         omnicode.open_source_era                                                                         | ||                 ||
// || | @layer         Workspace Bridge Rank 3A - Upstream Payload Adapter, Tag Cache & Redacted Route Flight Recorder  | ||                 ||
// || | @archetype     operational | wire_adapter                                                                       | ||                 ||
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
// || | @role          Adapt OpenAI/Multimodal Payloads, Cache Local Ollama Tags (2s TTL) & Record Redacted Routes      | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | sync.RWMutex race-safe                       | ||                 ||
// || | @scale         O(M) over message parts + O(1) cached local tag lookup + <=64-line bounded history ring          | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge lang:go pkg:era rank:3a wire:openai cache:2s_ttl                                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: era/{types,guard} | out: era/proxy.go + state/{last_route.json,route_history.jsonl}          | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active code; 80 banner).  | ||                 ||
// || |                2. Preserves tools[], tool_choice, and multimodal image_url/input_audio payloads untouched.      | ||                 ||
// || |                3. Strictly strips raw API keys from upstream error strings before writing route receipts.       | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 33:23                                                                                      : || [KJV 0] ANCHOR  ||
// ||   :   "If there be a messenger with him, an interpreter, one among a thousand, to shew unto man his uprightness:" : ||                 ||
// ||   :   [C56.65[-+0-+]]                                                                                             : ||                 ||
// ||   : @scripture_web Proverbs 15:23                                                                                 : || [WEB +1] LIGHT  ||
// ||   :   "Joy comes to a man with the reply of his mouth. How good is a word at the right time!" [C69.63[-+0--]]     : ||                 ||
// ||   :   Coordinates: [C56.65[-+0-+]] (Job 33:23) | [C69.63[-+0--]] (Proverbs 15:23) dual-witness anchor             : ||                 ||
// ||   : @principle     A clear interpreter adapts speech cleanly across providers while preserving upright truth.     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:dfb982ffe249eed3e1bfa5e2:07402db579391402965404ffcaf31665ed23d1ab26c96706      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Translates chat, image, and tool requests cleanly between cloud and local Ollama,    : || [M.8] HUMAN     ||
// ||   :     caches local model lists briefly for speed, and keeps a compact secret-free log of recent routing steps.  : ||                 ||
// ||   :   For Systems Programmers & Architects: Isolates wire payload cloning, thread-safe 2s TTL `OllamaTagCache`,   : || [M.8] ENGINE    ||
// ||   :     upstream error scrubbing, and 64-line bounded `route_history.jsonl` ring persistence cleanly in Rank 3A.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | ADAPTER IMPORTS, PINS & CACHE    | [Z:+1] THRES    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Docs | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Types | O.7 Model |O.8 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Anchor & Dual-Audience GoDoc | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] PKG_DOC   ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "context"                                                                                                        // | || [O.2] STD_CTX   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "io"                                                                                                             // | || [O.2] STD_IO    ||
    "net/http"                                                                                                       // | || [O.2] STD_HTTP  ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "sync"                                                                                                           // | || [O.2] STD_SYNC  ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Revision, Width Ladder & Cache Pins | Z=0 PINS ]---------------------------------------------+ || [REQ] O.3 PINS  ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    ProxyAdaptInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
    ProxyAdaptWordMinBits  uint32 = 16                                                                               // | || [PIN] W_MIN=16  ||
    ProxyAdaptWordMaxBits  uint32 = 64                                                                               // | || [PIN] W_MAX=64  ||
    ProxyAdaptTritMinLanes uint32 = 8                                                                                // | || [O.3] T_MIN=8   ||
    ProxyAdaptTritMaxLanes uint32 = 32                                                                               // | || [O.3] T_MAX=32  ||
    // MaxRouteHistoryLines caps state/route_history.jsonl at 64 lines so logs stay bounded.                         // | || [O.3] DOC_HIST  ||
    MaxRouteHistoryLines   int    = 64                                                                               // | || [PIN] HIST=64   ||
    // MaxSanitizedErrBytes bounds recorded upstream diagnostic snippets cleanly.                                    // | || [O.3] DOC_ERRB  ||
    MaxSanitizedErrBytes   int    = 180                                                                              // | || [PIN] ERR<=180  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & Tag Cache TTL | Z=0 ENVELOPE ]---------------------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_OPEN  ||
    ProxyAdaptFallbackMinCap uint32        = 16                                                                      // | || [PIN] MIN_CAP   ||
    ProxyAdaptIdealCap       uint32        = 64                                                                      // | || [DFLT] IDEAL=64 ||
    ProxyAdaptMaxCap         uint32        = 256                                                                     // | || [PIN] MAX_CAP   ||
    ProxyAdaptBufferCap      uint32        = ProxyAdaptIdealCap                                                      // | || [DFLT] BUF_CAP  ||
    DefaultTagCacheTTL       time.Duration = 2 * time.Second                                                         // | || [DFLT] TTL=2S   ||
)                                                                                                                    // | || [O.4] ENV_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Runtime Architecture & Elastic Tier Latches | Z=0 HOST ]------------------------------------------+ || [O.5] HOST      ||
const ProxyAdaptElasticTier uint8 = 1                                                                                // | || [DFLT] TIER=1   ||
const ProxyAdaptHostOS string = runtime.GOOS                                                                         // | || [HOST] OS       ||
const ProxyAdaptHostArch string = runtime.GOARCH                                                                     // | || [HOST] ARCH     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: OllamaTagCache Contract & Sentinel Errors | Z=0 ONTOLOGY ]---------------------------------------------+ || [O.6] ONTOLOGY  ||
// OllamaTagCache caches local Ollama `/api/tags` lookups for DefaultTagCacheTTL under a RWMutex.                    // | || [O.6] DOC_TC    ||
type OllamaTagCache struct {                                                                                         // | || [O.6] TYPE_TC   ||
    mu        sync.RWMutex                                                                                           // | || [O.6] TC_MU     ||
    ttl       time.Duration                                                                                          // | || [O.6] TC_TTL    ||
    fetchedAt time.Time                                                                                              // | || [O.6] TC_AT     ||
    tags      []string                                                                                               // | || [O.6] TC_TAGS   ||
}                                                                                                                    // | || [O.6] TC_END    ||
                                                                                                                     // | || [O.6] SP_1      ||
// ErrAdapterPayload signals an invalid or un-marshalable upstream request payload.                                  // | || [O.6] DOC_ERR   ||
var ErrAdapterPayload = errors.New("upstream adapter payload rejected")                                              // | || [O.6] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Keeps wire translation, local model caching, and safe route logs clean and bounded.    : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Separates pure payload adaptation and cache state from HTTP routing.    : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|cgo=false|python=false|egress=false|read_only=false               : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ chambers=O.1..O.8|omit=none                                                                  : || [O.8] POSTURE2  ||
// ||   : Static Intake Hemisphere settled (O.1..O.8 ordered); yielding cleanly across OPENING --> BODY.                : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Payload Adapter, Tag Cache & Recorder     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Payload Adapter | [B.2] Tag Cache | [B.3] Flight Recorder | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Corridor Adapt  : `PrepareCorridorPayload()`, `AutoCompactMessages()`, token estimation.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Tag Cache       : `NewOllamaTagCache()`, `FetchTags()`, `ResolveLocalCandidates()`.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Flight Recorder : `SanitizeUpstreamError()` + bounded `RecordRouteFlight()` ring writer.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract  : Pure Rank-3A wire boundary yielding cleanly across BODY --> AUDIT.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Upstream Corridor Adapter & Two-Stage Auto-Compactor | Z=0 ADAPTER ]--------------------------+ || [B.1] ADAPTER   ||
// ||   + - [ DOC: MIN/IDEAL/MAX Token Clamping & Ideal-Time / Fall-Down Auto-Compaction ] - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Keeps thinking/code budgets generous while auto-compacting old noise before hitting context limits. : ||                 ||
// ||   : Systems : Enforces Stage-1 ideal tool-output pruning (75%) and Stage-2 middle-out turn compaction safely.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// EstimatePayloadTokens approximates OpenAI JSON token footprint via 4-bytes-per-token ceiling.                     // | || [B.1] DOC_EST   ||
func EstimatePayloadTokens(v any) int {                                                                              // | || [B.1] FN_EST    ||
    raw, err := json.Marshal(v)                                                                                      // | || [B.1] MAR_EST   ||
    if err != nil || len(raw) == 0 {                                                                                 // | || [B.1] CHK_EST   ||
        return 0                                                                                                     // | || [B.1] RET_E0    ||
    }                                                                                                                // | || [B.1] END_EST   ||
    return (len(raw) + 3) / 4                                                                                        // | || [B.1] RET_EST   ||
}                                                                                                                    // | || [B.1] FN_ESTE   ||
                                                                                                                     // | || [B.1] SP_0A     ||
func msgRole(item any) string {                                                                                      // | || [B.1] FN_ROLE   ||
    if m, ok := item.(map[string]any); ok {                                                                          // | || [B.1] CHK_MR    ||
        if r, ok := m["role"].(string); ok {                                                                         // | || [B.1] GET_MR    ||
            return strings.ToLower(strings.TrimSpace(r))                                                             // | || [B.1] RET_MR    ||
        }                                                                                                            // | || [B.1] END_MR    ||
    }                                                                                                                // | || [B.1] END_CHK   ||
    return ""                                                                                                        // | || [B.1] RET_R0    ||
}                                                                                                                    // | || [B.1] FN_ROLEE  ||
                                                                                                                     // | || [B.1] SP_0B     ||
func shallowCopyMap(in map[string]any) map[string]any {                                                              // | || [B.1] FN_SCM    ||
    cp := make(map[string]any, len(in))                                                                              // | || [B.1] MK_SCM    ||
    for k, v := range in {                                                                                           // | || [B.1] LP_SCM    ||
        cp[k] = v                                                                                                    // | || [B.1] SET_SCM   ||
    }                                                                                                                // | || [B.1] END_SCM   ||
    return cp                                                                                                        // | || [B.1] RET_SCM   ||
}                                                                                                                    // | || [B.1] FN_SCME   ||
// IsGemma4Model identifies online/local Gemma 4 model identifiers for canonical sampling & hygiene.                 // | || [B.1] DOC_IG4   ||
func IsGemma4Model(model string) bool {                                                                              // | || [B.1] FN_IG4    ||
    m := strings.ToLower(strings.TrimSpace(model))                                                                   // | || [B.1] LOW_M     ||
    return strings.Contains(m, "gemma-4") ||                                                                         // | || [B.1] RET_IG4A  ||
        strings.Contains(m, "gemma4") || strings.Contains(m, "silas-gemma")                                          // | || [B.1] RET_IG4B  ||
}                                                                                                                    // | || [B.1] FN_IG4E   ||
                                                                                                                     // | || [B.1] SP_0F     ||
// StripThoughtBlocks removes closed <thought>, <think>, and Gemma channel blocks cleanly.                           // | || [B.1] DOC_STB   ||
func StripThoughtBlocks(raw string) (string, int) {                                                                  // | || [B.1] FN_STB    ||
    pairs := [][2]string{                                                                                            // | || [B.1] MK_PRS    ||
        {"<thought>", "</thought>"},                                                                                 // | || [B.1] PR_1      ||
        {"<think>", "</think>"},                                                                                     // | || [B.1] PR_2      ||
        {"<|channel>thought", "<channel|>"},                                                                         // | || [B.1] PR_3      ||
    }                                                                                                                // | || [B.1] END_PRS   ||
    cur := raw                                                                                                       // | || [B.1] VAR_CUR   ||
    removed := 0                                                                                                     // | || [B.1] VAR_RM    ||
    for _, p := range pairs {                                                                                        // | || [B.1] LP_PR     ||
        for {                                                                                                        // | || [B.1] LP_FND    ||
            sIdx := strings.Index(cur, p[0])                                                                         // | || [B.1] FND_S     ||
            if sIdx < 0 {                                                                                            // | || [B.1] CHK_S     ||
                break                                                                                                // | || [B.1] BRK_S     ||
            }                                                                                                        // | || [B.1] END_S     ||
            eOff := strings.Index(cur[sIdx+len(p[0]):], p[1])                                                        // | || [B.1] FND_E     ||
            if eOff < 0 {                                                                                            // | || [B.1] CHK_E     ||
                break                                                                                                // | || [B.1] BRK_E     ||
            }                                                                                                        // | || [B.1] END_E     ||
            endPos := sIdx + len(p[0]) + eOff + len(p[1])                                                            // | || [B.1] END_POS   ||
            removed += endPos - sIdx                                                                                 // | || [B.1] ADD_RM    ||
            cur = cur[:sIdx] + cur[endPos:]                                                                          // | || [B.1] CUT_CUR   ||
        }                                                                                                            // | || [B.1] END_FND   ||
    }                                                                                                                // | || [B.1] END_PR    ||
    if removed > 0 {                                                                                                 // | || [B.1] TRM_IF    ||
        cur = strings.TrimSpace(cur)                                                                                 // | || [B.1] DO_TRM    ||
    }                                                                                                                // | || [B.1] END_TRM   ||
    return cur, removed                                                                                              // | || [B.1] RET_STB   ||
}                                                                                                                    // | || [B.1] FN_STBE   ||
                                                                                                                     // | || [B.1] SP_0G     ||
// StripHistoricalThoughts strips prior assistant reasoning traces per DeepMind Gemma 4 multi-turn.                  // | || [B.1] DOC_SHT   ||
func StripHistoricalThoughts(messages []any) ([]any, int) {                                                          // | || [B.1] FN_SHT    ||
    if len(messages) == 0 {                                                                                          // | || [B.1] CHK_EM    ||
        return messages, 0                                                                                           // | || [B.1] RET_EM    ||
    }                                                                                                                // | || [B.1] END_EM    ||
    out := make([]any, len(messages))                                                                                // | || [B.1] MK_OUT    ||
    total := 0                                                                                                       // | || [B.1] VAR_TOT   ||
    for i, item := range messages {                                                                                  // | || [B.1] LP_M      ||
        out[i] = item                                                                                                // | || [B.1] SET_DEF   ||
        m, ok := item.(map[string]any)                                                                               // | || [B.1] CHK_M     ||
        if !ok || msgRole(m) != "assistant" {                                                                        // | || [B.1] CHK_AST   ||
            continue                                                                                                 // | || [B.1] CNT_AST   ||
        }                                                                                                            // | || [B.1] END_AST   ||
        var cp map[string]any                                                                                        // | || [B.1] VAR_CP    ||
        if txt, ok := m["content"].(string); ok && txt != "" {                                                       // | || [B.1] GET_TXT   ||
            if cleaned, rm := StripThoughtBlocks(txt); rm > 0 {                                                      // | || [B.1] DO_STB    ||
                cp = shallowCopyMap(m)                                                                               // | || [B.1] CPY_M     ||
                cp["content"] = cleaned                                                                              // | || [B.1] SET_CLN   ||
                total += rm                                                                                          // | || [B.1] ADD_TOT   ||
            }                                                                                                        // | || [B.1] END_RM    ||
        }                                                                                                            // | || [B.1] END_TXT   ||
        for _, rKey := range []string{"reasoning_content", "reasoning"} {                                            // | || [B.1] LP_RK     ||
            if rv, hasR := m[rKey]; hasR {                                                                           // | || [B.1] HIT_RK    ||
                if cp == nil {                                                                                       // | || [B.1] CHK_CP    ||
                    cp = shallowCopyMap(m)                                                                           // | || [B.1] CPY_M2    ||
                }                                                                                                    // | || [B.1] END_CP    ||
                if rs, isStr := rv.(string); isStr {                                                                 // | || [B.1] ADD_RK    ||
                    total += len(rs)                                                                                 // | || [B.1] INC_RK    ||
                }                                                                                                    // | || [B.1] END_ARK   ||
                delete(cp, rKey)                                                                                     // | || [B.1] DEL_RK    ||
            }                                                                                                        // | || [B.1] END_HRK   ||
        }                                                                                                            // | || [B.1] END_LRK   ||
        if cp != nil {                                                                                               // | || [B.1] STO_CHK   ||
            out[i] = cp                                                                                              // | || [B.1] STO_CP    ||
        }                                                                                                            // | || [B.1] END_STO   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return out, total                                                                                                // | || [B.1] RET_SHT   ||
}                                                                                                                    // | || [B.1] FN_SHTE   ||
                                                                                                                     // | || [B.1] SP_0C     ||
// AutoCompactMessages runs Stage-1 ideal tool pruning and Stage-2 middle-out compaction safely.                     // | || [B.1] DOC_AC    ||
func AutoCompactMessages(                                                                                            // | || [B.1] FN_AC     ||
    messages []any, activeCtx, maxOut int, pol CompactionPolicy,                                                     // | || [B.1] AC_SIG    ||
) ([]any, CompactionReceipt) {                                                                                       // | || [B.1] AC_RET    ||
    out, _, rec := AutoCompactMessagesWithDropped(messages, activeCtx, maxOut, pol)                                  // | || [B.1] CALL_ACD  ||
    return out, rec                                                                                                  // | || [B.1] RET_ACD   ||
}                                                                                                                    // | || [B.1] FN_ACW    ||
                                                                                                                     // | || [B.1] SP_0C2    ||
// AutoCompactMessagesWithDropped also returns evicted middle turns for Memory Index harvesting.                     // | || [B.1] DOC_ACD   ||
func AutoCompactMessagesWithDropped(                                                                                 // | || [B.1] FN_ACD    ||
    messages []any, activeCtx, maxOut int, pol CompactionPolicy,                                                     // | || [B.1] ACD_SIG   ||
) ([]any, []any, CompactionReceipt) {                                                                                // | || [B.1] ACD_RET   ||
    before := EstimatePayloadTokens(messages)                                                                        // | || [B.1] AC_BEF    ||
    rec := CompactionReceipt{                                                                                        // | || [B.1] MK_REC    ||
        Mode: "none", BeforeTokens: before, AfterTokens: before,                                                     // | || [B.1] REC_1     ||
        ActiveCtx: activeCtx, ActiveMaxOut: maxOut,                                                                  // | || [B.1] REC_2     ||
    }                                                                                                                // | || [B.1] END_REC   ||
    if len(messages) == 0 || activeCtx <= 0 {                                                                        // | || [B.1] CHK_EMP   ||
        return messages, nil, rec                                                                                    // | || [B.1] RET_EMP   ||
    }                                                                                                                // | || [B.1] END_EMP   ||
    ratio := pol.TriggerRatioPct                                                                                     // | || [B.1] GET_RAT   ||
    if ratio <= 0 || ratio >= 98 {                                                                                   // | || [B.1] DEF_RAT   ||
        ratio = DefaultCompactRatioPct                                                                               // | || [B.1] SET_RAT   ||
    }                                                                                                                // | || [B.1] END_RAT   ||
    idealTrigger := (activeCtx * ratio) / 100                                                                        // | || [B.1] ID_TRIG   ||
    hardCap := activeCtx - maxOut                                                                                    // | || [B.1] HRD_CAP   ||
    if hardCap < activeCtx/2 {                                                                                       // | || [B.1] CLM_CAP   ||
        hardCap = activeCtx / 2                                                                                      // | || [B.1] SET_CAP   ||
    }                                                                                                                // | || [B.1] END_CAP   ||
    if before <= idealTrigger && before <= hardCap {                                                                 // | || [B.1] CHK_NOM   ||
        return messages, nil, rec                                                                                    // | || [B.1] RET_NOM   ||
    }                                                                                                                // | || [B.1] END_NOM   ||
    work := make([]any, len(messages))                                                                               // | || [B.1] MK_WRK    ||
    copy(work, messages)                                                                                             // | || [B.1] CPY_WRK   ||
    preserve := pol.PreserveRecentMsgs                                                                               // | || [B.1] GET_PRV   ||
    if preserve <= 0 {                                                                                               // | || [B.1] DEF_PRV   ||
        preserve = DefaultPreserveRecentMsgs                                                                         // | || [B.1] SET_PRV   ||
    }                                                                                                                // | || [B.1] END_PRV   ||
    if pol.PruneToolOutputs && before > idealTrigger {                                                               // | || [B.1] STG1_IF   ||
        cutoff := len(work) - preserve                                                                               // | || [B.1] STG1_CT   ||
        for i := 0; i < cutoff; i++ {                                                                                // | || [B.1] STG1_LP   ||
            m, ok := work[i].(map[string]any)                                                                        // | || [B.1] STG1_M    ||
            if !ok || msgRole(m) != "tool" {                                                                         // | || [B.1] STG1_RL   ||
                continue                                                                                             // | || [B.1] STG1_C1   ||
            }                                                                                                        // | || [B.1] STG1_E1   ||
            txt, ok := m["content"].(string)                                                                         // | || [B.1] STG1_TX   ||
            if !ok || len(txt) <= 1200 {                                                                             // | || [B.1] STG1_LN   ||
                continue                                                                                             // | || [B.1] STG1_C2   ||
            }                                                                                                        // | || [B.1] STG1_E2   ||
            cp := shallowCopyMap(m)                                                                                  // | || [B.1] STG1_CP   ||
            cp["content"] = fmt.Sprintf(                                                                             // | || [B.1] STG1_FM   ||
                "%s\n...[auto-compacted %d B at ideal corridor]...\n%s",                                             // | || [B.1] STG1_F2   ||
                txt[:400], len(txt), txt[len(txt)-320:],                                                             // | || [B.1] STG1_F3   ||
            )                                                                                                        // | || [B.1] STG1_FE   ||
            work[i] = cp                                                                                             // | || [B.1] STG1_ST   ||
            rec.PrunedTools++                                                                                        // | || [B.1] STG1_IN   ||
        }                                                                                                            // | || [B.1] STG1_LE   ||
        if rec.PrunedTools > 0 {                                                                                     // | || [B.1] STG1_HT   ||
            rec.Mode = "ideal_tool_prune"                                                                            // | || [B.1] STG1_MD   ||
            rec.AfterTokens = EstimatePayloadTokens(work)                                                            // | || [B.1] STG1_AF   ||
        }                                                                                                            // | || [B.1] STG1_HE   ||
    }                                                                                                                // | || [B.1] STG1_EN   ||
    if rec.AfterTokens <= hardCap || !pol.Auto {                                                                     // | || [B.1] CHK_S1    ||
        return work, nil, rec                                                                                        // | || [B.1] RET_S1    ||
    }                                                                                                                // | || [B.1] END_S1    ||
    headEnd := 0                                                                                                     // | || [B.1] HD_INIT   ||
    for headEnd < len(work) {                                                                                        // | || [B.1] HD_LP     ||
        r := msgRole(work[headEnd])                                                                                  // | || [B.1] HD_RL     ||
        if r != "system" && r != "developer" {                                                                       // | || [B.1] HD_BRK    ||
            break                                                                                                    // | || [B.1] HD_DO     ||
        }                                                                                                            // | || [B.1] HD_END    ||
        headEnd++                                                                                                    // | || [B.1] HD_INC    ||
    }                                                                                                                // | || [B.1] HD_LPE    ||
    if headEnd < len(work) && msgRole(work[headEnd]) == "user" {                                                     // | || [B.1] HD_USR    ||
        headEnd++                                                                                                    // | || [B.1] HD_UINC   ||
    }                                                                                                                // | || [B.1] HD_UE     ||
    if headEnd >= len(work)-1 {                                                                                      // | || [B.1] HD_MAX    ||
        return work, nil, rec                                                                                        // | || [B.1] HD_RET    ||
    }                                                                                                                // | || [B.1] HD_ME     ||
    keepBudget := pol.KeepRecentTokens                                                                               // | || [B.1] KP_GET    ||
    if keepBudget <= 0 || keepBudget > (hardCap*2)/3 {                                                               // | || [B.1] KP_CLM    ||
        keepBudget = (hardCap * 2) / 3                                                                               // | || [B.1] KP_SET    ||
    }                                                                                                                // | || [B.1] KP_END    ||
    if keepBudget < 256 {                                                                                            // | || [B.1] KP_MIN    ||
        keepBudget = 256                                                                                             // | || [B.1] KP_MSET   ||
    }                                                                                                                // | || [B.1] KP_ME     ||
    tailStart := len(work)                                                                                           // | || [B.1] TL_INIT   ||
    usedTail := 0                                                                                                    // | || [B.1] TL_USD    ||
    for idx := len(work) - 1; idx >= headEnd; {                                                                      // | || [B.1] TL_LP     ||
        grpStart := idx                                                                                              // | || [B.1] GR_ST     ||
        if msgRole(work[grpStart]) == "tool" {                                                                       // | || [B.1] GR_TL     ||
            for grpStart > headEnd && msgRole(work[grpStart-1]) == "tool" {                                          // | || [B.1] GR_TL2    ||
                grpStart--                                                                                           // | || [B.1] GR_DEC1   ||
            }                                                                                                        // | || [B.1] GR_TLE    ||
            if grpStart > headEnd && msgRole(work[grpStart-1]) == "assistant" {                                      // | || [B.1] GR_AST    ||
                grpStart--                                                                                           // | || [B.1] GR_DEC2   ||
            }                                                                                                        // | || [B.1] GR_ASE    ||
        }                                                                                                            // | || [B.1] GR_END    ||
        grpTok := EstimatePayloadTokens(work[grpStart : idx+1])                                                      // | || [B.1] GR_TOK    ||
        if tailStart < len(work) && usedTail+grpTok > keepBudget {                                                   // | || [B.1] TL_CHK    ||
            break                                                                                                    // | || [B.1] TL_BRK    ||
        }                                                                                                            // | || [B.1] TL_END    ||
        usedTail += grpTok                                                                                           // | || [B.1] TL_ADD    ||
        tailStart = grpStart                                                                                         // | || [B.1] TL_SET    ||
        idx = grpStart - 1                                                                                           // | || [B.1] TL_NEXT   ||
    }                                                                                                                // | || [B.1] TL_LPE    ||
    if tailStart <= headEnd {                                                                                        // | || [B.1] CHK_DRP   ||
        return work, nil, rec                                                                                        // | || [B.1] RET_ND    ||
    }                                                                                                                // | || [B.1] END_DRP   ||
    droppedSlice := append([]any(nil), work[headEnd:tailStart]...)                                                   // | || [B.1] CPY_DRP   ||
    dropped := tailStart - headEnd                                                                                   // | || [B.1] CNT_DRP   ||
    note := fmt.Sprintf(                                                                                             // | || [B.1] MK_NOT    ||
        "[OMNI-ERA AUTO-COMPACT]: Compacted %d middle turns for %d-token corridor; tail intact.",                    // | || [B.1] MK_NOT2   ||
        dropped, activeCtx,                                                                                          // | || [B.1] MK_NOT3   ||
    )                                                                                                                // | || [B.1] MK_NOTE   ||
    out := make([]any, 0, headEnd+1+(len(work)-tailStart))                                                           // | || [B.1] MK_OUT    ||
    out = append(out, work[:headEnd]...)                                                                             // | || [B.1] APP_HD    ||
    out = append(out, map[string]any{"role": "user", "content": note})                                               // | || [B.1] APP_NT    ||
    out = append(out, work[tailStart:]...)                                                                           // | || [B.1] APP_TL    ||
    rec.Mode = "max_middle_out"                                                                                      // | || [B.1] SET_M2    ||
    rec.DroppedMsgs = dropped                                                                                        // | || [B.1] SET_DRP   ||
    rec.AfterTokens = EstimatePayloadTokens(out)                                                                     // | || [B.1] SET_AF2   ||
    return out, droppedSlice, rec                                                                                    // | || [B.1] RET_S2    ||
}                                                                                                                    // | || [B.1] FN_ACE    ||
                                                                                                                     // | || [B.1] SP_0D     ||
// PrepareUpstreamPayload clones origReq using default corridor policy for simple callers.                           // | || [B.1] DOC_PP    ||
func PrepareUpstreamPayload(provider, targetModel string, origReq map[string]any) ([]byte, error) {                  // | || [B.1] FN_PP     ||
    loc := "local"                                                                                                   // | || [B.1] DEF_LOC   ||
    if provider == "google_ai_studio" || provider == "vertex_express" ||                                             // | || [B.1] CHK_ON1   ||
        provider == "openrouter" || provider == "ollama_cloud" || provider == "opencode_go" {                        // | || [B.1] CHK_ON2   ||
        loc = "online"                                                                                               // | || [B.1] SET_ON    ||
    }                                                                                                                // | || [B.1] END_ON    ||
    rung := RungConfig{Location: loc, Provider: provider, Model: targetModel}                                        // | || [B.1] MK_RNG    ||
    mem := MemorySnapshot{                                                                                           // | || [B.1] MK_MEM    ||
        ActiveTier: "IDEAL", RecommendedCtx: LocalCtxIdeal, RecommendedOut: LocalOutIdeal,                           // | || [B.1] MK_MEM2   ||
    }                                                                                                                // | || [B.1] MK_MEME   ||
    defEnv := DefaultEnvelopePolicy()                                                                                // | || [B.1] DEF_ENV   ||
    raw, rec, err := PrepareCorridorPayload(rung, targetModel, origReq, mem, defEnv)                                 // | || [B.1] CALL_PC   ||
    _ = rec                                                                                                          // | || [B.1] IGN_REC   ||
    return raw, err                                                                                                  // | || [B.1] RET_PP    ||
}                                                                                                                    // | || [B.1] FN_PPE    ||
                                                                                                                     // | || [B.1] SP_0E     ||
// PrepareCorridorPayload applies MIN/IDEAL/MAX token clamps, auto-compaction, and Gemma 4 hygiene.                  // | || [B.1] DOC_PCP   ||
func PrepareCorridorPayload(                                                                                         // | || [B.1] FN_PCP    ||
    rung RungConfig, targetModel string, origReq map[string]any,                                                     // | || [B.1] PCP_SIG1  ||
    mem MemorySnapshot, env EnvelopePolicy,                                                                          // | || [B.1] PCP_SIG2  ||
) ([]byte, CompactionReceipt, error) {                                                                               // | || [B.1] PCP_RET   ||
    return PrepareCorridorPayloadWithMemory(rung, targetModel, origReq, mem, env, nil)                               // | || [B.1] CALL_PCPM ||
}                                                                                                                    // | || [B.1] FN_PCPE0  ||
                                                                                                                     // | || [B.1] SP_0E2    ||
// PrepareCorridorPayloadWithMemory also harvests evicted turns into the Durable Memory Index.                       // | || [B.1] DOC_PCPM  ||
func PrepareCorridorPayloadWithMemory(                                                                               // | || [B.1] FN_PCPM   ||
    rung RungConfig, targetModel string, origReq map[string]any,                                                     // | || [B.1] PCPM_S1   ||
    mem MemorySnapshot, env EnvelopePolicy, store *MemoryStore,                                                      // | || [B.1] PCPM_S2   ||
) ([]byte, CompactionReceipt, error) {                                                                               // | || [B.1] PCPM_RET  ||
    if origReq == nil || strings.TrimSpace(targetModel) == "" {                                                      // | || [B.1] CHK_IN    ||
        return nil, CompactionReceipt{}, ErrAdapterPayload                                                           // | || [B.1] RET_ERR   ||
    }                                                                                                                // | || [B.1] END_IN    ||
    ep := NormalizeEnvelopePolicy(env, HardwareGuards{})                                                             // | || [B.1] NORM_EP   ||
    activeCtx := ep.CloudContext.Max                                                                                 // | || [B.1] SET_ACTX  ||
    minOut, maxOut, tier := ep.CloudOutput.Min, ep.CloudOutput.Max, "ONLINE-IDEAL"                                   // | || [B.1] SET_CLD   ||
    if rung.Location == "local" {                                                                                    // | || [B.1] IS_LOC    ||
        activeCtx = mem.RecommendedCtx                                                                               // | || [B.1] LOC_CTX   ||
        if activeCtx <= 0 {                                                                                          // | || [B.1] DEF_LCT   ||
            activeCtx = ep.LocalContext.Ideal                                                                        // | || [B.1] SET_LCT   ||
        }                                                                                                            // | || [B.1] END_LCT   ||
        if IsGemma4Model(targetModel) && mem.MemAvailableMB > 0 {                                                    // | || [B.1] SWA_CHK   ||
            if mem.MemAvailableMB >= ep.RAMThresholdsMB.Ideal &&                                                     // | || [B.1] SWA_HI1   ||
                activeCtx < ep.LocalContext.Max {                                                                    // | || [B.1] SWA_HI2   ||
                activeCtx = ep.LocalContext.Max                                                                      // | || [B.1] SWA_SET1  ||
            } else if mem.MemAvailableMB >= 4608 && activeCtx < ep.LocalContext.Ideal {                              // | || [B.1] SWA_MID   ||
                activeCtx = ep.LocalContext.Ideal                                                                    // | || [B.1] SWA_SET2  ||
            }                                                                                                        // | || [B.1] SWA_END   ||
        }                                                                                                            // | || [B.1] END_SWA   ||
        minOut = ep.LocalOutput.Min                                                                                  // | || [B.1] LOC_MNO   ||
        maxOut = mem.RecommendedOut                                                                                  // | || [B.1] LOC_MXO   ||
        if maxOut <= 0 {                                                                                             // | || [B.1] DEF_MXO   ||
            maxOut = ep.LocalOutput.Ideal                                                                            // | || [B.1] SET_MXO   ||
        }                                                                                                            // | || [B.1] END_MXO   ||
        tLabel := mem.ActiveTier                                                                                     // | || [B.1] LOC_TLB   ||
        if tLabel == "" {                                                                                            // | || [B.1] DEF_TLB   ||
            tLabel = "IDEAL"                                                                                         // | || [B.1] SET_TLB   ||
        }                                                                                                            // | || [B.1] END_TLB   ||
        tier = "LOCAL-" + tLabel                                                                                     // | || [B.1] SET_LTR   ||
    }                                                                                                                // | || [B.1] END_LOC   ||
    clone := make(map[string]any, len(origReq)+2)                                                                    // | || [B.1] MK_CLN    ||
    for k, v := range origReq {                                                                                      // | || [B.1] LP_CPY    ||
        // Strip local-only Ollama options when targeting strict OpenAI-compatible cloud gateways.                   // | || [B.1] WHY_STRP  ||
        if (rung.Provider == "google_ai_studio" || rung.Provider == "vertex_express") &&                             // | || [B.1] CHK_PRV   ||
            (k == "options" || k == "keep_alive" || k == "stream_options") {                                         // | || [B.1] CHK_KEY   ||
            continue                                                                                                 // | || [B.1] SKP_KEY   ||
        }                                                                                                            // | || [B.1] END_SKP   ||
        clone[k] = v                                                                                                 // | || [B.1] SET_CLN   ||
    }                                                                                                                // | || [B.1] END_CPY   ||
    rec := CompactionReceipt{Mode: "none", Tier: tier, ActiveCtx: activeCtx, ActiveMaxOut: maxOut}                   // | || [B.1] INIT_RC   ||
    if rung.Location == "local" && clone["tools"] != nil {                                                           // | || [B.1] CMP_TL    ||
        compTools, _ := CompactLocalToolSchemas(clone["tools"])                                                      // | || [B.1] DO_CTL    ||
        clone["tools"] = compTools                                                                                   // | || [B.1] SET_CTL   ||
    }                                                                                                                // | || [B.1] END_CTL   ||
    if msgs, ok := clone["messages"].([]any); ok {                                                                   // | || [B.1] CHK_MSG   ||
        cleanMsgs, stripped := StripHistoricalThoughts(msgs)                                                         // | || [B.1] DO_STHT   ||
        workMsgs := cleanMsgs                                                                                        // | || [B.1] SET_WM    ||
        offCnt, offSaved := 0, 0                                                                                     // | || [B.1] VAR_OFF   ||
        memDir := ""                                                                                                 // | || [B.1] VAR_MD    ||
        if store != nil {                                                                                            // | || [B.1] CHK_ST    ||
            memDir = store.MemoryDir                                                                                 // | || [B.1] GET_MD    ||
        }                                                                                                            // | || [B.1] END_ST    ||
        preserveOff := ep.Compaction.PreserveRecentMsgs                                                              // | || [B.1] GET_POF   ||
        if rung.Location == "local" && (preserveOff <= 0 || preserveOff > 3) {                                       // | || [B.1] LOC_POF   ||
            preserveOff = 3                                                                                          // | || [B.1] SET_POF   ||
        }                                                                                                            // | || [B.1] END_POF   ||
        if ep.Compaction.PruneToolOutputs {                                                                          // | || [B.1] CHK_OFF   ||
            workMsgs, offCnt, offSaved = OffloadStaleToolOutputs(workMsgs, memDir, preserveOff)                      // | || [B.1] DO_OFF1   ||
        }                                                                                                            // | || [B.1] END_OFF   ||
        syncInjected := false                                                                                        // | || [B.1] VAR_SINJ  ||
        needAnc := memDir != "" &&                                                                                   // | || [B.1] CHK_ANC1  ||
            (len(workMsgs) > ep.Compaction.PreserveRecentMsgs ||                                                     // | || [B.1] CHK_ANC2  ||
                offCnt > 0 || rung.Location == "local")                                                              // | || [B.1] CHK_ANC3  ||
        if needAnc {                                                                                                 // | || [B.1] DO_ANC    ||
            if anc := BuildCompactContextAnchor(memDir); anc != "" {                                                 // | || [B.1] BLD_ANC   ||
                workMsgs, syncInjected = InjectLivingContextAnchor(workMsgs, anc)                                    // | || [B.1] INJ_ANC   ||
            }                                                                                                        // | || [B.1] END_BANC  ||
        }                                                                                                            // | || [B.1] END_ANC   ||
        toolsTok := 0                                                                                                // | || [B.1] VAR_TTOK  ||
        if tl, hasT := clone["tools"]; hasT && tl != nil {                                                           // | || [B.1] CHK_TTOK  ||
            toolsTok = EstimatePayloadTokens([]any{tl})                                                              // | || [B.1] EST_TTOK  ||
        }                                                                                                            // | || [B.1] END_TTOK  ||
        effectiveCtx := activeCtx - toolsTok                                                                         // | || [B.1] EFF_CTX   ||
        if effectiveCtx < activeCtx/3 {                                                                              // | || [B.1] CLM_ECTX  ||
            effectiveCtx = activeCtx / 3                                                                             // | || [B.1] SET_ECTX  ||
        }                                                                                                            // | || [B.1] END_ECTX  ||
        compacted, dropped, cRec := AutoCompactMessagesWithDropped(                                                  // | || [B.1] DO_CMP    ||
            workMsgs, effectiveCtx, maxOut, ep.Compaction,                                                           // | || [B.1] DO_CMP2   ||
        )                                                                                                            // | || [B.1] DO_CMPE   ||
        cRec.ActiveCtx = activeCtx                                                                                   // | || [B.1] RST_ACTX  ||
        cRec.StrippedThoughtChars = stripped                                                                         // | || [B.1] SET_STHT  ||
        cRec.OffloadedTools = offCnt                                                                                 // | || [B.1] SET_OFC   ||
        cRec.OffloadedBytes = offSaved                                                                               // | || [B.1] SET_OFB   ||
        cRec.ContextSyncInjected = syncInjected                                                                      // | || [B.1] SET_SINJ  ||
        if offCnt > 0 && cRec.Mode == "none" {                                                                       // | || [B.1] CHK_OFM   ||
            cRec.Mode = "fs_context_offload"                                                                         // | || [B.1] SET_OFM   ||
        }                                                                                                            // | || [B.1] END_OFM   ||
        if store != nil && len(dropped) > 0 {                                                                        // | || [B.1] CHK_HRV   ||
            if shardID, ok := store.HarvestCompactedMessages(dropped, tier, activeCtx); ok {                         // | || [B.1] DO_HRV    ||
                cRec.HarvestedShardID = shardID                                                                      // | || [B.1] SET_HRV   ||
                stampCompactShardNote(compacted, shardID)                                                            // | || [B.1] TAG_HRV   ||
            }                                                                                                        // | || [B.1] END_HRV   ||
        }                                                                                                            // | || [B.1] END_CHRV  ||
        clone["messages"] = compacted                                                                                // | || [B.1] SET_MSG   ||
        cRec.Tier = tier                                                                                             // | || [B.1] TAG_TR    ||
        rec = cRec                                                                                                   // | || [B.1] SET_RC    ||
    }                                                                                                                // | || [B.1] END_MSG   ||
    if IsGemma4Model(targetModel) {                                                                                  // | || [B.1] CHK_G4    ||
        if _, hasTemp := clone["temperature"]; !hasTemp {                                                            // | || [B.1] G4_TMP    ||
            clone["temperature"] = Gemma4DefaultTemp                                                                 // | || [B.1] SET_GTMP  ||
        }                                                                                                            // | || [B.1] END_GTMP  ||
        if _, hasTopP := clone["top_p"]; !hasTopP {                                                                  // | || [B.1] G4_TOP    ||
            clone["top_p"] = Gemma4DefaultTopP                                                                       // | || [B.1] SET_GTOP  ||
        }                                                                                                            // | || [B.1] END_GTOP  ||
        if rung.Provider == "google_ai_studio" {                                                                     // | || [B.1] G4_AIS    ||
            if reVal, hasRE := clone["reasoning_effort"].(string); hasRE {                                           // | || [B.1] CHK_RE    ||
                if strings.ToLower(strings.TrimSpace(reVal)) != "none" {                                             // | || [B.1] FLT_RE    ||
                    delete(clone, "reasoning_effort")                                                                // | || [B.1] DEL_RE    ||
                }                                                                                                    // | || [B.1] END_FRE   ||
            }                                                                                                        // | || [B.1] END_RE    ||
            delete(clone, "thinking")                                                                                // | || [B.1] DEL_THK   ||
            delete(clone, "reasoning")                                                                               // | || [B.1] DEL_RSN   ||
        }                                                                                                            // | || [B.1] END_AIS   ||
    }                                                                                                                // | || [B.1] END_G4    ||
    _, hasTools := clone["tools"]                                                                                    // | || [B.1] HAS_TL    ||
    reqMax := extractRequestedMaxTokens(clone)                                                                       // | || [B.1] GET_RMAX  ||
    reasoningOff := isReasoningEffortNone(clone)                                                                     // | || [B.1] GET_ROFF  ||
    if rung.Location == "online" {                                                                                   // | || [B.1] MAX_ONL   ||
        if reqMax <= 0 || reqMax > maxOut {                                                                          // | || [B.1] ONL_DEF   ||
            clone["max_tokens"] = maxOut                                                                             // | || [B.1] SET_ONLM  ||
        } else if (IsGemma4Model(targetModel) || hasTools) && !reasoningOff && reqMax < minOut {                     // | || [B.1] ONL_FLR   ||
            clone["max_tokens"] = minOut                                                                             // | || [B.1] SET_ONLF  ||
        } else {                                                                                                     // | || [B.1] ONL_KEEP  ||
            clone["max_tokens"] = reqMax                                                                             // | || [B.1] SET_ONLK  ||
        }                                                                                                            // | || [B.1] END_ONLM  ||
    } else {                                                                                                         // | || [B.1] MAX_LOC   ||
        if !reasoningOff && (reqMax <= 0 || IsGemma4Model(targetModel) || reqMax >= minOut) {                        // | || [B.1] LOC_UNCL  ||
            delete(clone, "max_tokens")                                                                              // | || [B.1] DEL_LMAX  ||
        } else if reqMax > maxOut {                                                                                  // | || [B.1] LOC_HI    ||
            clone["max_tokens"] = maxOut                                                                             // | || [B.1] SET_LHI   ||
        } else if reqMax > 0 {                                                                                       // | || [B.1] LOC_KP    ||
            clone["max_tokens"] = reqMax                                                                             // | || [B.1] SET_LKP   ||
        }                                                                                                            // | || [B.1] END_LMAX  ||
    }                                                                                                                // | || [B.1] END_MAX   ||
    if rung.Location == "local" {                                                                                    // | || [B.1] OPT_LOC   ||
        opts, _ := clone["options"].(map[string]any)                                                                 // | || [B.1] GET_OPT   ||
        if opts == nil {                                                                                             // | || [B.1] NIL_OPT   ||
            opts = map[string]any{}                                                                                  // | || [B.1] MK_OPT    ||
        } else {                                                                                                     // | || [B.1] EL_OPT    ||
            opts = shallowCopyMap(opts)                                                                              // | || [B.1] CP_OPT    ||
        }                                                                                                            // | || [B.1] END_OPT   ||
        curCtx, ok := opts["num_ctx"].(float64)                                                                      // | || [B.1] GET_NC    ||
        if !ok || int(curCtx) > activeCtx || curCtx <= 0 {                                                           // | || [B.1] CLM_NC    ||
            opts["num_ctx"] = activeCtx                                                                              // | || [B.1] SET_NC    ||
        }                                                                                                            // | || [B.1] END_NC    ||
        if _, hasNP := opts["num_predict"]; !hasNP {                                                                 // | || [B.1] CHK_NP    ||
            opts["num_predict"] = -1                                                                                 // | || [B.1] SET_NP    ||
        }                                                                                                            // | || [B.1] END_NP    ||
        if IsGemma4Model(targetModel) {                                                                              // | || [B.1] G4_LK     ||
            if _, hasTopK := opts["top_k"]; !hasTopK {                                                               // | || [B.1] CHK_TK    ||
                opts["top_k"] = Gemma4DefaultTopK                                                                    // | || [B.1] SET_TK    ||
            }                                                                                                        // | || [B.1] END_TK    ||
        }                                                                                                            // | || [B.1] END_GLK   ||
        clone["options"] = opts                                                                                      // | || [B.1] STO_OPT   ||
    }                                                                                                                // | || [B.1] END_OL    ||
    clone["model"] = targetModel                                                                                     // | || [B.1] SET_MOD   ||
    raw, err := json.Marshal(clone)                                                                                  // | || [B.1] MAR_CLN   ||
    return raw, rec, err                                                                                             // | || [B.1] RET_PCP   ||
}                                                                                                                    // | || [B.1] FN_PCPE   ||
                                                                                                                     // | || [B.1] SP_0H     ||
func stampCompactShardNote(messages []any, shardID string) {                                                         // | || [B.1] FN_SCS    ||
    for _, item := range messages {                                                                                  // | || [B.1] LP_SC     ||
        m, ok := item.(map[string]any)                                                                               // | || [B.1] CHK_M     ||
        if !ok {                                                                                                     // | || [B.1] SKP_M     ||
            continue                                                                                                 // | || [B.1] CNT_M     ||
        }                                                                                                            // | || [B.1] END_M     ||
        txt, ok := m["content"].(string)                                                                             // | || [B.1] GET_T     ||
        if ok && strings.HasPrefix(txt, "[OMNI-ERA AUTO-COMPACT]:") {                                                // | || [B.1] HIT_AC    ||
            m["content"] = fmt.Sprintf(                                                                              // | || [B.1] SET_AC    ||
                "%s Saved to Memory Index shard `%s` (use memory_get/memory_search to recall).",                     // | || [B.1] SET_AC2   ||
                txt, shardID,                                                                                        // | || [B.1] SET_AC3   ||
            )                                                                                                        // | || [B.1] SET_ACE   ||
            return                                                                                                   // | || [B.1] RET_AC    ||
        }                                                                                                            // | || [B.1] END_AC    ||
    }                                                                                                                // | || [B.1] END_LP    ||
}                                                                                                                    // | || [B.1] FN_SCSE   ||
                                                                                                                     // | || [B.1] SP_0I     ||
func extractRequestedMaxTokens(m map[string]any) int {                                                               // | || [B.1] FN_EMX    ||
    val := readPositiveIntField(m, "max_tokens")                                                                     // | || [B.1] RD_MT     ||
    comp := readPositiveIntField(m, "max_completion_tokens")                                                         // | || [B.1] RD_MCT    ||
    delete(m, "max_completion_tokens")                                                                               // | || [B.1] DEL_MCT   ||
    if comp > val {                                                                                                  // | || [B.1] CMP_MC    ||
        return comp                                                                                                  // | || [B.1] RET_MC    ||
    }                                                                                                                // | || [B.1] END_MC    ||
    return val                                                                                                       // | || [B.1] RET_MT    ||
}                                                                                                                    // | || [B.1] FN_EMXE   ||
                                                                                                                     // | || [B.1] SP_0J     ||
func readPositiveIntField(m map[string]any, key string) int {                                                        // | || [B.1] FN_RPI    ||
    switch v := m[key].(type) {                                                                                      // | || [B.1] SW_RPI    ||
    case float64:                                                                                                    // | || [B.1] CS_F64    ||
        if v > 0 {                                                                                                   // | || [B.1] CHK_F64   ||
            return int(v)                                                                                            // | || [B.1] RET_F64   ||
        }                                                                                                            // | || [B.1] END_F64   ||
    case int:                                                                                                        // | || [B.1] CS_INT    ||
        if v > 0 {                                                                                                   // | || [B.1] CHK_INT   ||
            return v                                                                                                 // | || [B.1] RET_INT   ||
        }                                                                                                            // | || [B.1] END_INT   ||
    }                                                                                                                // | || [B.1] END_SW    ||
    return 0                                                                                                         // | || [B.1] RET_0     ||
}                                                                                                                    // | || [B.1] FN_RPIE   ||
                                                                                                                     // | || [B.1] SP_0K     ||
func isReasoningEffortNone(m map[string]any) bool {                                                                  // | || [B.1] FN_REN    ||
    reVal, ok := m["reasoning_effort"].(string)                                                                      // | || [B.1] GET_RE    ||
    return ok && strings.ToLower(strings.TrimSpace(reVal)) == "none"                                                 // | || [B.1] RET_REN   ||
}                                                                                                                    // | || [B.1] FN_RENE   ||
                                                                                                                     // | || [B.1] SP_0L     ||
// CompactLocalToolSchemas trims verbose descriptions on local runs while keeping full schemas.                      // | || [B.1] DOC_CTS   ||
func CompactLocalToolSchemas(tools any) (any, int) {                                                                 // | || [B.1] FN_CTS    ||
    switch list := tools.(type) {                                                                                    // | || [B.1] SW_CTS    ||
    case []any:                                                                                                      // | || [B.1] CS_ANY    ||
        out := make([]any, 0, len(list))                                                                             // | || [B.1] MK_OA     ||
        saved := 0                                                                                                   // | || [B.1] VAR_SA    ||
        for _, item := range list {                                                                                  // | || [B.1] LP_OA     ||
            if m, ok := item.(map[string]any); ok {                                                                  // | || [B.1] CHK_MA    ||
                if isPhoneOnlyTool(m) {                                                                              // | || [B.1] SKP_PH    ||
                    continue                                                                                         // | || [B.1] CNT_PH    ||
                }                                                                                                    // | || [B.1] END_PH    ||
                cm, sv := compactOneToolSchema(m)                                                                    // | || [B.1] DO_CM     ||
                out = append(out, cm)                                                                                // | || [B.1] SET_OA    ||
                saved += sv                                                                                          // | || [B.1] ADD_SA    ||
            } else {                                                                                                 // | || [B.1] EL_MA     ||
                out = append(out, item)                                                                              // | || [B.1] KP_OA     ||
            }                                                                                                        // | || [B.1] END_MA    ||
        }                                                                                                            // | || [B.1] END_LOA   ||
        return out, saved                                                                                            // | || [B.1] RET_OA    ||
    case []map[string]any:                                                                                           // | || [B.1] CS_MAP    ||
        out := make([]map[string]any, 0, len(list))                                                                  // | || [B.1] MK_OM     ||
        saved := 0                                                                                                   // | || [B.1] VAR_SM    ||
        for _, m := range list {                                                                                     // | || [B.1] LP_OM     ||
            if isPhoneOnlyTool(m) {                                                                                  // | || [B.1] SKP_PH2   ||
                continue                                                                                             // | || [B.1] CNT_PH2   ||
            }                                                                                                        // | || [B.1] END_PH2   ||
            cm, sv := compactOneToolSchema(m)                                                                        // | || [B.1] DO_CM2    ||
            out = append(out, cm)                                                                                    // | || [B.1] SET_OM    ||
            saved += sv                                                                                              // | || [B.1] ADD_SM    ||
        }                                                                                                            // | || [B.1] END_LOM   ||
        return out, saved                                                                                            // | || [B.1] RET_OM    ||
    default:                                                                                                         // | || [B.1] CS_DEF    ||
        return tools, 0                                                                                              // | || [B.1] RET_DEF   ||
    }                                                                                                                // | || [B.1] END_SW    ||
}                                                                                                                    // | || [B.1] FN_CTSE   ||
                                                                                                                     // | || [B.1] SP_0M0    ||
func isPhoneOnlyTool(tool map[string]any) bool {                                                                     // | || [B.1] FN_IPH    ||
    fn, ok := tool["function"].(map[string]any)                                                                      // | || [B.1] GET_PFN   ||
    if !ok {                                                                                                         // | || [B.1] CHK_PFN   ||
        return false                                                                                                 // | || [B.1] RET_NPF   ||
    }                                                                                                                // | || [B.1] END_PFN   ||
    name, _ := fn["name"].(string)                                                                                   // | || [B.1] GET_PNM   ||
    return strings.Contains(strings.ToLower(name), "cpisi_phone_")                                                   // | || [B.1] RET_IPH   ||
}                                                                                                                    // | || [B.1] FN_IPHE   ||
                                                                                                                     // | || [B.1] SP_0M     ||
func compactOneToolSchema(tool map[string]any) (map[string]any, int) {                                               // | || [B.1] FN_COT    ||
    cp := shallowCopyMap(tool)                                                                                       // | || [B.1] CPY_T     ||
    saved := 0                                                                                                       // | || [B.1] VAR_SV    ||
    fn, ok := cp["function"].(map[string]any)                                                                        // | || [B.1] GET_FN    ||
    if !ok {                                                                                                         // | || [B.1] CHK_FN    ||
        return cp, 0                                                                                                 // | || [B.1] RET_NFN   ||
    }                                                                                                                // | || [B.1] END_FN    ||
    fnCp := shallowCopyMap(fn)                                                                                       // | || [B.1] CPY_FN    ||
    if desc, ok := fnCp["description"].(string); ok && len(desc) > 72 {                                              // | || [B.1] CHK_FD    ||
        short := compactSchemaDesc(desc, 72)                                                                         // | || [B.1] DO_FD     ||
        saved += len(desc) - len(short)                                                                              // | || [B.1] ADD_FD    ||
        fnCp["description"] = short                                                                                  // | || [B.1] SET_FD    ||
    }                                                                                                                // | || [B.1] END_FD    ||
    if params, ok := fnCp["parameters"].(map[string]any); ok {                                                       // | || [B.1] CHK_PR    ||
        pCp := shallowCopyMap(params)                                                                                // | || [B.1] CPY_PR    ||
        if props, ok := pCp["properties"].(map[string]any); ok {                                                     // | || [B.1] CHK_PP    ||
            ppCp := make(map[string]any, len(props))                                                                 // | || [B.1] MK_PP     ||
            for k, v := range props {                                                                                // | || [B.1] LP_PP     ||
                if pm, ok := v.(map[string]any); ok {                                                                // | || [B.1] CHK_PM    ||
                    pmCp := shallowCopyMap(pm)                                                                       // | || [B.1] CPY_PM    ||
                    if pd, ok := pmCp["description"].(string); ok {                                                  // | || [B.1] CHK_PD    ||
                        saved += len(pd)                                                                             // | || [B.1] ADD_PD    ||
                        delete(pmCp, "description")                                                                  // | || [B.1] DEL_PD    ||
                    }                                                                                                // | || [B.1] END_PD    ||
                    ppCp[k] = pmCp                                                                                   // | || [B.1] STO_PM    ||
                } else {                                                                                             // | || [B.1] EL_PM     ||
                    ppCp[k] = v                                                                                      // | || [B.1] KP_PM     ||
                }                                                                                                    // | || [B.1] END_PM    ||
            }                                                                                                        // | || [B.1] END_LPP   ||
            pCp["properties"] = ppCp                                                                                 // | || [B.1] SET_PP    ||
        }                                                                                                            // | || [B.1] END_PP    ||
        fnCp["parameters"] = pCp                                                                                     // | || [B.1] SET_PR    ||
    }                                                                                                                // | || [B.1] END_PR    ||
    cp["function"] = fnCp                                                                                            // | || [B.1] SET_FN    ||
    return cp, saved                                                                                                 // | || [B.1] RET_COT   ||
}                                                                                                                    // | || [B.1] FN_COTE   ||
                                                                                                                     // | || [B.1] SP_0N     ||
func compactSchemaDesc(raw string, maxLen int) string {                                                              // | || [B.1] FN_CSD    ||
    s := strings.Join(strings.Fields(strings.TrimSpace(raw)), " ")                                                   // | || [B.1] FLD_S     ||
    if len(s) <= maxLen {                                                                                            // | || [B.1] CHK_LN    ||
        return s                                                                                                     // | || [B.1] RET_OK    ||
    }                                                                                                                // | || [B.1] END_LN    ||
    if idx := strings.Index(s, ". "); idx >= 12 && idx+1 <= maxLen {                                                 // | || [B.1] HIT_SEN   ||
        return s[:idx+1]                                                                                             // | || [B.1] RET_SEN   ||
    }                                                                                                                // | || [B.1] END_SEN   ||
    if maxLen <= 6 {                                                                                                 // | || [B.1] CHK_MIN   ||
        return s[:maxLen]                                                                                            // | || [B.1] RET_MIN   ||
    }                                                                                                                // | || [B.1] END_MIN   ||
    return s[:maxLen-3] + "..."                                                                                      // | || [B.1] RET_CUT   ||
}                                                                                                                    // | || [B.1] FN_CSDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Thread-Safe 2s TTL Ollama Tag Cache & Candidate Resolver | Z=0 CACHE ]----------------------+ || [B.2] CACHE     ||
// ||   + - [ DOC: Short-TTL Local Tag Lookup Preventing Redundant /api/tags Polling ] - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Remembers installed local Ollama models for 2 seconds so rapid tool turns stay snappy.              : ||                 ||
// ||   : Systems : RWMutex-guarded cache with explicit invalidation and exact/`:latest` tag alias matching.            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// NewOllamaTagCache constructs a thread-safe OllamaTagCache with bounded TTL.                                       // | || [B.2] DOC_NC    ||
func NewOllamaTagCache(ttl time.Duration) *OllamaTagCache {                                                          // | || [B.2] FN_NC     ||
    if ttl <= 0 {                                                                                                    // | || [B.2] CHK_TTL   ||
        ttl = DefaultTagCacheTTL                                                                                     // | || [B.2] DEF_TTL   ||
    }                                                                                                                // | || [B.2] END_TTL   ||
    return &OllamaTagCache{ttl: ttl}                                                                                 // | || [B.2] RET_NC    ||
}                                                                                                                    // | || [B.2] FN_NCE    ||
                                                                                                                     // | || [B.2] SP_1      ||
// FetchTags returns installed Ollama model names using the 2s TTL cache when fresh.                                 // | || [B.2] DOC_FT    ||
func (c *OllamaTagCache) FetchTags(                                                                                  // | || [B.2] FN_FT     ||
    ctx context.Context, client *http.Client, baseURL string,                                                        // | || [B.2] FN_FT2    ||
) []string {                                                                                                         // | || [B.2] FN_FT3    ||
    if c != nil {                                                                                                    // | || [B.2] CHK_C     ||
        c.mu.RLock()                                                                                                 // | || [B.2] RLOCK     ||
        if len(c.tags) > 0 && time.Since(c.fetchedAt) < c.ttl {                                                      // | || [B.2] HIT_TTL   ||
            cp := append([]string(nil), c.tags...)                                                                   // | || [B.2] CPY_TAG   ||
            c.mu.RUnlock()                                                                                           // | || [B.2] RUNLK1    ||
            return cp                                                                                                // | || [B.2] RET_HIT   ||
        }                                                                                                            // | || [B.2] END_HIT   ||
        c.mu.RUnlock()                                                                                               // | || [B.2] RUNLK2    ||
    }                                                                                                                // | || [B.2] END_C     ||
    fresh := queryOllamaTagsLive(ctx, client, baseURL)                                                               // | || [B.2] QRY_LV    ||
    if c != nil && len(fresh) > 0 {                                                                                  // | || [B.2] CHK_WR    ||
        c.mu.Lock()                                                                                                  // | || [B.2] WLOCK     ||
        c.tags = append([]string(nil), fresh...)                                                                     // | || [B.2] STO_TAG   ||
        c.fetchedAt = time.Now()                                                                                     // | || [B.2] STO_AT    ||
        c.mu.Unlock()                                                                                                // | || [B.2] WUNLK     ||
    }                                                                                                                // | || [B.2] END_WR    ||
    return fresh                                                                                                     // | || [B.2] RET_LV    ||
}                                                                                                                    // | || [B.2] FN_FTE    ||
                                                                                                                     // | || [B.2] SP_2      ||
// FetchTagsMap converts FetchTags output into a lookup set normalizing `:latest` suffixes.                          // | || [B.2] DOC_FTM   ||
func (c *OllamaTagCache) FetchTagsMap(                                                                               // | || [B.2] FN_FTM    ||
    ctx context.Context, client *http.Client, baseURL string,                                                        // | || [B.2] FN_FTM2   ||
) map[string]bool {                                                                                                  // | || [B.2] FN_FTM3   ||
    out := map[string]bool{}                                                                                         // | || [B.2] MK_MAP    ||
    for _, name := range c.FetchTags(ctx, client, baseURL) {                                                         // | || [B.2] LP_TAG    ||
        out[name] = true                                                                                             // | || [B.2] SET_RAW   ||
        if strings.HasSuffix(name, ":latest") {                                                                      // | || [B.2] CHK_LAT   ||
            out[strings.TrimSuffix(name, ":latest")] = true                                                          // | || [B.2] SET_BAS   ||
        }                                                                                                            // | || [B.2] END_LAT   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    return out                                                                                                       // | || [B.2] RET_MAP   ||
}                                                                                                                    // | || [B.2] FN_FTME   ||
                                                                                                                     // | || [B.2] SP_3      ||
func queryOllamaTagsLive(ctx context.Context, client *http.Client, baseURL string) []string {                        // | || [B.2] FN_QL     ||
    reqCtx, cancel := context.WithTimeout(ctx, 2*time.Second)                                                        // | || [B.2] MK_CTX    ||
    defer cancel()                                                                                                   // | || [B.2] DEF_CAN   ||
    url := strings.TrimRight(baseURL, "/") + "/api/tags"                                                             // | || [B.2] MK_URL    ||
    req, err := http.NewRequestWithContext(reqCtx, http.MethodGet, url, nil)                                         // | || [B.2] MK_REQ    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_REQ   ||
        return nil                                                                                                   // | || [B.2] RET_N1    ||
    }                                                                                                                // | || [B.2] END_REQ   ||
    resp, err := client.Do(req)                                                                                      // | || [B.2] DO_HTTP   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_DO    ||
        return nil                                                                                                   // | || [B.2] RET_N2    ||
    }                                                                                                                // | || [B.2] END_DO    ||
    defer func() { _ = resp.Body.Close() }()                                                                         // | || [B.2] CLS_BDY   ||
    if resp.StatusCode != http.StatusOK {                                                                            // | || [B.2] CHK_200   ||
        return nil                                                                                                   // | || [B.2] RET_N3    ||
    }                                                                                                                // | || [B.2] END_200   ||
    var parsed struct {                                                                                              // | || [B.2] VAR_PAR   ||
        Models []struct {                                                                                            // | || [B.2] M_SLICE   ||
            Name string `json:"name"`                                                                                // | || [B.2] M_NAME    ||
        } `json:"models"`                                                                                            // | || [B.2] M_END     ||
    }                                                                                                                // | || [B.2] PAR_END   ||
    if err := json.NewDecoder(io.LimitReader(resp.Body, 256*1024)).Decode(&parsed); err != nil {                     // | || [B.2] DEC_PAR   ||
        return nil                                                                                                   // | || [B.2] RET_N4    ||
    }                                                                                                                // | || [B.2] END_DEC   ||
    names := make([]string, 0, len(parsed.Models))                                                                   // | || [B.2] MK_NMS    ||
    for _, m := range parsed.Models {                                                                                // | || [B.2] LP_MOD    ||
        if n := strings.TrimSpace(m.Name); n != "" {                                                                 // | || [B.2] CHK_NM    ||
            names = append(names, n)                                                                                 // | || [B.2] ADD_NM    ||
        }                                                                                                            // | || [B.2] END_NM    ||
    }                                                                                                                // | || [B.2] END_MOD   ||
    return names                                                                                                     // | || [B.2] RET_NMS   ||
}                                                                                                                    // | || [B.2] FN_QLE    ||
                                                                                                                     // | || [B.2] SP_4      ||
// ResolveLocalCandidates filters a rung's primary/fallback models to installed Ollama tags.                         // | || [B.2] DOC_RLC   ||
func ResolveLocalCandidates(r RungConfig, installed map[string]bool) []string {                                      // | || [B.2] FN_RLC    ||
    raw := CandidateModels(r)                                                                                        // | || [B.2] GET_RAW   ||
    if len(installed) == 0 {                                                                                         // | || [B.2] CHK_EMP   ||
        return raw                                                                                                   // | || [B.2] RET_RAW   ||
    }                                                                                                                // | || [B.2] END_EMP   ||
    var matched []string                                                                                             // | || [B.2] VAR_MTC   ||
    for _, cand := range raw {                                                                                       // | || [B.2] LP_CND    ||
        if installed[cand] || installed[cand+":latest"] {                                                            // | || [B.2] HIT_CND   ||
            matched = append(matched, cand)                                                                          // | || [B.2] ADD_MTC   ||
        }                                                                                                            // | || [B.2] END_HIT   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    return matched                                                                                                   // | || [B.2] RET_MTC   ||
}                                                                                                                    // | || [B.2] FN_RLCE   ||
                                                                                                                     // | || [B.2] SP_5      ||
// CandidateModels returns ordered non-empty primary and fallback model names for one rung.                          // | || [B.2] DOC_CM    ||
func CandidateModels(r RungConfig) []string {                                                                        // | || [B.2] FN_CM     ||
    var out []string                                                                                                 // | || [B.2] VAR_OUT   ||
    if m := strings.TrimSpace(r.Model); m != "" {                                                                    // | || [B.2] CHK_M     ||
        out = append(out, m)                                                                                         // | || [B.2] ADD_M     ||
    }                                                                                                                // | || [B.2] END_M     ||
    if fb := strings.TrimSpace(r.FallbackModel); fb != "" && fb != r.Model {                                         // | || [B.2] CHK_FB    ||
        out = append(out, fb)                                                                                        // | || [B.2] ADD_FB    ||
    }                                                                                                                // | || [B.2] END_FB    ||
    return out                                                                                                       // | || [B.2] RET_CM    ||
}                                                                                                                    // | || [B.2] FN_CME    ||
                                                                                                                     // | || [B.2] SP_6      ||
// ResolveNativeOllamaModel maps Silas family aliases to the highest installed local Ollama tag.                     // | || [B.2] DOC_RNM   ||
func ResolveNativeOllamaModel(requested string, installed map[string]bool) string {                                  // | || [B.2] FN_RNM    ||
    m := strings.ToLower(strings.TrimSpace(requested))                                                               // | || [B.2] LOW_REQ   ||
    prefs := []string{requested}                                                                                     // | || [B.2] DEF_PRF   ||
    switch m {                                                                                                       // | || [B.2] SW_M      ||
    case "", "silas-gemma", "silas-auto", "silas-local-gemma4", "gemma":                                             // | || [B.2] CS_GEM    ||
        prefs = []string{                                                                                            // | || [B.2] P_GEM     ||
            "silas-gemma4-e4b", "gemma4:e4b", "silas-qwen35-9b",                                                     // | || [B.2] P_GEM2    ||
            "qwen3.5:9b", "omnicode-architect-7b",                                                                   // | || [B.2] P_GEM3    ||
        }                                                                                                            // | || [B.2] P_GEME    ||
    case "silas-qwen", "silas-local-qwen35", "qwen":                                                                 // | || [B.2] CS_QWN    ||
        prefs = []string{                                                                                            // | || [B.2] P_QWN     ||
            "silas-qwen35-9b", "qwen3.5:9b", "omnicode-architect-7b", "silas-gemma4-e4b",                            // | || [B.2] P_QWN2    ||
        }                                                                                                            // | || [B.2] P_QWNE    ||
    }                                                                                                                // | || [B.2] SW_END    ||
    if len(installed) > 0 {                                                                                          // | || [B.2] CHK_INS   ||
        for _, cand := range prefs {                                                                                 // | || [B.2] LP_PRF    ||
            if installed[cand] || installed[cand+":latest"] {                                                        // | || [B.2] HIT_PRF   ||
                return cand                                                                                          // | || [B.2] RET_HIT   ||
            }                                                                                                        // | || [B.2] END_H     ||
        }                                                                                                            // | || [B.2] END_LP    ||
    }                                                                                                                // | || [B.2] END_INS   ||
    return prefs[0]                                                                                                  // | || [B.2] RET_DEF   ||
}                                                                                                                    // | || [B.2] FN_RNME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Secret Sanitizer & Bounded 64-Line Route Flight Recorder | Z=0 TELEMETRY ]--------------------+ || [B.3] TELEMETRY ||
// ||   + - [ DOC: Zero-Leakage Error Scrubbing & Bounded Ring Log ] - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Strips API tokens out of error texts and keeps the latest 64 routing records neatly on disk.        : ||                 ||
// ||   : Systems : Scrubs secrets, writes atomic `last_route.json`, and maintains `route_history.jsonl` <=64 lines.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// SanitizeUpstreamError flattens newlines, removes secret values, and clamps length safely.                         // | || [B.3] DOC_SE    ||
func SanitizeUpstreamError(msg, secret string) string {                                                              // | || [B.3] FN_SE     ||
    s := strings.ReplaceAll(strings.ReplaceAll(msg, "\n", " "), "\r", " ")                                           // | || [B.3] FLAT_S    ||
    if secret != "" {                                                                                                // | || [B.3] CHK_SEC   ||
        s = strings.ReplaceAll(s, secret, "<REDACTED>")                                                              // | || [B.3] RED_SEC   ||
    }                                                                                                                // | || [B.3] END_SEC   ||
    if len(s) > MaxSanitizedErrBytes {                                                                               // | || [B.3] CHK_LEN   ||
        s = s[:MaxSanitizedErrBytes] + "..."                                                                         // | || [B.3] CUT_LEN   ||
    }                                                                                                                // | || [B.3] END_LEN   ||
    return s                                                                                                         // | || [B.3] RET_SE    ||
}                                                                                                                    // | || [B.3] FN_SEE    ||
                                                                                                                     // | || [B.3] SP_1      ||
// RecordRouteFlight writes last_route.json and appends to a bounded 64-line route_history.jsonl.                    // | || [B.3] DOC_RF    ||
func RecordRouteFlight(stateDir string, rec RouteReceipt) {                                                          // | || [B.3] FN_RF     ||
    if strings.TrimSpace(stateDir) == "" {                                                                           // | || [B.3] CHK_DIR   ||
        return                                                                                                       // | || [B.3] RET_ND    ||
    }                                                                                                                // | || [B.3] END_DIR   ||
    _ = os.MkdirAll(stateDir, 0o755)                                                                                 // | || [B.3] MK_SD     ||
    if pretty, err := json.MarshalIndent(rec, "", "  "); err == nil {                                                // | || [B.3] MAR_PR    ||
        lastPath := filepath.Join(stateDir, "last_route.json")                                                       // | || [B.3] P_LAST    ||
        _, _ = WriteFileIfChanged(lastPath, append(pretty, '\n'), 0o644)                                             // | || [B.3] WR_LAST   ||
    }                                                                                                                // | || [B.3] END_PR    ||
    compact, err := json.Marshal(rec)                                                                                // | || [B.3] MAR_CMP   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_CMP   ||
        return                                                                                                       // | || [B.3] RET_CMP   ||
    }                                                                                                                // | || [B.3] END_CMP   ||
    histPath := filepath.Join(stateDir, "route_history.jsonl")                                                       // | || [B.3] P_HIST    ||
    var lines []string                                                                                               // | || [B.3] VAR_LNS   ||
    if existing, err := os.ReadFile(histPath); err == nil {                                                          // | || [B.3] RD_HIST   ||
        for _, l := range strings.Split(strings.TrimSpace(string(existing)), "\n") {                                 // | || [B.3] LP_H      ||
            if strings.TrimSpace(l) != "" {                                                                          // | || [B.3] CHK_HL    ||
                lines = append(lines, l)                                                                             // | || [B.3] ADD_HL    ||
            }                                                                                                        // | || [B.3] END_HL    ||
        }                                                                                                            // | || [B.3] END_LPH   ||
    }                                                                                                                // | || [B.3] END_RDH   ||
    lines = append(lines, string(compact))                                                                           // | || [B.3] APP_NEW   ||
    if len(lines) > MaxRouteHistoryLines {                                                                           // | || [B.3] CHK_RING  ||
        lines = lines[len(lines)-MaxRouteHistoryLines:]                                                              // | || [B.3] CUT_RING  ||
    }                                                                                                                // | || [B.3] END_RING  ||
    _, _ = WriteFileIfChanged(histPath, []byte(strings.Join(lines, "\n")+"\n"), 0o644)                               // | || [B.3] WR_HIST   ||
}                                                                                                                    // | || [B.3] FN_RFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps payload cleaning, local model caching, and safe route history neat and bounded.  : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Encapsulates pure wire transforms, RWMutex tag caching, and ring logs   : || [B.4] ENGINE    ||
// ||   :   away from HTTP server plumbing so unit tests exercise every boundary deterministically.                     : ||                 ||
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
// || | - [A.1] [VERIFY]   Bounds Calipers       : `VerifyProxyAdaptCalipers()` pins Rev 5, width ladder & 64-line cap. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `ProxyAdaptBoundsProbe()` & `PreflightProxyAdapt()` test scrub/wire. | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : `ProxyAdaptTriadGate()` enforces +1 / 0 / -1 / NULL-HALT interlock.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   External Test Spec    : `tests/unit/era_test.go` (`go test -race`) & `@audit_contract`.      | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification Helper | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
// VerifyProxyAdaptCalipers returns true iff all immutable adapter bounds remain consistent.                         // | || [A.1] DOC_CAL   ||
func VerifyProxyAdaptCalipers() bool {                                                                               // | || [A.1] FN_CAL    ||
    return ProxyAdaptInterfaceRev == 5 &&                                                                            // | || [A.1] REV_PIN   ||
        (ProxyAdaptWordMinBits/2) == ProxyAdaptTritMinLanes &&                                                       // | || [A.1] LAD_MIN   ||
        (ProxyAdaptTritMaxLanes*2) == ProxyAdaptWordMaxBits &&                                                       // | || [A.1] LAD_MAX   ||
        ProxyAdaptFallbackMinCap > 0 &&                                                                              // | || [A.1] ENV_NZ    ||
        ProxyAdaptFallbackMinCap <= ProxyAdaptIdealCap &&                                                            // | || [A.1] ENV_MID   ||
        ProxyAdaptIdealCap <= ProxyAdaptMaxCap &&                                                                    // | || [A.1] ENV_HI    ||
        MaxRouteHistoryLines == 64 &&                                                                                // | || [A.1] HIST_PIN  ||
        DefaultTagCacheTTL > 0                                                                                     // ==| || [A.1] TTL_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Wire Adapter Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------+ || [A.2] AUDIT     ||
// ProxyAdaptBoundsProbe verifies caller capacity lies inside [ProxyAdaptFallbackMinCap ..= Max].                    // | || [A.2] DOC_BP    ||
func ProxyAdaptBoundsProbe(capVal uint32) EraStatus {                                                                // | || [A.2] BOUNDS    ||
    if capVal < ProxyAdaptFallbackMinCap || capVal > ProxyAdaptMaxCap {                                              // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
                                                                                                                     // | || [A.2] SP_1      ||
// PreflightProxyAdapt verifies payload adaptation, secret scrubbing, and local tag filtering.                       // | || [A.2] DOC_SA    ||
func PreflightProxyAdapt() error {                                                                                   // | || [A.2] SELF      ||
    if !VerifyProxyAdaptCalipers() {                                                                                 // | || [A.2] CAL_CHK   ||
        return errors.New("proxy_adapt preflight failed: static caliper bounds drifted")                             // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    raw, err := PrepareUpstreamPayload("google_ai_studio", "gemma-4-31b-it", map[string]any{                         // | || [A.2] MK_PAY    ||
        "model":   "silas-gemma",                                                                                    // | || [A.2] P_MOD     ||
        "options": map[string]any{"num_ctx": 8192},                                                                  // | || [A.2] P_OPT     ||
        "tools":   []string{"boot"},                                                                                 // | || [A.2] P_TLS     ||
    })                                                                                                               // | || [A.2] P_END     ||
    txt := string(raw)                                                                                               // | || [A.2] TXT_PAY   ||
    if err != nil || strings.Contains(txt, `"options"`) || !strings.Contains(txt, `"tools"`) {                       // | || [A.2] CHK_PAY   ||
        return errors.New("proxy_adapt preflight failed: payload normalization drifted")                             // | || [A.2] ERR_PAY   ||
    }                                                                                                                // | || [A.2] END_PAY   ||
    scrubbed := SanitizeUpstreamError("denied token super_secret_xyz", "super_secret_xyz")                           // | || [A.2] DO_SCR    ||
    if strings.Contains(scrubbed, "super_secret_xyz") || !strings.Contains(scrubbed, "<REDACTED>") {                 // | || [A.2] CHK_SCR   ||
        return errors.New("proxy_adapt preflight failed: secret sanitizer leaked token")                             // | || [A.2] ERR_SCR   ||
    }                                                                                                                // | || [A.2] END_SCR   ||
    pol := DefaultEnvelopePolicy().Compaction                                                                        // | || [A.2] GET_POL   ||
    bigTool := strings.Repeat("A", 3200)                                                                             // | || [A.2] BIG_TL    ||
    msgs := []any{                                                                                                   // | || [A.2] MK_MSGS   ||
        map[string]any{"role": "system", "content": "Silas Oren"},                                                   // | || [A.2] M_SYS     ||
        map[string]any{"role": "user", "content": "goal"},                                                           // | || [A.2] M_USR     ||
        map[string]any{"role": "tool", "content": bigTool},                                                          // | || [A.2] M_TL      ||
        map[string]any{"role": "user", "content": "recent"},                                                         // | || [A.2] M_REC     ||
    }                                                                                                                // | || [A.2] END_MSGS  ||
    pol.PreserveRecentMsgs = 1                                                                                       // | || [A.2] SET_PR1   ||
    _, cRec := AutoCompactMessages(msgs, 900, 100, pol)                                                              // | || [A.2] DO_AC     ||
    if cRec.Mode != "ideal_tool_prune" || cRec.PrunedTools != 1 {                                                    // | || [A.2] CHK_AC    ||
        return errors.New("proxy_adapt preflight failed: ideal tool pruning did not trigger")                        // | || [A.2] ERR_AC    ||
    }                                                                                                                // | || [A.2] END_AC    ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// ProxyAdaptTriadGate validates upstream adapter payload readiness behind PreflightProxyAdapt.                      // | || [A.3] DOC_TG    ||
func ProxyAdaptTriadGate(targetModel string, origReq map[string]any) EraStatus {                                     // | || [A.3] TRIAD_FN  ||
    if PreflightProxyAdapt() != nil {                                                                                // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if origReq == nil {                                                                                              // | || [A.3] NIL_CHK   ||
        return StatusAwait                                                                                           // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if strings.TrimSpace(targetModel) == "" {                                                                        // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on valid payload or Await (0) on empty standby.              : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects blank target models cleanly with StatusRollback (-1).                     : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : Sanitizer or caliper failure inside PreflightProxyAdapt traps closed (-2).        : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Bench & Audit Contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | Validate external tests cleanly under `tests/unit/era_test.go` via `go test -count=1 -race ./tests/...`:        | || [A.4] TEST_CMD  ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Proves secrets never leak into logs and tools/images pass untouched across providers.  : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Exercises payload cloning, RWMutex tag caching, and error scrubbing     : || [A.4] ENGINE    ||
// ||   :   in memory before AUDIT --> CLOSING clears Block 5 execution.                                                : ||                 ||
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
// || | - [C.1] [EXEC] Exec Procedures & Entry   : `ExecuteProxyAdaptCheck()` gating wire preparation cleanly.          | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status        : `IsProxyAdaptReady()`, `ProxyAdaptStatusLabel()` ("READY"/"UNAVAIL"). | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch Positions   : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & batons.    | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal & WHY      : `ProxyAdaptModuleID` + Dual-Audience WHY + `@closing_contract`.      | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key (Triadic)        : Derived `@scripture_third_key` (`open:WEB`) in SANCTUARY.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Live Audit-Gated Wire Payload Preparation | Z=0 EXEC ]------------------------------------------+ || [C.1] EXEC      ||
// ExecuteProxyAdaptCheck gates PrepareUpstreamPayload through Block 4 ProxyAdaptTriadGate.                          // | || [C.1] DOC_EX    ||
func ExecuteProxyAdaptCheck(provider, targetModel string, origReq map[string]any) ([]byte, error) {                  // | || [C.1] FN_EX     ||
    st := ProxyAdaptTriadGate(targetModel, origReq)                                                                  // | || [C.1] EX_GATE   ||
    if st != StatusProceed {                                                                                         // | || [C.1] EX_OKCHK  ||
        return nil, ErrAdapterPayload                                                                                // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return PrepareUpstreamPayload(provider, targetModel, origReq)                                                    // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsProxyAdaptReady returns true when PreflightProxyAdapt() passes cleanly.                                         // | || [C.2] DOC_RDY   ||
func IsProxyAdaptReady() bool {                                                                                      // | || [C.2] FN_RDY    ||
    return PreflightProxyAdapt() == nil                                                                              // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] FN_RDYE   ||
                                                                                                                     // | || [C.2] SP_1      ||
// ProxyAdaptStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                       // | || [C.2] DOC_STS   ||
func ProxyAdaptStatusLabel() string {                                                                                // | || [C.2] FN_STS    ||
    if IsProxyAdaptReady() {                                                                                         // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Payloads normalized, 2s tag cache race-safe, error sanitizer redacts 100% )         | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil request standby or empty local Ollama tag list on cold boot )                   | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Empty target model or invalid JSON rejected cleanly without leaking upstream errs ) | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Secret redaction leak or caliper drift inside PreflightProxyAdapt locks closed )    | || [C.3] POS_4     ||
// || | - batons   : era/proxy.go | state/last_route.json | state/route_history.jsonl | tests/unit/era_test.go          | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// ProxyAdaptModuleID publishes the dot-separated module identity matching Block 1 @id.                              // | || [C.4] DOC_ID    ||
const ProxyAdaptModuleID string = "omnicode.open_source_era.era.proxy_adapt"                                         // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Guarantees requests translate cleanly and route logs stay small and secret-free.       : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Hosts ExecuteProxyAdaptCheck, IsProxyAdaptReady & ProxyAdaptModuleID.    : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Joshua 8:19 (open:WEB) [C24.190[+0--0]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "The ambush arose quickly out of their place, and they ran as soon as he had stretched out his hand, and    : || [C.5] THIRD_TXT ||
// ||   :   entered into the city, and took it; and they hurried and set the city on fire."                             : ||                 ||
// ||   :   Triadic origin: [C56.65[-+0-+] + [C69.67[-+000] -> [C24.190[+0--0]]                                         : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
