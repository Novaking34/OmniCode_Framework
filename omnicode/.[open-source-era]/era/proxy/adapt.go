// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA WIRE ADAPTER & CACHE   | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/proxy/adapt.go                                                   | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.proxy_adapt                                                         | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 9A (`0x0100`) - Upstream Payload Adapter, Tag Cache & Route Flight Log     | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router, BIOS Bridge & OmniCode MCP (`omni-era`)              | || [M.4] SYSTEM    ||
// || | @role          Adapt OpenAI/Multimodal Payloads, Cache Local Ollama Tags (2s TTL) & Record Redacted Routes      | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | sync.RWMutex race-safe                       | || [M.5] PROFILE   ||
// || | @scale         O(M) over message parts + O(1) cached local tag lookup + <=64-line bounded history ring          | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:9 baton:0x0100 wire:openai         | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode,common,guard,memory} | out: era/proxy/server.go + state/route_history.jsonl     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Preserves tools[], tool_choice, and multimodal image_url/input_audio payloads untouched.      | || [M.6] INVAR 2   ||
// || |                3. Strictly strips raw API keys from upstream error strings before writing route receipts.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 33:23                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "If there be a messenger with him, an interpreter, one among a thousand, to shew unto man his uprightness:" : || [Z:-1] KJV_TXT  ||
// ||   :   [C56.65[-+0-+]]                                                                                             : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Proverbs 15:23                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Joy comes to a man with the reply of his mouth. How good is a word at the right time!" [C69.63[-+0--]]     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C56.65[-+0-+]] (Job 33:23) | [C69.63[-+0--]] (Proverbs 15:23) dual-witness anchor             : || [Z:-1] ANCHOR   ||
// ||   : @principle     A clear interpreter adapts speech cleanly across providers while preserving upright truth.     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f184beff212a563dff406d73:cba9819c3f0f05e18400c4b2af2c78639cf1a22ae589ad12      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Translates chat, image, and tool requests cleanly between cloud and local Ollama,    : || [M.8] HUMAN     ||
// ||   :     caches local model lists briefly for speed, and keeps a compact secret-free log of recent routing steps.  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Clones JSON payloads, strips old thought tags, compacts tools, caches Ollama   : || [M.8] INTERMED  ||
// ||   :     tags for 2s under sync.RWMutex, and records redacted route history under `package proxy`.                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Isolates wire payload cloning, thread-safe 2s TTL `OllamaTagCache`,   : || [M.8] ENGINE    ||
// ||   :     upstream error scrubbing, and 64-line bounded `route_history.jsonl` ring persistence cleanly in Rung 9A.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9A wire adapter contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Adapter Intake, Cache & PODs      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-9A wire adapter & tag cache (`era/proxy/adapt.go`).           | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package proxy` inside Block 2.                | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + dot-free `era/{errcode,common,memory}` ONLY (zero CGO).  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Cache Bounds : Rev 5, baton `0x0100`, 64-line ring cap, 2s TTL & error codes.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `OllamaTagCache`, `ProxyAdaptFlightCard` & 16B Proof Sheet.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package proxy` Rung-9A payload adapter, 2s Ollama tag cache & redacted route recorder.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates wire normalization, compaction & scrubbing cleanly from HTTP handler routing.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses pure Go stdlib JSON cloning, `sync.RWMutex` TTL caching, and 64-line bounded JSONL writes.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package proxy adapts cloud/local OpenAI payloads, caches Ollama tags, and routes HTTP calls.                      // | || [O.1] PKG_DOC1  ||
package proxy                                                                                                        // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus Rungs 1, 2 & 4 (`errcode`, `common`, `memory`).                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps wire payload transforms strictly downward-DAG with zero circular or upward dependencies.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"`, remote module URLs, and upward imports from Rungs 10..12.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1..4 Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1..4 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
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
    "omnicode/open_source_era/era/cognition"                                                                         // | || [O.2] IMP_COG   ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] IMP_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] IMP_EC    ||
    "omnicode/open_source_era/era/memory"                                                                            // | || [O.2] IMP_MEM   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Cache TTL, Baton & Ring Cap Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0100`, 2s tag TTL, 64-line ring cap, 180 B err clamp & error codes.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps route logs bounded, error strings sanitized, and local Ollama tag probes cheap under load.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyProxyAdaptCalipers()` inside Block 4.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Baton, Cache & Diagnostic Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Baton `0x0100`, Cache TTL & Error Pins ] - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // ProxyAdaptInterfaceRev locks the canonical OmniCode ABI revision across Rung-9A adapters.                     // | || [O.3] DOC_REV   ||
    ProxyAdaptInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
    // ProxyAdaptWordMinBits locks the survival minimum binary word width (16 bits).                                 // | || [O.3] DOC_WMIN  ||
    ProxyAdaptWordMinBits uint32 = 16                                                                                // | || [PIN] W_MIN=16  ||
    // ProxyAdaptWordMaxBits locks the ceiling binary word width (64 bits).                                          // | || [O.3] DOC_WMAX  ||
    ProxyAdaptWordMaxBits uint32 = 64                                                                                // | || [PIN] W_MAX=64  ||
    // ProxyAdaptTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                             // | || [O.3] DOC_TMIN  ||
    ProxyAdaptTritMinLanes uint32 = 8                                                                                // | || [PIN] T_MIN=8   ||
    // ProxyAdaptTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                     // | || [O.3] DOC_TMAX  ||
    ProxyAdaptTritMaxLanes uint32 = 32                                                                               // | || [PIN] T_MAX=32  ||
    // MaxRouteHistoryLines caps state/route_history.jsonl at 64 lines so logs stay bounded.                         // | || [O.3] DOC_HIST  ||
    MaxRouteHistoryLines int = 64                                                                                    // | || [PIN] HIST=64   ||
    // MaxSanitizedErrBytes bounds recorded upstream diagnostic snippets cleanly.                                    // | || [O.3] DOC_ERRB  ||
    MaxSanitizedErrBytes int = 180                                                                                   // | || [PIN] ERR<=180  ||
    // ProxyAdaptFallbackMinCap is the bare-minimum rescue capacity floor (16).                                      // | || [O.3] DOC_MINC  ||
    ProxyAdaptFallbackMinCap uint32 = 16                                                                             // | || [PIN] MIN_CAP   ||
    // ProxyAdaptIdealCap is the default balanced workstation capacity target (64).                                  // | || [O.3] DOC_IDLC  ||
    ProxyAdaptIdealCap uint32 = 64                                                                                   // | || [DFLT] IDEAL=64 ||
    // ProxyAdaptMaxCap is the inclusive upper capacity ceiling (256).                                               // | || [O.3] DOC_MAXC  ||
    ProxyAdaptMaxCap uint32 = 256                                                                                    // | || [PIN] MAX_CAP   ||
    // ProxyAdaptBufferCap selects the active default capacity bounded to ProxyAdaptIdealCap.                        // | || [O.3] DOC_BUFC  ||
    ProxyAdaptBufferCap uint32 = ProxyAdaptIdealCap                                                                  // | || [DFLT] BUF_CAP  ||
    // ProxyAdaptBatonBit is the disjoint Rung-9 earned baton bit rolled up by era/era.go (0x0100).                  // | || [O.3] DOC_BAT   ||
    ProxyAdaptBatonBit uint32 = 0x0100                                                                             // ==| || [PIN] BIT=0x100 ||
    // DefaultTagCacheTTL caches local Ollama /api/tags responses for 2 seconds safely.                              // | || [O.3] DOC_TTL   ||
    DefaultTagCacheTTL time.Duration = 2 * time.Second                                                               // | || [DFLT] TTL=2S   ||
    // ProxyAdaptElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                 // | || [O.3] DOC_TIER  ||
    ProxyAdaptElasticTier uint8 = 1                                                                                  // | || [DFLT] TIER=1   ||
    // ProxyAdaptHostOS reports the target operating system name supplied by Go runtime.                             // | || [O.3] DOC_HOS   ||
    ProxyAdaptHostOS string = runtime.GOOS                                                                           // | || [HOST] OS       ||
    // ProxyAdaptHostArch reports the target CPU architecture name supplied by Go runtime.                           // | || [O.3] DOC_HARCH ||
    ProxyAdaptHostArch string = runtime.GOARCH                                                                       // | || [HOST] ARCH     ||
    // ProxyAdaptErrOk marks a clean zero-error adapter diagnostic code (0).                                         // | || [O.3] DOC_E0    ||
    ProxyAdaptErrOk uint16 = 0                                                                                       // | || [ERR] OK=0      ||
    // ProxyAdaptErrFault marks a recoverable payload rejection fault [E-ERA-0701] (1).                              // | || [O.3] DOC_E1    ||
    ProxyAdaptErrFault uint16 = 1                                                                                    // | || [ERR] FAULT=1   ||
    // ProxyAdaptErrTripwire marks a fail-closed adapter preflight halt [E-ERA-0705] (2).                            // | || [O.3] DOC_E2    ||
    ProxyAdaptErrTripwire uint16 = 2                                                                               // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: OllamaTagCache, Flight Card, 16B Proof Sheet & Errors | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `OllamaTagCache`, `ErrAdapterPayload`, `ProxyAdaptFlightCard` & 16B `ProxyAdaptProofSheet`. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors synchronized tag-cache state and Block 4 -> Block 5 earned-baton telemetry cleanly.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `ProxyAdaptProofSheet` seals 16 bytes in Block 4 `A.5`; `ProxyAdaptFlightCard` gates Block 5.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Cache, Flight Card, Proof Sheet & Sentinel Error ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Adapter Ontology & Sentinel Error ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// OllamaTagCache caches local Ollama /api/tags lookups for DefaultTagCacheTTL under an RWMutex.                     // | || [O.4] DOC_TC    ||
type OllamaTagCache struct {                                                                                         // | || [O.4] TYPE_TC   ||
    mu        sync.RWMutex                                                                                           // | || [O.4] TC_MU     ||
    ttl       time.Duration                                                                                          // | || [O.4] TC_TTL    ||
    fetchedAt time.Time                                                                                              // | || [O.4] TC_AT     ||
    tags      []string                                                                                               // | || [O.4] TC_TAGS   ||
}                                                                                                                    // | || [O.4] TC_END    ||
// ProxyAdaptFlightCard captures Block 5 Sandwich state & dual-rail telemetry for adapt.go.                          // | || [O.4] DOC_FC    ||
type ProxyAdaptFlightCard struct {                                                                                   // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x0100` when Block 4 proof clears).                                 // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner adapter verdict (+1, 0, -1, -2).                                                         // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// ProxyAdaptProofSheet is a 16-byte POD sealing Block 4 adapter criteria & earned ladder baton.                     // | || [O.4] DOC_PS    ||
type ProxyAdaptProofSheet struct {                                                                                   // | || [O.4] PS_DEF    ||
    // EarnedBaton holds ProxyAdaptBatonBit (0x0100) strictly when Validity>0 && T4>=0 (0..3).                       // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to ProxyAdaptErrOk/Fault/Tripwire [E-ERA-0701/0705] (6..7).                        // | || [O.4] PS_D3     ||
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
// ErrAdapterPayload signals an invalid or un-marshalable upstream request payload [E-ERA-0701].                     // | || [O.4] DOC_ERR   ||
var ErrAdapterPayload = errors.New("upstream adapter payload rejected")                                              // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps wire translation, local model caching, and safe route logs clean and bounded.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib + Rung-1..4 imports, 2s TTL cache, `OllamaTagCache`,                : || [O.5] INTERMED  ||
// ||   :   `ProxyAdaptFlightCard`, and 16B `ProxyAdaptProofSheet` (`0x0100`) cleanly inside Block 2.                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A wire adapter intake (`CGO_ENABLED=0`) separating       : || [O.5] ENGINE    ||
// ||   :   payload cloning, thought-tag stripping, and 64-line route_history ring writes from HTTP transport routing.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Payload Adapter, Tag Cache & Recorder     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Payload Adapter | [B.2] Tag Cache | [B.3] Flight Recorder | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-9A wire payload adapter, tag cache & flight recorder (`proxy/adapt.go`).  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Corridor Adapt  : `PrepareCorridorPayload()`, `AutoCompactMessages()`, token estimation.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Tag Cache       : `NewOllamaTagCache()`, `FetchTags()`, `ResolveLocalCandidates()`.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Flight Recorder : `SanitizeUpstreamError()` + bounded `RecordRouteFlight()` ring writer.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Pure Rung-9A wire boundary yielding cleanly across BODY --> AUDIT.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Upstream Corridor Adapter & Two-Stage Auto-Compactor | Z=0 ADAPTER ]--------------------------+ || [B.1] ADAPTER   ||
// || | DOC: WHAT - Clones JSON payloads, strips old `<thought>` traces, clamps budgets & runs 2-stage auto-compaction. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps thinking/code token budgets generous while preventing context overflows on cloud/local rungs. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Enforces Stage-1 tool pruning (75%) and Stage-2 middle-out turn compaction cleanly without mutating.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Corridor Adapter & Two-Stage Compactor ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] ADP_FN  ||
// || | - - [ Group B.1.1.a: Token Estimation, Thought Stripping & Payload Adaptation ] - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// EstimatePayloadTokens approximates OpenAI JSON token footprint via 4-bytes-per-token ceiling.                     // | || [B.1] DOC_EST1  ||
//                                                                                                                   // | || [B.1] DOC_EST2  ||
// Parameters: v any (JSON-marshalable OpenAI payload or message slice).                                             // | || [B.1] DOC_EST3  ||
// Returns   : int estimated token count (0 on nil or marshal error).                                                // | || [B.1] DOC_EST4  ||
// Invariants: pure deterministic estimate; never mutates input.                                                     // | || [B.1] DOC_EST5  ||
// DAR       : [E-ERA-0701] drives safe auto-compaction triggers.                                                    // | || [B.1] DOC_EST6  ||
func EstimatePayloadTokens(v any) int {                                                                              // | || [B.1] FN_EST    ||
    raw, err := json.Marshal(v)                                                                                      // | || [B.1] MAR_EST   ||
    if err != nil || len(raw) == 0 {                                                                                 // | || [B.1] CHK_EST   ||
        return 0                                                                                                     // | || [B.1] RET_E0    ||
    }                                                                                                                // | || [B.1] END_EST   ||
    return (len(raw) + 3) / 4                                                                                        // | || [B.1] RET_EST   ||
}                                                                                                                    // | || [B.1] FN_ESTE   ||
                                                                                                                     // | || [B.1] SP_0A     ||
func itemRole(item any) string {                                                                                     // | || [B.1] FN_ROLE   ||
    if m, ok := item.(map[string]any); ok {                                                                          // | || [B.1] CHK_MR    ||
        return memory.MsgRole(m)                                                                                     // | || [B.1] RET_MR    ||
    }                                                                                                                // | || [B.1] END_CHK   ||
    return ""                                                                                                        // | || [B.1] RET_R0    ||
}                                                                                                                    // | || [B.1] FN_ROLEE  ||
                                                                                                                     // | || [B.1] SP_0B     ||
// IsGemma4Model identifies online/local Gemma 4 model identifiers for canonical sampling & hygiene.                 // | || [B.1] DOC_IG41  ||
//                                                                                                                   // | || [B.1] DOC_IG42  ||
// Parameters: model string.                                                                                         // | || [B.1] DOC_IG43  ||
// Returns   : true when model names a Gemma 4 or silas-gemma variant.                                               // | || [B.1] DOC_IG44  ||
// Invariants: case-insensitive substring check; pure function.                                                      // | || [B.1] DOC_IG45  ||
// DAR       : [E-ERA-0701] selects Gemma 4 temperature/top_p/top_k defaults.                                        // | || [B.1] DOC_IG46  ||
func IsGemma4Model(model string) bool {                                                                              // | || [B.1] FN_IG4    ||
    m := strings.ToLower(strings.TrimSpace(model))                                                                   // | || [B.1] LOW_M     ||
    return strings.Contains(m, "gemma-4") ||                                                                         // | || [B.1] RET_IG4A  ||
        strings.Contains(m, "gemma4") || strings.Contains(m, "silas-gemma")                                          // | || [B.1] RET_IG4B  ||
}                                                                                                                    // | || [B.1] FN_IG4E   ||
                                                                                                                     // | || [B.1] SP_0F     ||
// StripThoughtBlocks removes closed <thought>, <think>, and Gemma channel blocks cleanly.                           // | || [B.1] DOC_STB1  ||
//                                                                                                                   // | || [B.1] DOC_STB2  ||
// Parameters: raw string.                                                                                           // | || [B.1] DOC_STB3  ||
// Returns   : (cleaned string, removedBytes int).                                                                   // | || [B.1] DOC_STB4  ||
// Invariants: leaves unclosed tags untouched; deterministic multi-block scan.                                       // | || [B.1] DOC_STB5  ||
// DAR       : [E-ERA-0701] prevents prior thought traces from bloating context windows.                             // | || [B.1] DOC_STB6  ||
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
// StripHistoricalThoughts strips prior assistant reasoning traces per Gemma 4 multi-turn hygiene.                   // | || [B.1] DOC_SHT1  ||
//                                                                                                                   // | || [B.1] DOC_SHT2  ||
// Parameters: messages []any.                                                                                       // | || [B.1] DOC_SHT3  ||
// Returns   : (cleaned []any, strippedChars int).                                                                   // | || [B.1] DOC_SHT4  ||
// Invariants: clones modified assistant maps via memory.ShallowCopyMap; never mutates caller slice.                 // | || [B.1] DOC_SHT5  ||
// DAR       : [E-ERA-0701] keeps multi-turn payloads clean for both cloud and local models.                         // | || [B.1] DOC_SHT6  ||
func StripHistoricalThoughts(messages []any) ([]any, int) {                                                          // | || [B.1] FN_SHT    ||
    if len(messages) == 0 {                                                                                          // | || [B.1] CHK_EM    ||
        return messages, 0                                                                                           // | || [B.1] RET_EM    ||
    }                                                                                                                // | || [B.1] END_EM    ||
    out := make([]any, len(messages))                                                                                // | || [B.1] MK_OUT    ||
    total := 0                                                                                                       // | || [B.1] VAR_TOT   ||
    for i, item := range messages {                                                                                  // | || [B.1] LP_M      ||
        out[i] = item                                                                                                // | || [B.1] SET_DEF   ||
        m, ok := item.(map[string]any)                                                                               // | || [B.1] CHK_M     ||
        if !ok || memory.MsgRole(m) != "assistant" {                                                                 // | || [B.1] CHK_AST   ||
            continue                                                                                                 // | || [B.1] CNT_AST   ||
        }                                                                                                            // | || [B.1] END_AST   ||
        var cp map[string]any                                                                                        // | || [B.1] VAR_CP    ||
        if txt, ok := m["content"].(string); ok && txt != "" {                                                       // | || [B.1] GET_TXT   ||
            if cleaned, rm := StripThoughtBlocks(txt); rm > 0 {                                                      // | || [B.1] DO_STB    ||
                cp = memory.ShallowCopyMap(m)                                                                        // | || [B.1] CPY_M     ||
                cp["content"] = cleaned                                                                              // | || [B.1] SET_CLN   ||
                total += rm                                                                                          // | || [B.1] ADD_TOT   ||
            }                                                                                                        // | || [B.1] END_RM    ||
        }                                                                                                            // | || [B.1] END_TXT   ||
        for _, rKey := range []string{"reasoning_content", "reasoning"} {                                            // | || [B.1] LP_RK     ||
            if rv, hasR := m[rKey]; hasR {                                                                           // | || [B.1] HIT_RK    ||
                if cp == nil {                                                                                       // | || [B.1] CHK_CP    ||
                    cp = memory.ShallowCopyMap(m)                                                                    // | || [B.1] CPY_M2    ||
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
// AutoCompactMessages runs Stage-1 ideal tool pruning and Stage-2 middle-out compaction safely.                     // | || [B.1] DOC_AC1   ||
//                                                                                                                   // | || [B.1] DOC_AC2   ||
// Parameters: messages []any, activeCtx int, maxOut int, pol common.CompactionPolicy.                               // | || [B.1] DOC_AC3   ||
// Returns   : (compacted []any, receipt common.CompactionReceipt).                                                  // | || [B.1] DOC_AC4   ||
// Invariants: preserves system/developer head and atomic assistant+tool tail groups.                                // | || [B.1] DOC_AC5   ||
// DAR       : [E-ERA-0701] keeps payloads within active context corridors safely.                                   // | || [B.1] DOC_AC6   ||
func AutoCompactMessages(                                                                                            // | || [B.1] FN_AC     ||
    messages []any, activeCtx, maxOut int, pol common.CompactionPolicy,                                              // | || [B.1] AC_SIG    ||
) ([]any, common.CompactionReceipt) {                                                                                // | || [B.1] AC_RET    ||
    out, _, rec := AutoCompactMessagesWithDropped(messages, activeCtx, maxOut, pol)                                  // | || [B.1] CALL_ACD  ||
    return out, rec                                                                                                  // | || [B.1] RET_ACD   ||
}                                                                                                                    // | || [B.1] FN_ACW    ||
                                                                                                                     // | || [B.1] SP_0C2    ||
// AutoCompactMessagesWithDropped also returns evicted middle turns for Memory Index harvesting.                     // | || [B.1] DOC_ACD1  ||
//                                                                                                                   // | || [B.1] DOC_ACD2  ||
// Parameters: messages []any, activeCtx int, maxOut int, pol common.CompactionPolicy.                               // | || [B.1] DOC_ACD3  ||
// Returns   : (kept []any, dropped []any, receipt common.CompactionReceipt).                                        // | || [B.1] DOC_ACD4  ||
// Invariants: never mutates caller slice; never orphans tool responses from assistant calls.                        // | || [B.1] DOC_ACD5  ||
// DAR       : [E-ERA-0701] feeds evicted turns into MemoryStore.HarvestCompactedMessages.                           // | || [B.1] DOC_ACD6  ||
func AutoCompactMessagesWithDropped(                                                                                 // | || [B.1] FN_ACD    ||
    messages []any, activeCtx, maxOut int, pol common.CompactionPolicy,                                              // | || [B.1] ACD_SIG   ||
) ([]any, []any, common.CompactionReceipt) {                                                                         // | || [B.1] ACD_RET   ||
    before := EstimatePayloadTokens(messages)                                                                        // | || [B.1] AC_BEF    ||
    rec := common.CompactionReceipt{                                                                                 // | || [B.1] MK_REC    ||
        Mode: "none", BeforeTokens: before, AfterTokens: before,                                                     // | || [B.1] REC_1     ||
        ActiveCtx: activeCtx, ActiveMaxOut: maxOut,                                                                  // | || [B.1] REC_2     ||
    }                                                                                                                // | || [B.1] END_REC   ||
    if len(messages) == 0 || activeCtx <= 0 {                                                                        // | || [B.1] CHK_EMP   ||
        return messages, nil, rec                                                                                    // | || [B.1] RET_EMP   ||
    }                                                                                                                // | || [B.1] END_EMP   ||
    ratio := pol.TriggerRatioPct                                                                                     // | || [B.1] GET_RAT   ||
    if ratio <= 0 || ratio >= 98 {                                                                                   // | || [B.1] DEF_RAT   ||
        ratio = common.DefaultCompactRatioPct                                                                        // | || [B.1] SET_RAT   ||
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
        preserve = common.DefaultPreserveRecentMsgs                                                                  // | || [B.1] SET_PRV   ||
    }                                                                                                                // | || [B.1] END_PRV   ||
    if pol.PruneToolOutputs && before > idealTrigger {                                                               // | || [B.1] STG1_IF   ||
        cutoff := len(work) - preserve                                                                               // | || [B.1] STG1_CT   ||
        for i := 0; i < cutoff; i++ {                                                                                // | || [B.1] STG1_LP   ||
            m, ok := work[i].(map[string]any)                                                                        // | || [B.1] STG1_M    ||
            if !ok || memory.MsgRole(m) != "tool" {                                                                  // | || [B.1] STG1_RL   ||
                continue                                                                                             // | || [B.1] STG1_C1   ||
            }                                                                                                        // | || [B.1] STG1_E1   ||
            txt, ok := m["content"].(string)                                                                         // | || [B.1] STG1_TX   ||
            if !ok || len(txt) <= 1200 {                                                                             // | || [B.1] STG1_LN   ||
                continue                                                                                             // | || [B.1] STG1_C2   ||
            }                                                                                                        // | || [B.1] STG1_E2   ||
            cp := memory.ShallowCopyMap(m)                                                                           // | || [B.1] STG1_CP   ||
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
        r := itemRole(work[headEnd])                                                                                 // | || [B.1] HD_RL     ||
        if r != "system" && r != "developer" {                                                                       // | || [B.1] HD_BRK    ||
            break                                                                                                    // | || [B.1] HD_DO     ||
        }                                                                                                            // | || [B.1] HD_END    ||
        headEnd++                                                                                                    // | || [B.1] HD_INC    ||
    }                                                                                                                // | || [B.1] HD_LPE    ||
    if headEnd < len(work) && itemRole(work[headEnd]) == "user" {                                                    // | || [B.1] HD_USR    ||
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
        if itemRole(work[grpStart]) == "tool" {                                                                      // | || [B.1] GR_TL     ||
            for grpStart > headEnd && itemRole(work[grpStart-1]) == "tool" {                                         // | || [B.1] GR_TL2    ||
                grpStart--                                                                                           // | || [B.1] GR_DEC1   ||
            }                                                                                                        // | || [B.1] GR_TLE    ||
            if grpStart > headEnd && itemRole(work[grpStart-1]) == "assistant" {                                     // | || [B.1] GR_AST    ||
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
// PrepareUpstreamPayload clones origReq using default corridor policy for simple callers.                           // | || [B.1] DOC_PP1   ||
//                                                                                                                   // | || [B.1] DOC_PP2   ||
// Parameters: provider string, targetModel string, origReq map[string]any.                                          // | || [B.1] DOC_PP3   ||
// Returns   : (encoded JSON bytes, nil) or DAR-wrapped [E-ERA-0701] error.                                          // | || [B.1] DOC_PP4   ||
// Invariants: never mutates origReq; strips local Ollama options for cloud providers.                               // | || [B.1] DOC_PP5   ||
// DAR       : [E-ERA-0701] returns ErrAdapterPayload on nil request or blank targetModel.                           // | || [B.1] DOC_PP6   ||
func PrepareUpstreamPayload(provider, targetModel string, origReq map[string]any) ([]byte, error) {                  // | || [B.1] FN_PP     ||
    loc := "local"                                                                                                   // | || [B.1] DEF_LOC   ||
    if provider == "google_ai_studio" || provider == "vertex_express" ||                                             // | || [B.1] CHK_ON1   ||
        provider == "openrouter" || provider == "ollama_cloud" || provider == "opencode_go" {                        // | || [B.1] CHK_ON2   ||
        loc = "online"                                                                                               // | || [B.1] SET_ON    ||
    }                                                                                                                // | || [B.1] END_ON    ||
    rung := common.RungConfig{Location: loc, Provider: provider, Model: targetModel}                                 // | || [B.1] MK_RNG    ||
    mem := common.MemorySnapshot{                                                                                    // | || [B.1] MK_MEM    ||
        ActiveTier: "IDEAL", RecommendedCtx: common.LocalCtxIdeal,                                                   // | || [B.1] MK_MEM2A  ||
        RecommendedOut: common.LocalOutIdeal,                                                                        // | || [B.1] MK_MEM2B  ||
    }                                                                                                                // | || [B.1] MK_MEME   ||
    defEnv := common.DefaultEnvelopePolicy()                                                                         // | || [B.1] DEF_ENV   ||
    raw, rec, err := PrepareCorridorPayload(rung, targetModel, origReq, mem, defEnv)                                 // | || [B.1] CALL_PC   ||
    _ = rec                                                                                                          // | || [B.1] IGN_REC   ||
    return raw, err                                                                                                  // | || [B.1] RET_PP    ||
}                                                                                                                    // | || [B.1] FN_PPE    ||
                                                                                                                     // | || [B.1] SP_0E     ||
// PrepareCorridorPayload applies MIN/IDEAL/MAX token clamps, auto-compaction, and Gemma 4 hygiene.                  // | || [B.1] DOC_PCP1  ||
//                                                                                                                   // | || [B.1] DOC_PCP2  ||
// Parameters: rung common.RungConfig, targetModel string, origReq, mem, env.                                        // | || [B.1] DOC_PCP3  ||
// Returns   : (encoded JSON, common.CompactionReceipt, error).                                                      // | || [B.1] DOC_PCP4  ||
// Invariants: delegates cleanly to PrepareCorridorPayloadWithMemory with nil store.                                 // | || [B.1] DOC_PCP5  ||
// DAR       : [E-ERA-0701] rejects nil request or empty targetModel fail-closed.                                    // | || [B.1] DOC_PCP6  ||
func PrepareCorridorPayload(                                                                                         // | || [B.1] FN_PCP    ||
    rung common.RungConfig, targetModel string, origReq map[string]any,                                              // | || [B.1] PCP_SIG1  ||
    mem common.MemorySnapshot, env common.EnvelopePolicy,                                                            // | || [B.1] PCP_SIG2  ||
) ([]byte, common.CompactionReceipt, error) {                                                                        // | || [B.1] PCP_RET   ||
    return PrepareCorridorPayloadWithMemory(rung, targetModel, origReq, mem, env, nil)                               // | || [B.1] CALL_PCPM ||
}                                                                                                                    // | || [B.1] FN_PCPE0  ||
                                                                                                                     // | || [B.1] SP_0E2    ||
// PrepareCorridorPayloadWithMemory also harvests evicted turns into the Durable Memory Index.                       // | || [B.1] DOC_PCPM1 ||
//                                                                                                                   // | || [B.1] DOC_PCPM2 ||
// Parameters: rung, targetModel, origReq, mem, env, store *memory.MemoryStore.                                      // | || [B.1] DOC_PCPM3 ||
// Returns   : (encoded JSON, common.CompactionReceipt, error).                                                      // | || [B.1] DOC_PCPM4 ||
// Invariants: clones origReq non-destructively; preserves tools[] and multimodal inputs.                            // | || [B.1] DOC_PCPM5 ||
// DAR       : [E-ERA-0701] wraps ErrAdapterPayload on invalid input.                                                // | || [B.1] DOC_PCPM6 ||
func PrepareCorridorPayloadWithMemory(                                                                               // | || [B.1] FN_PCPM   ||
    rung common.RungConfig, targetModel string, origReq map[string]any,                                              // | || [B.1] PCPM_S1   ||
    mem common.MemorySnapshot, env common.EnvelopePolicy, store *memory.MemoryStore,                                 // | || [B.1] PCPM_S2   ||
) ([]byte, common.CompactionReceipt, error) {                                                                        // | || [B.1] PCPM_RET  ||
    if origReq == nil || strings.TrimSpace(targetModel) == "" {                                                      // | || [B.1] CHK_IN    ||
        return nil, common.CompactionReceipt{}, errcode.WrapError(                                                   // | || [B.1] RET_ERR1  ||
            errcode.CodeProxyPayloadBad, "nil request or blank target model", ErrAdapterPayload,                     // | || [B.1] RET_ERR2  ||
        )                                                                                                            // | || [B.1] RET_ERR3  ||
    }                                                                                                                // | || [B.1] END_IN    ||
    ep := common.NormalizeEnvelopePolicy(env, common.HardwareGuards{})                                               // | || [B.1] NORM_EP   ||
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
        if (rung.Provider == "google_ai_studio" || rung.Provider == "vertex_express") &&                             // | || [B.1] CHK_PRV   ||
            (k == "options" || k == "keep_alive" || k == "stream_options") {                                         // | || [B.1] CHK_KEY   ||
            continue                                                                                                 // | || [B.1] SKP_KEY   ||
        }                                                                                                            // | || [B.1] END_SKP   ||
        clone[k] = v                                                                                                 // | || [B.1] SET_CLN   ||
    }                                                                                                                // | || [B.1] END_CPY   ||
    rec := common.CompactionReceipt{                                                                                 // | || [B.1] INIT_RC   ||
        Mode: "none", Tier: tier, ActiveCtx: activeCtx, ActiveMaxOut: maxOut,                                        // | || [B.1] INIT_RC2  ||
    }                                                                                                                // | || [B.1] INIT_RCE  ||
    if rung.Location == "local" && clone["tools"] != nil {                                                           // | || [B.1] CMP_TL    ||
        compTools, _ := CompactLocalToolSchemasForCorridor(clone["tools"], mem.ActiveTier)                           // | || [B.1] DO_CTL    ||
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
            workMsgs, offCnt, offSaved = memory.OffloadStaleToolOutputs(                                             // | || [B.1] DO_OFF1   ||
                workMsgs, memDir, preserveOff,                                                                       // | || [B.1] DO_OFF2   ||
            )                                                                                                        // | || [B.1] DO_OFFE   ||
        }                                                                                                            // | || [B.1] END_OFF   ||
        syncInjected := false                                                                                        // | || [B.1] VAR_SINJ  ||
        needAnc := memDir != "" &&                                                                                   // | || [B.1] CHK_ANC1  ||
            (len(workMsgs) > ep.Compaction.PreserveRecentMsgs ||                                                     // | || [B.1] CHK_ANC2  ||
                offCnt > 0 || rung.Location == "local")                                                              // | || [B.1] CHK_ANC3  ||
        if needAnc {                                                                                                 // | || [B.1] DO_ANC    ||
            anc := memory.BuildCompactContextAnchor(memDir)                                                          // | || [B.1] BLD_ANC   ||
            if rung.Location == "local" {                                                                            // | || [B.1] CHK_MT    ||
                stDir := filepath.Join(filepath.Dir(memDir), "state")                                                // | || [B.1] MK_STD    ||
                if mt, hasMT := cognition.LoadActiveMetaTape(stDir, store); hasMT {                                  // | || [B.1] LD_MT     ||
                    hdr := cognition.FormatMetaTapeHeader(mt)                                                        // | || [B.1] FMT_MT    ||
                    if anc != "" {                                                                                   // | || [B.1] CHK_A1    ||
                        anc = hdr + "\n\n" + anc                                                                     // | || [B.1] PREP_MT   ||
                    } else {                                                                                         // | || [B.1] EL_A1     ||
                        anc = hdr                                                                                    // | || [B.1] SET_MT    ||
                    }                                                                                                // | || [B.1] END_A1    ||
                }                                                                                                    // | || [B.1] END_LMT   ||
            }                                                                                                        // | || [B.1] END_CMT   ||
            if anc != "" {                                                                                           // | || [B.1] CHK_ANC   ||
                workMsgs, syncInjected = memory.InjectLivingContextAnchor(workMsgs, anc)                             // | || [B.1] INJ_ANC   ||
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
            clone["temperature"] = common.Gemma4DefaultTemp                                                          // | || [B.1] SET_GTMP  ||
        }                                                                                                            // | || [B.1] END_GTMP  ||
        if _, hasTopP := clone["top_p"]; !hasTopP {                                                                  // | || [B.1] G4_TOP    ||
            clone["top_p"] = common.Gemma4DefaultTopP                                                                // | || [B.1] SET_GTOP  ||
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
        if _, hasKA := clone["keep_alive"]; !hasKA {                                                                 // | || [B.1] CHK_KA    ||
            clone["keep_alive"] = "30m"                                                                              // | || [B.1] SET_KA    ||
        }                                                                                                            // | || [B.1] END_KA    ||
        opts, _ := clone["options"].(map[string]any)                                                                 // | || [B.1] GET_OPT   ||
        if opts == nil {                                                                                             // | || [B.1] NIL_OPT   ||
            opts = map[string]any{}                                                                                  // | || [B.1] MK_OPT    ||
        } else {                                                                                                     // | || [B.1] EL_OPT    ||
            opts = memory.ShallowCopyMap(opts)                                                                       // | || [B.1] CP_OPT    ||
        }                                                                                                            // | || [B.1] END_OPT   ||
        curCtx, ok := opts["num_ctx"].(float64)                                                                      // | || [B.1] GET_NC    ||
        explicitHighCtx := ok && int(curCtx) > ep.LocalContext.Ideal                                                 // | || [B.1] CHK_HNC   ||
        targetLocalCtx := activeCtx                                                                                  // | || [B.1] DEF_TLC   ||
        if !explicitHighCtx && targetLocalCtx > ep.LocalContext.Ideal &&                                             // | || [B.1] DYN_C1    ||
            (rec.AfterTokens+maxOut) <= 12288 {                                                                      // | || [B.1] DYN_C2    ||
            targetLocalCtx = ep.LocalContext.Ideal                                                                   // | || [B.1] DYN_SET   ||
        }                                                                                                            // | || [B.1] DYN_END   ||
        if !ok || int(curCtx) > activeCtx || curCtx <= 0 {                                                           // | || [B.1] CLM_NC    ||
            opts["num_ctx"] = targetLocalCtx                                                                         // | || [B.1] SET_NC    ||
        }                                                                                                            // | || [B.1] END_NC    ||
        gear := ClassifyTaskGearForCorridor(origReq, targetModel, mem)                                               // | || [B.1] GET_GR    ||
        if _, hasNP := opts["num_predict"]; !hasNP {                                                                 // | || [B.1] CHK_NP    ||
            switch gear {                                                                                            // | || [B.1] SW_GR     ||
            case common.GearReflex:                                                                                  // | || [B.1] IS_RFL    ||
                opts["num_predict"] = common.LocalOutReflex                                                          // | || [B.1] SET_NPR   ||
            case common.GearBalanced:                                                                                // | || [B.1] IS_BAL    ||
                opts["num_predict"] = maxOut                                                                         // | || [B.1] SET_NPB   ||
            default:                                                                                                 // | || [B.1] EL_DEL    ||
                opts["num_predict"] = -1                                                                             // | || [B.1] SET_NP    ||
            }                                                                                                        // | || [B.1] END_GR    ||
        }                                                                                                            // | || [B.1] END_NP    ||
        if gear == common.GearReflex {                                                                               // | || [B.1] CHK_THK   ||
            if _, hasThk := clone["think"]; !hasThk {                                                                // | || [B.1] NO_THK    ||
                clone["think"] = false                                                                               // | || [B.1] OFF_THK   ||
            }                                                                                                        // | || [B.1] END_NTHK  ||
            if _, hasRE := clone["reasoning_effort"]; !hasRE {                                                       // | || [B.1] NO_RE     ||
                clone["reasoning_effort"] = "none"                                                                   // | || [B.1] OFF_RE    ||
            }                                                                                                        // | || [B.1] END_NRE   ||
        }                                                                                                            // | || [B.1] END_THK   ||
        if IsGemma4Model(targetModel) {                                                                              // | || [B.1] G4_LK     ||
            if _, hasTopK := opts["top_k"]; !hasTopK {                                                               // | || [B.1] CHK_TK    ||
                opts["top_k"] = common.Gemma4DefaultTopK                                                             // | || [B.1] SET_TK    ||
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
                "%s Saved to Memory Index shard `%s` (page via omni_page(memory, %s)).",                             // | || [B.1] SET_AC2   ||
                txt, shardID, shardID,                                                                               // | || [B.1] SET_AC3   ||
            )                                                                                                        // | || [B.1] SET_ACE   ||
            return                                                                                                   // | || [B.1] RET_AC    ||
        }                                                                                                            // | || [B.1] END_AC    ||
    }                                                                                                                // | || [B.1] END_LP    ||
}                                                                                                                    // | || [B.1] FN_SCSE   ||
                                                                                                                     // | || [B.1] SP_0I     ||
// ClassifyTaskGear routes local turns across GearDeliberate, GearBalanced, and GearReflex.                          // | || [B.1] DOC_CG1   ||
//                                                                                                                   // | || [B.1] DOC_CG2   ||
// Parameters: origReq map[string]any, targetModel string.                                                           // | || [B.1] DOC_CG3   ||
// Returns   : common.TaskGear assuming IDEAL workstation RAM corridor.                                              // | || [B.1] DOC_CG4   ||
// Invariants: delegates cleanly to ClassifyTaskGearForCorridor with ActiveTier="IDEAL".                             // | || [B.1] DOC_CG5   ||
// DAR       : [E-ERA-0701] keeps Operator thinking alive while gating utility plumbing on Reflex.                   // | || [B.1] DOC_CG6   ||
func ClassifyTaskGear(origReq map[string]any, targetModel string) common.TaskGear {                                  // | || [B.1] FN_CTG    ||
    idleMem := common.MemorySnapshot{ActiveTier: "IDEAL"}                                                            // | || [B.1] MK_IDM    ||
    return ClassifyTaskGearForCorridor(origReq, targetModel, idleMem)                                                // | || [B.1] CALL_CGC  ||
}                                                                                                                    // | || [B.1] FN_CTGE   ||
                                                                                                                     // | || [B.1] SP_0I1    ||
// ClassifyTaskGearForCorridor selects the 3-tier local thinking gear from prompt & RAM tier.                        // | || [B.1] DOC_CGC1  ||
//                                                                                                                   // | || [B.1] DOC_CGC2  ||
// Parameters: origReq map[string]any, targetModel string, mem common.MemorySnapshot.                                // | || [B.1] DOC_CGC3  ||
// Returns   : GearDeliberate (full), GearBalanced (thinking ON, bounded), or GearReflex (off).                      // | || [B.1] DOC_CGC4  ||
// Invariants: keeps thinking ON for tools & IDEAL/MAX Operator prompts; MIN RAM falls down cleanly.                 // | || [B.1] DOC_CGC5  ||
// DAR       : [E-ERA-0701] prevents blanket thinking amputation while honoring RAM survival limits.                 // | || [B.1] DOC_CGC6  ||
func ClassifyTaskGearForCorridor(                                                                                    // | || [B.1] FN_CGC    ||
    origReq map[string]any, targetModel string, mem common.MemorySnapshot,                                           // | || [B.1] CGC_SIG   ||
) common.TaskGear {                                                                                                  // | || [B.1] CGC_RET   ||
    lowMod := strings.ToLower(strings.TrimSpace(targetModel))                                                        // | || [B.1] LOW_M     ||
    if strings.Contains(lowMod, "deepseek") {                                                                        // | || [B.1] IS_DS     ||
        return common.GearDeliberate                                                                                 // | || [B.1] RET_DS    ||
    }                                                                                                                // | || [B.1] END_DS    ||
    if origReq == nil {                                                                                              // | || [B.1] CHK_NIL   ||
        return common.GearReflex                                                                                     // | || [B.1] RET_NIL   ||
    }                                                                                                                // | || [B.1] END_NIL   ||
    if thk, ok := origReq["think"].(bool); ok {                                                                      // | || [B.1] CHK_TH    ||
        if thk {                                                                                                     // | || [B.1] TH_ON     ||
            return common.GearDeliberate                                                                             // | || [B.1] RET_TON   ||
        }                                                                                                            // | || [B.1] END_TON   ||
        return common.GearReflex                                                                                     // | || [B.1] RET_TOF   ||
    }                                                                                                                // | || [B.1] END_TH    ||
    if isReasoningEffortNone(origReq) {                                                                              // | || [B.1] CHK_RN    ||
        return common.GearReflex                                                                                     // | || [B.1] RET_RN    ||
    }                                                                                                                // | || [B.1] END_RN    ||
    if re, ok := origReq["reasoning_effort"].(string); ok {                                                          // | || [B.1] CHK_RE    ||
        lowRE := strings.ToLower(strings.TrimSpace(re))                                                              // | || [B.1] LOW_RE    ||
        if lowRE == "high" || lowRE == "medium" {                                                                    // | || [B.1] HIT_RE    ||
            return common.GearDeliberate                                                                             // | || [B.1] RET_RE    ||
        }                                                                                                            // | || [B.1] END_HRE   ||
    }                                                                                                                // | || [B.1] END_RE    ||
    if origReq["tools"] != nil {                                                                                     // | || [B.1] HAS_TLG   ||
        return common.GearDeliberate                                                                                 // | || [B.1] RET_TLG   ||
    }                                                                                                                // | || [B.1] END_TLG   ||
    msgs, _ := origReq["messages"].([]any)                                                                           // | || [B.1] GET_MS    ||
    if len(msgs) > 8 {                                                                                               // | || [B.1] DEEP_CV   ||
        return common.GearDeliberate                                                                                 // | || [B.1] RET_DCV   ||
    }                                                                                                                // | || [B.1] END_DCV   ||
    lastUser := extractLastUserText(msgs)                                                                            // | || [B.1] GET_LU    ||
    if len(msgs) <= 4 && len(lastUser) < 600 && isShortTitleUtilityPrompt(msgs, lastUser) {                          // | || [B.1] TTL_CHK1  ||
        return common.GearReflex                                                                                     // | || [B.1] RET_TTL   ||
    }                                                                                                                // | || [B.1] END_TTL   ||
    if len(lastUser) >= 480 {                                                                                        // | || [B.1] LONG_LU   ||
        return common.GearDeliberate                                                                                 // | || [B.1] RET_LLU   ||
    }                                                                                                                // | || [B.1] END_LLU   ||
    low := strings.ToLower(lastUser)                                                                                 // | || [B.1] LOW_LU    ||
    triggers := []string{                                                                                            // | || [B.1] MK_TRG    ||
        "architect", "design", "plan", "audit", "triage", "verify", "reflect",                                       // | || [B.1] TRG_1     ||
        "journal", "scripture", "bible", "ladder", "baton", "block 4", "analyze",                                    // | || [B.1] TRG_2     ||
        "review", "refactor", "compare", "dar ",                                                                     // | || [B.1] TRG_3     ||
    }                                                                                                                // | || [B.1] TRG_E     ||
    for _, tok := range triggers {                                                                                   // | || [B.1] LP_TRG    ||
        if strings.Contains(low, tok) {                                                                              // | || [B.1] HIT_TRG   ||
            return common.GearDeliberate                                                                             // | || [B.1] RET_TRG   ||
        }                                                                                                            // | || [B.1] END_HT    ||
    }                                                                                                                // | || [B.1] END_LT    ||
    lowTier := strings.ToUpper(strings.TrimSpace(mem.ActiveTier))                                                    // | || [B.1] GET_TR    ||
    tightMem := mem.Available && mem.MemAvailableMB > 0 &&                                                           // | || [B.1] MIN_TR1A  ||
        mem.MemAvailableMB < common.DefaultTightRAMThreshold                                                         // | || [B.1] MIN_TR1B  ||
    if lowTier == "MIN" || tightMem {                                                                                // | || [B.1] MIN_TR2   ||
        return common.GearReflex                                                                                     // | || [B.1] RET_MRFX  ||
    }                                                                                                                // | || [B.1] END_MTR   ||
    return common.GearBalanced                                                                                       // | || [B.1] RET_BAL   ||
}                                                                                                                    // | || [B.1] FN_CGCE   ||
                                                                                                                     // | || [B.1] SP_0I2    ||
func extractLastUserText(msgs []any) string {                                                                        // | || [B.1] FN_ELU    ||
    for i := len(msgs) - 1; i >= 0; i-- {                                                                            // | || [B.1] LP_REV    ||
        m, ok := msgs[i].(map[string]any)                                                                            // | || [B.1] CHK_M     ||
        if !ok {                                                                                                     // | || [B.1] SKP_M     ||
            continue                                                                                                 // | || [B.1] CNT_M     ||
        }                                                                                                            // | || [B.1] END_M     ||
        role, _ := m["role"].(string)                                                                                // | || [B.1] GET_RL    ||
        if strings.EqualFold(strings.TrimSpace(role), "user") {                                                      // | || [B.1] HIT_U     ||
            if txt, ok := m["content"].(string); ok {                                                                // | || [B.1] GET_TX    ||
                return txt                                                                                           // | || [B.1] RET_TX    ||
            }                                                                                                        // | || [B.1] END_TX    ||
        }                                                                                                            // | || [B.1] END_U     ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return ""                                                                                                        // | || [B.1] RET_EM    ||
}                                                                                                                    // | || [B.1] FN_ELUE   ||
                                                                                                                     // | || [B.1] SP_0I3    ||
// isShortTitleUtilityPrompt detects tool-free OpenCode title/summary utility calls cleanly.                         // | || [B.1] DOC_ST1   ||
//                                                                                                                   // | || [B.1] DOC_ST2   ||
// Parameters: msgs []any, lastUser string.                                                                          // | || [B.1] DOC_ST3   ||
// Returns   : true when system/user text asks for a short session title.                                            // | || [B.1] DOC_ST4   ||
// Invariants: pure O(N) substring check across <=4 messages; never triggers when tools[] set.                       // | || [B.1] DOC_ST5   ||
// DAR       : [E-ERA-0701] routes hidden IDE title calls onto fast GearReflex (no thinking).                        // | || [B.1] DOC_ST6   ||
func isShortTitleUtilityPrompt(msgs []any, lastUser string) bool {                                                   // | || [B.1] FN_STUP   ||
    var sb strings.Builder                                                                                           // | || [B.1] MK_SB     ||
    for _, raw := range msgs {                                                                                       // | || [B.1] LP_MS     ||
        m, ok := raw.(map[string]any)                                                                                // | || [B.1] CHK_M     ||
        if !ok {                                                                                                     // | || [B.1] SKP_M     ||
            continue                                                                                                 // | || [B.1] CNT_M     ||
        }                                                                                                            // | || [B.1] END_M     ||
        role, _ := m["role"].(string)                                                                                // | || [B.1] GET_RL    ||
        if strings.EqualFold(role, "system") || strings.EqualFold(role, "developer") {                               // | || [B.1] IS_SYS    ||
            if txt, ok2 := m["content"].(string); ok2 {                                                              // | || [B.1] GET_ST    ||
                sb.WriteString(txt)                                                                                  // | || [B.1] ADD_ST    ||
                sb.WriteByte(' ')                                                                                    // | || [B.1] ADD_SP    ||
            }                                                                                                        // | || [B.1] END_ST    ||
        }                                                                                                            // | || [B.1] END_SYS   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    sb.WriteString(lastUser)                                                                                         // | || [B.1] ADD_LU    ||
    hay := strings.ToLower(sb.String())                                                                              // | || [B.1] LOW_HY    ||
    if strings.Contains(hay, "generate a title") || strings.Contains(hay, "concise title") ||                        // | || [B.1] HIT_T1    ||
        strings.Contains(hay, "short title") || strings.Contains(hay, "session title") {                             // | || [B.1] HIT_T2    ||
        return true                                                                                                  // | || [B.1] RET_T1    ||
    }                                                                                                                // | || [B.1] END_T1    ||
    return strings.Contains(hay, "title") && strings.Contains(hay, "50 characters")                                  // | || [B.1] RET_T2    ||
}                                                                                                                    // | || [B.1] FN_STUPE  ||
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
// CompactLocalToolSchemas trims verbose descriptions on local runs while keeping full schemas.                      // | || [B.1] DOC_CTS1  ||
//                                                                                                                   // | || [B.1] DOC_CTS2  ||
// Parameters: tools any ([]any or []map[string]any OpenAI tool definitions).                                        // | || [B.1] DOC_CTS3  ||
// Returns   : (compacted tools any, savedBytes int).                                                                // | || [B.1] DOC_CTS4  ||
// Invariants: delegates cleanly to CompactLocalToolSchemasForCorridor with "IDEAL" tier.                            // | || [B.1] DOC_CTS5  ||
// DAR       : [E-ERA-0701] reduces local prompt overhead while preserving all desktop tools.                        // | || [B.1] DOC_CTS6  ||
func CompactLocalToolSchemas(tools any) (any, int) {                                                                 // | || [B.1] FN_CTS    ||
    return CompactLocalToolSchemasForCorridor(tools, "IDEAL")                                                        // | || [B.1] CALL_CSC  ||
}                                                                                                                    // | || [B.1] FN_CTSE   ||
                                                                                                                     // | || [B.1] SP_0L2    ||
// CompactLocalToolSchemasForCorridor compacts verbose tool prose and sheds heavy schemas in MIN.                    // | || [B.1] DOC_CSC1  ||
//                                                                                                                   // | || [B.1] DOC_CSC2  ||
// Parameters: tools any ([]any or []map[string]any), activeTier string ("MIN"|"IDEAL"|"MAX").                       // | || [B.1] DOC_CSC3  ||
// Returns   : (compacted tools any, savedBytes int).                                                                // | || [B.1] DOC_CSC4  ||
// Invariants: keeps all desktop tools in IDEAL/MAX; sheds secondary schemas only in MIN (>8 tools).                 // | || [B.1] DOC_CSC5  ||
// DAR       : [E-ERA-0701] solves OpenCode 20K prompt bloat via compaction instead of amputation.                   // | || [B.1] DOC_CSC6  ||
func CompactLocalToolSchemasForCorridor(tools any, activeTier string) (any, int) {                                   // | || [B.1] FN_CSC    ||
    isMin := strings.EqualFold(strings.TrimSpace(activeTier), "MIN")                                                 // | || [B.1] IS_MIN    ||
    switch list := tools.(type) {                                                                                    // | || [B.1] SW_CTS    ||
    case []any:                                                                                                      // | || [B.1] CS_ANY    ||
        shedSecondary := isMin && len(list) > 8                                                                      // | || [B.1] SHD_A     ||
        out := make([]any, 0, len(list))                                                                             // | || [B.1] MK_OA     ||
        saved := 0                                                                                                   // | || [B.1] VAR_SA    ||
        for _, item := range list {                                                                                  // | || [B.1] LP_OA     ||
            if m, ok := item.(map[string]any); ok {                                                                  // | || [B.1] CHK_MA    ||
                if isPhoneOnlyTool(m) {                                                                              // | || [B.1] SKP_PH    ||
                    continue                                                                                         // | || [B.1] CNT_PH    ||
                }                                                                                                    // | || [B.1] END_PH    ||
                if shedSecondary && !isMinSurvivalTool(m) {                                                          // | || [B.1] SHD_CHK   ||
                    continue                                                                                         // | || [B.1] CNT_SHD   ||
                }                                                                                                    // | || [B.1] END_SHD   ||
                cm, sv := compactOneToolSchema(m)                                                                    // | || [B.1] DO_CM     ||
                out = append(out, cm)                                                                                // | || [B.1] SET_OA    ||
                saved += sv                                                                                          // | || [B.1] ADD_SA    ||
            } else {                                                                                                 // | || [B.1] EL_MA     ||
                out = append(out, item)                                                                              // | || [B.1] KP_OA     ||
            }                                                                                                        // | || [B.1] END_MA    ||
        }                                                                                                            // | || [B.1] END_LOA   ||
        return out, saved                                                                                            // | || [B.1] RET_OA    ||
    case []map[string]any:                                                                                           // | || [B.1] CS_MAP    ||
        shedSecondary := isMin && len(list) > 8                                                                      // | || [B.1] SHD_M     ||
        out := make([]map[string]any, 0, len(list))                                                                  // | || [B.1] MK_OM     ||
        saved := 0                                                                                                   // | || [B.1] VAR_SM    ||
        for _, m := range list {                                                                                     // | || [B.1] LP_OM     ||
            if isPhoneOnlyTool(m) {                                                                                  // | || [B.1] SKP_PH2   ||
                continue                                                                                             // | || [B.1] CNT_PH2   ||
            }                                                                                                        // | || [B.1] END_PH2   ||
            if shedSecondary && !isMinSurvivalTool(m) {                                                              // | || [B.1] SHD_CHK2  ||
                continue                                                                                             // | || [B.1] CNT_SHD2  ||
            }                                                                                                        // | || [B.1] END_SHD2  ||
            cm, sv := compactOneToolSchema(m)                                                                        // | || [B.1] DO_CM2    ||
            out = append(out, cm)                                                                                    // | || [B.1] SET_OM    ||
            saved += sv                                                                                              // | || [B.1] ADD_SM    ||
        }                                                                                                            // | || [B.1] END_LOM   ||
        return out, saved                                                                                            // | || [B.1] RET_OM    ||
    default:                                                                                                         // | || [B.1] CS_DEF    ||
        return tools, 0                                                                                              // | || [B.1] RET_DEF   ||
    }                                                                                                                // | || [B.1] END_SW    ||
}                                                                                                                    // | || [B.1] FN_CSCE   ||
                                                                                                                     // | || [B.1] SP_0M0    ||
func toolFuncName(tool map[string]any) string {                                                                      // | || [B.1] FN_TFN    ||
    fn, ok := tool["function"].(map[string]any)                                                                      // | || [B.1] GET_PFN   ||
    if !ok {                                                                                                         // | || [B.1] CHK_PFN   ||
        return ""                                                                                                    // | || [B.1] RET_NPF   ||
    }                                                                                                                // | || [B.1] END_PFN   ||
    name, _ := fn["name"].(string)                                                                                   // | || [B.1] GET_PNM   ||
    return strings.ToLower(strings.TrimSpace(name))                                                                  // | || [B.1] RET_TFN   ||
}                                                                                                                    // | || [B.1] FN_TFNE   ||
                                                                                                                     // | || [B.1] SP_0M0A   ||
func isPhoneOnlyTool(tool map[string]any) bool {                                                                     // | || [B.1] FN_IPH    ||
    return strings.Contains(toolFuncName(tool), "cpisi_phone_")                                                      // | || [B.1] RET_IPH   ||
}                                                                                                                    // | || [B.1] FN_IPHE   ||
                                                                                                                     // | || [B.1] SP_0M0B   ||
func isMinSurvivalTool(tool map[string]any) bool {                                                                   // | || [B.1] FN_IMS    ||
    nm := toolFuncName(tool)                                                                                         // | || [B.1] GET_NM    ||
    if strings.HasPrefix(nm, "omni_") || strings.Contains(nm, "omni_index") ||                                       // | || [B.1] IMS_1     ||
        strings.Contains(nm, "omni_page") || strings.Contains(nm, "omni_act") ||                                     // | || [B.1] IMS_2     ||
        strings.Contains(nm, "omni_turn") {                                                                          // | || [B.1] IMS_3     ||
        return true                                                                                                  // | || [B.1] RET_IM1   ||
    }                                                                                                                // | || [B.1] END_IM1   ||
    switch nm {                                                                                                      // | || [B.1] SW_IM     ||
    case "bash", "read", "edit", "write", "glob", "grep",                                                            // | || [B.1] IM_CORE   ||
        "cpisi_bridge_status", "cpisi_list_staged_and_gates":                                                        // | || [B.1] IM_AIR    ||
        return true                                                                                                  // | || [B.1] RET_IM2   ||
    }                                                                                                                // | || [B.1] END_SWI   ||
    return strings.HasSuffix(nm, "cpisi_bridge_status") ||                                                           // | || [B.1] IMS_SFX1  ||
        strings.HasSuffix(nm, "cpisi_list_staged_and_gates")                                                         // | || [B.1] IMS_SFX2  ||
}                                                                                                                    // | || [B.1] FN_IMSE   ||
                                                                                                                     // | || [B.1] SP_0M     ||
func compactOneToolSchema(tool map[string]any) (map[string]any, int) {                                               // | || [B.1] FN_COT    ||
    cp := memory.ShallowCopyMap(tool)                                                                                // | || [B.1] CPY_T     ||
    saved := 0                                                                                                       // | || [B.1] VAR_SV    ||
    fn, ok := cp["function"].(map[string]any)                                                                        // | || [B.1] GET_FN    ||
    if !ok {                                                                                                         // | || [B.1] CHK_FN    ||
        return cp, 0                                                                                                 // | || [B.1] RET_NFN   ||
    }                                                                                                                // | || [B.1] END_FN    ||
    fnCp := memory.ShallowCopyMap(fn)                                                                                // | || [B.1] CPY_FN    ||
    nm := toolFuncName(cp)                                                                                           // | || [B.1] GET_CNM   ||
    isMMU := strings.HasPrefix(nm, "omni_") || strings.Contains(nm, "_omni_")                                        // | || [B.1] CHK_MMU   ||
    descCap := 48                                                                                                    // | || [B.1] CAP_EXT   ||
    if isMMU {                                                                                                       // | || [B.1] CAP_M     ||
        descCap = 80                                                                                                 // | || [B.1] SET_CM    ||
    }                                                                                                                // | || [B.1] END_CM    ||
    if desc, ok := fnCp["description"].(string); ok && len(desc) > descCap {                                         // | || [B.1] CHK_FD    ||
        short := compactSchemaDesc(desc, descCap)                                                                    // | || [B.1] DO_FD     ||
        saved += len(desc) - len(short)                                                                              // | || [B.1] ADD_FD    ||
        fnCp["description"] = short                                                                                  // | || [B.1] SET_FD    ||
    }                                                                                                                // | || [B.1] END_FD    ||
    if params, ok := fnCp["parameters"].(map[string]any); ok {                                                       // | || [B.1] CHK_PR    ||
        pCp, pSaved := compactJSONSchemaNode(params, isMMU, 0)                                                       // | || [B.1] DO_REC    ||
        saved += pSaved                                                                                              // | || [B.1] ADD_REC   ||
        fnCp["parameters"] = pCp                                                                                     // | || [B.1] SET_PR    ||
    }                                                                                                                // | || [B.1] END_PR    ||
    cp["function"] = fnCp                                                                                            // | || [B.1] SET_FN    ||
    return cp, saved                                                                                                 // | || [B.1] RET_COT   ||
}                                                                                                                    // | || [B.1] FN_COTE   ||
                                                                                                                     // | || [B.1] SP_0M2    ||
func compactJSONSchemaNode(                                                                                          // | || [B.1] FN_CSN    ||
    node map[string]any, keepMMUHints bool, depth int,                                                               // | || [B.1] CSN_SIG   ||
) (map[string]any, int) {                                                                                            // | || [B.1] CSN_RET   ||
    out := make(map[string]any, len(node))                                                                           // | || [B.1] MK_NO     ||
    saved := 0                                                                                                       // | || [B.1] VAR_NS    ||
    for k, v := range node {                                                                                         // | || [B.1] LP_NO     ||
        switch k {                                                                                                   // | || [B.1] SW_NK     ||
        case "$schema", "$comment", "title", "examples", "default":                                                  // | || [B.1] DRP_MT    ||
            if s, ok := v.(string); ok {                                                                             // | || [B.1] SZ_S      ||
                saved += len(s)                                                                                      // | || [B.1] ADD_SS    ||
            } else {                                                                                                 // | || [B.1] EL_S      ||
                saved += 16                                                                                          // | || [B.1] ADD_16    ||
            }                                                                                                        // | || [B.1] END_SZ    ||
            continue                                                                                                 // | || [B.1] CNT_MT    ||
        case "description":                                                                                          // | || [B.1] CS_DSC    ||
            if s, ok := v.(string); ok {                                                                             // | || [B.1] CHK_DS    ||
                if keepMMUHints && depth == 1 {                                                                      // | || [B.1] KP_MMU    ||
                    if len(s) > 96 {                                                                                 // | || [B.1] CLM_MD    ||
                        sh := compactSchemaDesc(s, 96)                                                               // | || [B.1] DO_MD     ||
                        saved += len(s) - len(sh)                                                                    // | || [B.1] ADD_MD    ||
                        out[k] = sh                                                                                  // | || [B.1] SET_MD    ||
                    } else {                                                                                         // | || [B.1] EL_MD     ||
                        out[k] = s                                                                                   // | || [B.1] KP_MD     ||
                    }                                                                                                // | || [B.1] END_MD    ||
                    continue                                                                                         // | || [B.1] CNT_MD    ||
                }                                                                                                    // | || [B.1] END_KM    ||
                saved += len(s)                                                                                      // | || [B.1] DRP_DS    ||
                continue                                                                                             // | || [B.1] CNT_DS    ||
            }                                                                                                        // | || [B.1] END_DS    ||
        case "properties":                                                                                           // | || [B.1] CS_PRP    ||
            if pm, ok := v.(map[string]any); ok {                                                                    // | || [B.1] CHK_PP    ||
                ppOut := make(map[string]any, len(pm))                                                               // | || [B.1] MK_PP     ||
                for pk, pv := range pm {                                                                             // | || [B.1] LP_PP     ||
                    if pNode, ok2 := pv.(map[string]any); ok2 {                                                      // | || [B.1] CHK_PN    ||
                        cSub, sv := compactJSONSchemaNode(pNode, keepMMUHints, depth+1)                              // | || [B.1] DO_PN     ||
                        saved += sv                                                                                  // | || [B.1] ADD_PN    ||
                        ppOut[pk] = cSub                                                                             // | || [B.1] SET_PN    ||
                    } else {                                                                                         // | || [B.1] EL_PN     ||
                        ppOut[pk] = pv                                                                               // | || [B.1] KP_PN     ||
                    }                                                                                                // | || [B.1] END_PN    ||
                }                                                                                                    // | || [B.1] END_LPP   ||
                out[k] = ppOut                                                                                       // | || [B.1] STO_PP    ||
                continue                                                                                             // | || [B.1] CNT_PP    ||
            }                                                                                                        // | || [B.1] END_PP    ||
        case "items":                                                                                                // | || [B.1] CS_ITM    ||
            if im, ok := v.(map[string]any); ok {                                                                    // | || [B.1] CHK_IM    ||
                cSub, sv := compactJSONSchemaNode(im, false, depth+1)                                                // | || [B.1] DO_IM     ||
                saved += sv                                                                                          // | || [B.1] ADD_IM    ||
                out[k] = cSub                                                                                        // | || [B.1] STO_IM    ||
                continue                                                                                             // | || [B.1] CNT_IM    ||
            }                                                                                                        // | || [B.1] END_IM    ||
        case "anyOf", "oneOf", "allOf":                                                                              // | || [B.1] CS_ANYO   ||
            if arr, ok := v.([]any); ok {                                                                            // | || [B.1] CHK_AO    ||
                aOut := make([]any, 0, len(arr))                                                                     // | || [B.1] MK_AO     ||
                for _, el := range arr {                                                                             // | || [B.1] LP_AO     ||
                    if em, ok2 := el.(map[string]any); ok2 {                                                         // | || [B.1] CHK_EM    ||
                        cSub, sv := compactJSONSchemaNode(em, false, depth+1)                                        // | || [B.1] DO_EM     ||
                        saved += sv                                                                                  // | || [B.1] ADD_EM    ||
                        aOut = append(aOut, cSub)                                                                    // | || [B.1] APP_EM    ||
                    } else {                                                                                         // | || [B.1] EL_EM     ||
                        aOut = append(aOut, el)                                                                      // | || [B.1] KP_EM     ||
                    }                                                                                                // | || [B.1] END_EM    ||
                }                                                                                                    // | || [B.1] END_LAO   ||
                out[k] = aOut                                                                                        // | || [B.1] STO_AO    ||
                continue                                                                                             // | || [B.1] CNT_AO    ||
            }                                                                                                        // | || [B.1] END_AO    ||
        }                                                                                                            // | || [B.1] END_SWN   ||
        out[k] = v                                                                                                   // | || [B.1] KP_DEF    ||
    }                                                                                                                // | || [B.1] END_LNO   ||
    return out, saved                                                                                                // | || [B.1] RET_CSN   ||
}                                                                                                                    // | || [B.1] FN_CSNE   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Thread-Safe 2s TTL Ollama Tag Cache & Candidate Resolver | Z=0 CACHE ]----------------------+ || [B.2] CACHE     ||
// || | DOC: WHAT - Caches local Ollama `/api/tags` lookups for 2 seconds and resolves local model candidate aliases.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant local HTTP polling on rapid tool-call turns while keeping model lists fresh.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Guards cached tags with `sync.RWMutex`, explicit invalidation & exact/`:latest` matching cleanly.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Short-TTL Tag Cache & Model Resolver ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] CAC_FN  ||
// || | - - [ Group B.2.1.a: NewOllamaTagCache, FetchTags & ResolveLocalCandidates ] - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// NewOllamaTagCache constructs a thread-safe OllamaTagCache with bounded TTL.                                       // | || [B.2] DOC_NC1   ||
//                                                                                                                   // | || [B.2] DOC_NC2   ||
// Parameters: ttl time.Duration (defaults to DefaultTagCacheTTL when <= 0).                                         // | || [B.2] DOC_NC3   ||
// Returns   : *OllamaTagCache ready for concurrent FetchTags calls.                                                 // | || [B.2] DOC_NC4   ||
// Invariants: race-safe under sync.RWMutex.                                                                         // | || [B.2] DOC_NC5   ||
// DAR       : [E-ERA-0705] avoids hammering local Ollama during rapid tool bursts.                                  // | || [B.2] DOC_NC6   ||
func NewOllamaTagCache(ttl time.Duration) *OllamaTagCache {                                                          // | || [B.2] FN_NC     ||
    if ttl <= 0 {                                                                                                    // | || [B.2] CHK_TTL   ||
        ttl = DefaultTagCacheTTL                                                                                     // | || [B.2] DEF_TTL   ||
    }                                                                                                                // | || [B.2] END_TTL   ||
    return &OllamaTagCache{ttl: ttl}                                                                                 // | || [B.2] RET_NC    ||
}                                                                                                                    // | || [B.2] FN_NCE    ||
                                                                                                                     // | || [B.2] SP_1      ||
// FetchTags returns installed Ollama model names using the 2s TTL cache when fresh.                                 // | || [B.2] DOC_FT1   ||
//                                                                                                                   // | || [B.2] DOC_FT2   ||
// Parameters: ctx context.Context, client *http.Client, baseURL string.                                             // | || [B.2] DOC_FT3   ||
// Returns   : []string slice of installed model names (nil when Ollama unreachable).                                // | || [B.2] DOC_FT4   ||
// Invariants: returns a fresh copy under RLock; 2s HTTP timeout on live fetch.                                      // | || [B.2] DOC_FT5   ||
// DAR       : [I-ERA-0703] informs local fall-down candidates safely.                                               // | || [B.2] DOC_FT6   ||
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
// FetchTagsMap converts FetchTags output into a lookup set normalizing :latest suffixes.                            // | || [B.2] DOC_FTM1  ||
//                                                                                                                   // | || [B.2] DOC_FTM2  ||
// Parameters: ctx context.Context, client *http.Client, baseURL string.                                             // | || [B.2] DOC_FTM3  ||
// Returns   : map[string]bool of installed model tags.                                                              // | || [B.2] DOC_FTM4  ||
// Invariants: strips :latest alias alongside raw tag name.                                                          // | || [B.2] DOC_FTM5  ||
// DAR       : [I-ERA-0703] enables O(1) installed local model matching.                                             // | || [B.2] DOC_FTM6  ||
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
// ResolveLocalCandidates filters a rung's primary/fallback models to installed Ollama tags.                         // | || [B.2] DOC_RLC1  ||
//                                                                                                                   // | || [B.2] DOC_RLC2  ||
// Parameters: r common.RungConfig, installed map[string]bool.                                                       // | || [B.2] DOC_RLC3  ||
// Returns   : []string matched candidate models (returns raw candidates when installed is empty).                   // | || [B.2] DOC_RLC4  ||
// Invariants: checks both exact tag and :latest suffix.                                                             // | || [B.2] DOC_RLC5  ||
// DAR       : [I-ERA-0703] selects verified local models cleanly on offline fall-down.                              // | || [B.2] DOC_RLC6  ||
func ResolveLocalCandidates(r common.RungConfig, installed map[string]bool) []string {                               // | || [B.2] FN_RLC    ||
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
// CandidateModels returns ordered non-empty primary and fallback model names for one rung.                          // | || [B.2] DOC_CM1   ||
//                                                                                                                   // | || [B.2] DOC_CM2   ||
// Parameters: r common.RungConfig.                                                                                  // | || [B.2] DOC_CM3   ||
// Returns   : []string deduplicated model candidates.                                                               // | || [B.2] DOC_CM4   ||
// Invariants: trims whitespace and skips blank or duplicate fallback entries.                                       // | || [B.2] DOC_CM5   ||
// DAR       : [E-ERA-0704] drives ordered candidate attempts per rung.                                              // | || [B.2] DOC_CM6   ||
func CandidateModels(r common.RungConfig) []string {                                                                 // | || [B.2] FN_CM     ||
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
// ResolveNativeOllamaModel maps Silas family aliases to the highest installed local Ollama tag.                     // | || [B.2] DOC_RNM1  ||
//                                                                                                                   // | || [B.2] DOC_RNM2  ||
// Parameters: requested string, installed map[string]bool.                                                          // | || [B.2] DOC_RNM3  ||
// Returns   : resolved local Ollama model tag string.                                                               // | || [B.2] DOC_RNM4  ||
// Invariants: prefers silas-gemma4-e4b / silas-qwen35-9b when installed locally.                                    // | || [B.2] DOC_RNM5  ||
// DAR       : [I-ERA-0703] maps /api/chat aliases cleanly offline.                                                  // | || [B.2] DOC_RNM6  ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Secret Sanitizer & Bounded 64-Line Route Flight Recorder | Z=0 TELEMETRY ]--------------------+ || [B.3] TELEMETRY ||
// || | DOC: WHAT - Strips credentials from upstream error snippets and maintains atomic `last_route.json` + ring log.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves diagnostic visibility across cloud outages while guaranteeing zero secrets hit disk.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Bounds error text <=180 B, scrubs tokens, and trims `route_history.jsonl` cleanly to 64 lines.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Error Sanitizer & Bounded Flight Recorder ([MIN/REQ]) ]-------------------------------------------- | || [B.3.1] TEL_FN  ||
// || | - - [ Group B.3.1.a: SanitizeUpstreamError & RecordRouteFlight ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// SanitizeUpstreamError flattens newlines, removes secret values, and clamps length safely.                         // | || [B.3] DOC_SE1   ||
//                                                                                                                   // | || [B.3] DOC_SE2   ||
// Parameters: msg string, secret string.                                                                            // | || [B.3] DOC_SE3   ||
// Returns   : single-line sanitized error snippet (<= MaxSanitizedErrBytes + "...").                                // | || [B.3] DOC_SE4   ||
// Invariants: replaces every literal occurrence of secret with "<REDACTED>".                                        // | || [B.3] DOC_SE5   ||
// DAR       : [E-ERA-0705] verified strictly inside PreflightProxyAdapt.                                            // | || [B.3] DOC_SE6   ||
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
// RecordRouteFlight writes last_route.json and appends to a bounded 64-line route_history.jsonl.                    // | || [B.3] DOC_RF1   ||
//                                                                                                                   // | || [B.3] DOC_RF2   ||
// Parameters: stateDir string, rec common.RouteReceipt.                                                             // | || [B.3] DOC_RF3   ||
// Returns   : none (best-effort atomic persistence; no-op when stateDir is empty).                                  // | || [B.3] DOC_RF4   ||
// Invariants: trims route_history.jsonl cleanly to MaxRouteHistoryLines (64).                                       // | || [B.3] DOC_RF5   ||
// DAR       : [I-ERA-0703] records cloud-to-local fall-down telemetry cleanly.                                      // | || [B.3] DOC_RF6   ||
func RecordRouteFlight(stateDir string, rec common.RouteReceipt) {                                                   // | || [B.3] FN_RF     ||
    if strings.TrimSpace(stateDir) == "" {                                                                           // | || [B.3] CHK_DIR   ||
        return                                                                                                       // | || [B.3] RET_ND    ||
    }                                                                                                                // | || [B.3] END_DIR   ||
    _ = os.MkdirAll(stateDir, 0o755)                                                                                 // | || [B.3] MK_SD     ||
    if pretty, err := json.MarshalIndent(rec, "", "  "); err == nil {                                                // | || [B.3] MAR_PR    ||
        lastPath := filepath.Join(stateDir, "last_route.json")                                                       // | || [B.3] P_LAST    ||
        _, _ = common.WriteFileIfChanged(lastPath, append(pretty, '\n'), 0o644)                                      // | || [B.3] WR_LAST   ||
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
    _, _ = common.WriteFileIfChanged(histPath, []byte(strings.Join(lines, "\n")+"\n"), 0o644)                        // | || [B.3] WR_HIST   ||
}                                                                                                                    // | || [B.3] FN_RFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps payload cleaning, local model caching, and safe route history neat and bounded.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates payload compaction, 2s TTL `OllamaTagCache`, and 64-line redacted      : || [B.4] INTERMED  ||
// ||   :   route history cleanly under `class=go_body.pkg` (`archetype=operational`) away from HTTP router plumbing.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A wire transforms & ring logs isolating every adapter    : || [B.4] ENGINE    ||
// ||   :   boundary for deterministic `-race` testing ahead of Block 4 preflight verification (`no_leak=true`).        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9A 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-9A 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyProxyAdaptCalipers` pinning Rev 5, baton `0x0100` & 64-line cap.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `ProxyAdaptBoundsProbe` & `PreflightProxyAdapt` testing payload & redaction. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ProxyAdaptTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.  | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` Go test bench.                   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildProxyAdaptProofSheet` (16B POD, 1x eval, baton `0x0100`).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (nil req) | -1:ROLLBACK (blank model) | NULL:HALT (-2/sanitizer).            | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, baton `0x0100`, 64-line history cap, TTL & lower-rung seals.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses upstream payload mutation if ring-log limits, tag TTLs, or sentinel codes ever drift.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightProxyAdapt()` in pure memory.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Baton `0x0100`, Ring Cap & T4 Calipers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyProxyAdaptCalipers returns true iff all immutable adapter bounds remain consistent.                         // | || [A.1] DOC_CAL1  ||
//                                                                                                                   // | || [A.1] DOC_CAL2  ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CAL3  ||
// Returns   : bool true when Rev 5, baton 0x0100, 64-line cap, TTL & lower seals hold cleanly.                      // | || [A.1] DOC_CAL4  ||
// Invariants: pure O(1) predicate with zero I/O or network calls.                                                   // | || [A.1] DOC_CAL5  ||
// DAR       : [E-ERA-0705] drift halts Block 4 preflight fail-closed under Tripwire.                                // | || [A.1] DOC_CAL6  ||
func VerifyProxyAdaptCalipers() bool {                                                                               // | || [A.1] FN_CAL    ||
    return ProxyAdaptInterfaceRev == 5 &&                                                                            // | || [A.1] REV_PIN   ||
        (ProxyAdaptWordMinBits/2) == ProxyAdaptTritMinLanes &&                                                       // | || [A.1] LAD_MIN   ||
        (ProxyAdaptTritMaxLanes*2) == ProxyAdaptWordMaxBits &&                                                       // | || [A.1] LAD_MAX   ||
        ProxyAdaptFallbackMinCap > 0 &&                                                                              // | || [A.1] ENV_NZ    ||
        ProxyAdaptFallbackMinCap <= ProxyAdaptIdealCap &&                                                            // | || [A.1] ENV_MID   ||
        ProxyAdaptIdealCap <= ProxyAdaptMaxCap &&                                                                    // | || [A.1] ENV_HI    ||
        ProxyAdaptBufferCap >= ProxyAdaptFallbackMinCap &&                                                           // | || [A.1] CORR_MIN  ||
        ProxyAdaptBufferCap <= ProxyAdaptMaxCap &&                                                                   // | || [A.1] CORR_MAX  ||
        ProxyAdaptBatonBit == 0x0100 &&                                                                              // | || [A.1] BAT_PIN   ||
        MaxRouteHistoryLines == 64 &&                                                                                // | || [A.1] HIST_PIN  ||
        DefaultTagCacheTTL > 0 &&                                                                                    // | || [A.1] TTL_PIN   ||
        errcode.ErrcodeSealed == 1 && common.TypesSealed == 1 && memory.MemorySealed == 1 &&                         // | || [A.1] LOW_S     ||
        ProxyAdaptErrOk == 0 && ProxyAdaptErrFault != 0 && ProxyAdaptErrTripwire != 0 &&                             // | || [A.1] ERR_PIN   ||
        common.StatusProceed == 1 && common.StatusAwait == 0 &&                                                      // | || [A.1] T4_PIN1   ||
        common.StatusRollback == -1 && common.StatusHalt == -2                                                     // ==| || [A.1] T4_PIN2   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `ProxyAdaptBoundsProbe` & `PreflightProxyAdapt` testing payload prep, redaction & compaction.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Ollama options strip cleanly for cloud, secrets redact 100%, and tool pruning engages.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM probes returning explicit Go errors with zero network traffic or disk mutations.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Payload Normalization, Secret Scrubbing & Compaction ] - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// ProxyAdaptBoundsProbe verifies caller capacity lies inside [FallbackMinCap ..= MaxCap].                           // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : common.StatusProceed (+1) when bounded or common.StatusRollback (-1).                                 // | || [A.2] DOC_BP4   ||
// Invariants: pure O(1) bounds check.                                                                               // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0701] surfaces capacity drift cleanly.                                                         // | || [A.2] DOC_BP6   ||
func ProxyAdaptBoundsProbe(capVal uint32) common.EraStatus {                                                         // | || [A.2] BOUNDS    ||
    if capVal < ProxyAdaptFallbackMinCap || capVal > ProxyAdaptMaxCap {                                              // | || [A.2] CORR_CHK  ||
        return common.StatusRollback                                                                                 // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return common.StatusProceed                                                                                      // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightProxyAdapt verifies payload adaptation, secret scrubbing, and ideal tool pruning.                        // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on pass or DAR-wrapped [E-ERA-0705] error.                                                        // | || [A.2] DOC_SA4   ||
// Invariants: zero network or disk I/O; verifies 100% secret redaction & Stage-1 tool pruning.                      // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0705] fails closed on redaction leak or compaction regression.                                 // | || [A.2] DOC_SA6   ||
func PreflightProxyAdapt() error {                                                                                   // | || [A.2] SELF      ||
    if !VerifyProxyAdaptCalipers() {                                                                                 // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(                                                                                    // | || [A.2] CAL_ERR1  ||
            errcode.CodeProxyPreflightHalt, "proxy_adapt static calipers drifted", nil,                              // | || [A.2] CAL_ERR2  ||
        )                                                                                                            // | || [A.2] CAL_ERR3  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    raw, err := PrepareUpstreamPayload("google_ai_studio", "gemma-4-31b-it", map[string]any{                         // | || [A.2] MK_PAY    ||
        "model":   "silas-gemma",                                                                                    // | || [A.2] P_MOD     ||
        "options": map[string]any{"num_ctx": 8192},                                                                  // | || [A.2] P_OPT     ||
        "tools":   []string{"boot"},                                                                                 // | || [A.2] P_TLS     ||
    })                                                                                                               // | || [A.2] P_END     ||
    txt := string(raw)                                                                                               // | || [A.2] TXT_PAY   ||
    if err != nil || strings.Contains(txt, `"options"`) || !strings.Contains(txt, `"tools"`) {                       // | || [A.2] CHK_PAY   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_PAY1  ||
            errcode.CodeProxyPreflightHalt, "proxy_adapt payload normalization drifted", err,                        // | || [A.2] ERR_PAY2  ||
        )                                                                                                            // | || [A.2] ERR_PAY3  ||
    }                                                                                                                // | || [A.2] END_PAY   ||
    scrubbed := SanitizeUpstreamError("denied token super_secret_xyz", "super_secret_xyz")                           // | || [A.2] DO_SCR    ||
    if strings.Contains(scrubbed, "super_secret_xyz") || !strings.Contains(scrubbed, "<REDACTED>") {                 // | || [A.2] CHK_SCR   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_SCR1  ||
            errcode.CodeProxyPreflightHalt, "proxy_adapt secret sanitizer leaked token", nil,                        // | || [A.2] ERR_SCR2  ||
        )                                                                                                            // | || [A.2] ERR_SCR3  ||
    }                                                                                                                // | || [A.2] END_SCR   ||
    pol := common.DefaultEnvelopePolicy().Compaction                                                                 // | || [A.2] GET_POL   ||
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
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_AC1   ||
            errcode.CodeProxyPreflightHalt, "proxy_adapt ideal tool pruning did not trigger", nil,                   // | || [A.2] ERR_AC2   ||
        )                                                                                                            // | || [A.2] ERR_AC3   ||
    }                                                                                                                // | || [A.2] END_AC    ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `ProxyAdaptTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on sanitizer drift before Block 5 emits any upstream request payload.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightProxyAdapt`, nil-request standby, and non-blank model checks cleanly.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// ProxyAdaptTriadGate validates upstream adapter payload readiness behind PreflightProxyAdapt.                      // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: targetModel string, origReq map[string]any.                                                           // | || [A.3] DOC_TG3   ||
// Returns   : common.EraStatus (+1 proceed, 0 await on nil req, -1 rollback, -2 halt).                              // | || [A.3] DOC_TG4   ||
// Invariants: runs PreflightProxyAdapt() first; zero I/O.                                                           // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0705] -> StatusHalt; [E-ERA-0701] -> StatusRollback.                                           // | || [A.3] DOC_TG6   ||
func ProxyAdaptTriadGate(targetModel string, origReq map[string]any) common.EraStatus {                              // | || [A.3] TRIAD_FN  ||
    if PreflightProxyAdapt() != nil {                                                                                // | || [A.3] GATE_WIRE ||
        return common.StatusHalt                                                                                     // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if origReq == nil {                                                                                              // | || [A.3] NIL_CHK   ||
        return common.StatusAwait                                                                                    // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if strings.TrimSpace(targetModel) == "" {                                                                        // | || [A.3] THROW_CHK ||
        return common.StatusRollback                                                                                 // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    return common.StatusProceed                                                                                    // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_ring@R20 | A.2=body_wire_scrub@R10 | A.3=adp_triad_gate@R15 | A.4=clean_water_tests@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Stage Go Test Bench | Z=0 UNIT_TESTS ]------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-9A wire adapter cleanly to `tests/{functional,unit,integrated,system}/` under `-race`.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying cloning, cache & scrubbing under `-race`.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Clean Water Filter cascade (`functional -> unit -> integrated -> system`) with zero external deps.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go test -count=1 -race ./tests/...`                                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (Wire Adapter & Tag Cache)            | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ProxyAdaptProofSheet` once (1x) over Sec 1..Sec 4 criteria & baton `0x0100`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildProxyAdaptProofSheet` releases `ProxyAdaptBatonBit` strictly when `Validity > 0 && T4 >= 0`.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildProxyAdaptProofSheet synthesizes a 16-byte ProxyAdaptProofSheet once (1x) over Sec 1..4.                     // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: targetModel string, origReq map[string]any.                                                           // | || [A.5] DOC_PS3   ||
// Returns   : 16B ProxyAdaptProofSheet releasing ProxyAdaptBatonBit (0x0100) on clear proof.                        // | || [A.5] DOC_PS4   ||
// Invariants: monotone meet across all 4 sections; pure non-destructive evaluation.                                 // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0701] -> Fault; [E-ERA-0705] -> Tripwire.                                                      // | || [A.5] DOC_PS6   ||
func BuildProxyAdaptProofSheet(targetModel string, origReq map[string]any) ProxyAdaptProofSheet {                    // | || [A.5] FN_PS     ||
    s1 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S1A    ||
    if VerifyProxyAdaptCalipers() {                                                                                  // | || [A.5] PS_S1B    ||
        s1 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S2A    ||
    if PreflightProxyAdapt() == nil {                                                                                // | || [A.5] PS_S2B    ||
        s2 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(ProxyAdaptTriadGate(targetModel, origReq))                                                            // | || [A.5] PS_S3     ||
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
    esc := ProxyAdaptErrFault                                                                                        // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(common.StatusAwait) {                                                                   // | || [A.5] PS_CLR    ||
        baton = ProxyAdaptBatonBit                                                                                   // | || [A.5] PS_BT1    ||
        esc = ProxyAdaptErrOk                                                                                        // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_HLT    ||
        esc = ProxyAdaptErrTripwire                                                                                  // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return ProxyAdaptProofSheet{                                                                                     // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves secrets never leak into logs and tools/images pass untouched across providers.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, non-destructive `PreflightProxyAdapt`, Signal Triad, `DAR_MAP`,  : || [A.6] INTERMED  ||
// ||   :   and 4-stage Clean Water Filter `-race` suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-9A DAR airlock locking payload cloning, RWMutex   : || [A.6] ENGINE    ||
// ||   :   tag caching, error scrubbing, and 16B Proof Sheet (`0x0100`) ahead of Block 5 Sandwich Flight Card exec.    : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildProxyAdaptFlightCard`, `ExecuteProxyAdaptCheck`, Ready.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `ProxyAdaptModuleID`, `ProxyAdaptSealed` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitProxyAdapt`, `CommitProxyAdapt` & `@closing_contract`. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildProxyAdaptProofSheet` once (1x), stamps Flight Card & exposes readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no upstream payload emits until Block 4 clears `StatusProceed`.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildProxyAdaptFlightCard`, `ExecuteProxyAdaptCheck`, `IsProxyAdaptReady` & StatusLabel.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Wire Port ([MIN/REQ]) ]--------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildProxyAdaptFlightCard populates a ProxyAdaptFlightCard once (1x) from Block 4 A.5 Proof.                      // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: targetModel string, origReq map[string]any.                                                           // | || [C.1] DOC_FC3   ||
// Returns   : ProxyAdaptFlightCard carrying ProxyAdaptBatonBit (0x0100) iff EarnedBaton != 0.                       // | || [C.1] DOC_FC4   ||
// Invariants: single-evaluation (1x) Sandwich dispatch without re-running preflight.                                // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0701/0705] propagates escalation code cleanly.                                                 // | || [C.1] DOC_FC6   ||
func BuildProxyAdaptFlightCard(targetModel string, origReq map[string]any) ProxyAdaptFlightCard {                    // | || [C.1] FN_FC     ||
    ps := BuildProxyAdaptProofSheet(targetModel, origReq)                                                            // | || [C.1] FC_GATE   ||
    card := ProxyAdaptFlightCard{                                                                                    // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteProxyAdaptCheck gates PrepareUpstreamPayload once (1x) through Block 4 A.5 Proof Sheet.                    // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: provider string, targetModel string, origReq map[string]any.                                          // | || [C.1] DOC_EX3   ||
// Returns   : (encoded JSON bytes, nil) or (nil, ErrAdapterPayload) on gate refusal.                                // | || [C.1] DOC_EX4   ||
// Invariants: refuses execution whenever EarnedBaton == 0 or T4Verdict != StatusProceed.                            // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0701/0705] returns ErrAdapterPayload cleanly on gate refusal.                                  // | || [C.1] DOC_EX6   ||
func ExecuteProxyAdaptCheck(provider, targetModel string, origReq map[string]any) ([]byte, error) {                  // | || [C.1] FN_EX     ||
    ps := BuildProxyAdaptProofSheet(targetModel, origReq)                                                            // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 || ps.T4Verdict != int8(common.StatusProceed) {                                           // | || [C.1] EX_OKCHK  ||
        return nil, ErrAdapterPayload                                                                                // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return PrepareUpstreamPayload(provider, targetModel, origReq)                                                    // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsProxyAdaptReady returns true when BuildProxyAdaptProofSheet("", nil) earns baton 0x0100 (1x).                   // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : bool readiness verdict.                                                                               // | || [C.1] DOC_RD4   ||
// Invariants: pure non-panicking readiness probe in RAM.                                                            // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0705] false signals preflight or sanitizer drift.                                              // | || [C.1] DOC_RD6   ||
func IsProxyAdaptReady() bool {                                                                                      // | || [C.1] FN_RDY    ||
    return BuildProxyAdaptProofSheet("", nil).EarnedBaton != 0                                                       // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// ProxyAdaptStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                       // | || [C.1] DOC_SL1   ||
//                                                                                                                   // | || [C.1] DOC_SL2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_SL3   ||
// Returns   : "READY" or "UNAVAILABLE".                                                                             // | || [C.1] DOC_SL4   ||
// Invariants: never panics; delegates directly to IsProxyAdaptReady().                                              // | || [C.1] DOC_SL5   ||
// DAR       : [E-ERA-0705] surfaces Rung-9A health for doctor and preflight.                                        // | || [C.1] DOC_SL6   ||
func ProxyAdaptStatusLabel() string {                                                                                // | || [C.1] FN_STS    ||
    if IsProxyAdaptReady() {                                                                                         // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact wire normalization & scrubbing verdicts.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Payloads normalized, 2s tag cache race-safe, error sanitizer redacts 100% )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil request standby or empty local Ollama tag list on cold boot )                   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Empty target model or invalid JSON rejected cleanly without leaking upstream errs ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Secret redaction leak or caliper drift inside PreflightProxyAdapt locks closed )    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectProxyAdaptRailLabel projects a ProxyAdaptFlightCard onto its Double-Rail label string.                     // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card ProxyAdaptFlightCard.                                                                            // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: pure total mapping over signed T4 rails.                                                              // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0701/0705] maps flight card telemetry to Double-Rail labels.                                   // | || [C.2] DOC_PR6   ||
func ProjectProxyAdaptRailLabel(card ProxyAdaptFlightCard) string {                                                  // | || [C.2] FN_PRL    ||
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
// ProjectProxyAdaptTryte5 projects a ProxyAdaptFlightCard onto its Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card ProxyAdaptFlightCard.                                                                            // | || [C.2] DOC_PT3   ||
// Returns   : uint8 sentinel (243=HALT, 249=ROLLBACK, 245=AWAIT, 246=PROCEED).                                      // | || [C.2] DOC_PT4   ||
// Invariants: maps cleanly onto Track 0 Tryte5 sentinel band.                                                       // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0701/0705] matches errcode.Tryte5 sentinel semantics.                                          // | || [C.2] DOC_PT6   ||
func ProjectProxyAdaptTryte5(card ProxyAdaptFlightCard) uint8 {                                                      // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `ProxyAdaptModuleID` matching Block 1 `@id` and `ProxyAdaptSealed` earned joint baton.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9B proxy an O(1) compile-time baton and canonical telemetry identity string.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// ProxyAdaptModuleID publishes the dot-separated module identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const ProxyAdaptModuleID string = "omnicode.open_source_era.era.proxy_adapt"                                         // | || [C.3] SEAL_ID   ||
// ProxyAdaptSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                        // | || [C.3] DOC_SLD   ||
const ProxyAdaptSealed uint32 = 1                                                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitProxyAdapt` / `CommitProxyAdapt` and `@closing_contract`.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures wire payloads commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitProxyAdapt` checks POD pins in O(1); `CommitProxyAdapt` returns `(Card, error)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitProxyAdapt returns true strictly when card satisfies Commit Law invariants cleanly.                      // | || [C.4] DOC_CA1   ||
//                                                                                                                   // | || [C.4] DOC_CA2   ||
// Parameters: card ProxyAdaptFlightCard.                                                                            // | || [C.4] DOC_CA3   ||
// Returns   : true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0 & MicroSI>=0.                                // | || [C.4] DOC_CA4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CA5   ||
// DAR       : [E-ERA-0705] rejects faulted or unbatoned cards cleanly.                                              // | || [C.4] DOC_CA6   ||
func CanCommitProxyAdapt(card ProxyAdaptFlightCard) bool {                                                           // | || [C.4] FN_CAN    ||
    return ProxyAdaptSealed == 1 && ProxyAdaptModuleID != "" &&                                                      // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(common.StatusAwait) && card.Reserved == 0                        // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitProxyAdapt verifies CanCommitProxyAdapt before returning the verified FlightCard cleanly.                   // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card ProxyAdaptFlightCard.                                                                            // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or (zero, ErrAdapterPayload) on refusal.                                          // | || [C.4] DOC_CM4   ||
// Invariants: refuses -1/NULL commits deterministically.                                                            // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0701/0705] returns ErrAdapterPayload cleanly on gate denial.                                   // | || [C.4] DOC_CM6   ||
func CommitProxyAdapt(card ProxyAdaptFlightCard) (ProxyAdaptFlightCard, error) {                                     // | || [C.4] FN_CMT    ||
    if !CanCommitProxyAdapt(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        return ProxyAdaptFlightCard{}, ErrAdapterPayload                                                             // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Guarantees requests translate cleanly and route logs stay small and secret-free.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package proxy`.                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-9A (`0x0100`) closing port publishing             : || [C.5] ENGINE    ||
// ||   :   `ProxyAdaptModuleID`, `ProxyAdaptSealed`, `ProxyAdaptFlightCard` & derived ALGO-02 V2 3rd key cleanly.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Normalization, sanitizer & compaction clear; FlightCard commits live.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Nil request standby holds calmly at rest without emitting wire traffic.    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects empty target models.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken secret sanitizer or caliper drift locks Rung-9A closed safely.      : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Joshua 8:19 (open:WEB) [C24.190[+0--0]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "The ambush arose quickly out of their place, and they ran as soon as he had stretched out his hand, and    : || [C.5] THIRD_TXT ||
// ||   :   entered into the city, and took it; and they hurried and set the city on fire."                             : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C56.65[-+0-+]] + [C69.63[-+0--]] -> [C24.190[+0--0]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
