// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | OPEN-SOURCE-ERA READABLE SESSION TRANSCRIPTS (Option A Go)            | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | RANK 2E STRUCTURED HUMAN-READABLE MARKDOWN SESSION TRANSCRIPT ENGINE ]======================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          omnicode/.[open-source-era]/era/transcript.go                                                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.open_source_era.era.transcript                                                          | ||                 ||
// || | @group         omnicode.open_source_era                                                                         | ||                 ||
// || | @layer         Workspace Bridge Rank 2E - Human-Readable Markdown Session Exporter & Live Router Stream Ledger  | ||                 ||
// || | @archetype     operational | cpi_si_readable_transcripts                                                        | ||                 ||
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
// || | @system        OmniCode Open-Source-Era Continuity Router & Cognitive Exoskeleton (`omni-era`)                  | ||                 ||
// || | @role          Render OpenCode sessions & live :11435 router turns into clean, secret-free readable Markdown    | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | Atomic WriteFileIfChanged NVMe sparing       | ||                 ||
// || | @scale         O(N_turns) pure-Go export & SSE delta reassembly with 1 MiB live-stream ceiling                  | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge lang:go pkg:era rank:2e cpi_si:transcripts format:markdown                         | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: opencode session export + era/proxy.go | out: transcripts/{INDEX,LATEST,LIVE,sessions/*.md}  | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active code).             | ||                 ||
// || |                2. Zero raw JSON blobs or escaped newline soup in rendered Operator-facing Markdown.             | ||                 ||
// || |                3. Every secret pattern (AQ.*, AIza*, sk-*, .env values) is redacted before disk write.          | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 30:2                                                                                  : || [KJV 0] ANCHOR  ||
// ||   :   "Thus speaketh the LORD God of Israel, saying, Write thee all the words that I have spoken unto thee in a   : ||                 ||
// ||   :   book." [C80.229[++000]]                                                                                     : ||                 ||
// ||   : @scripture_web Deuteronomy 17:19                                                                              : || [WEB +1] LIGHT  ||
// ||   :   "and it shall be with him, and he shall read therein all the days of his life; that he may learn to fear    : ||                 ||
// ||   :   Yahweh his God, to keep all the words of this law and these statutes, to do them;" [C22.37[-00-0]]          : ||                 ||
// ||   :   Coordinates: [C80.229[++000]] (Jeremiah 30:2) | [C22.37[-00-0]] (Deuteronomy 17:19) dual-witness anchor     : ||                 ||
// ||   : @principle     Keep every living conversation written plainly so human stewards can read it without JSON.     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4e171d6331757602e1bf3568:341e9ff4ed6922b6baf94281267b7b5ec593b3cd4993fceb      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Turns OpenCode sessions and live :11435 router chats into clean, clickable Markdown  : || [M.8] HUMAN     ||
// ||   :     transcripts (INDEX.md, LATEST_SESSION.md, sessions/*.md) so Seanje never has to read raw JSON logs.       : ||                 ||
// ||   :   For Systems Programmers & Architects: Parses OpenCode export JSON and SSE delta streams in pure Go stdlib,  : || [M.8] ENGINE    ||
// ||   :     separates <thought> reasoning from spoken Block 5 replies, unpacks tool receipts, and scrubs secrets.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TRANSCRIPT PINS & SCHEMAS        | [Z:+1] THRES    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Docs | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Types | O.7 Model |O.8 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Anchor & Dual-Audience GoDoc | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] PKG_DOC   ||
// ||   + - [ DOC: Rank-2E Readable Session Transcripts Inside Package era ] - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Automatically saves every Silas session in structured Markdown that reads like a clean logbook.     : ||                 ||
// ||   : Systems : Zero-dep Go JSON/SSE parser, secret scrubber, atomic writer, and clickable session ledger generator.: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "context"                                                                                                        // | || [O.2] IMP_CTX   ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "regexp"                                                                                                         // | || [O.2] IMP_RE    ||
    "runtime"                                                                                                        // | || [O.2] IMP_RT    ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "sync"                                                                                                           // | || [O.2] IMP_SYNC  ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Architectural Pins & Width-Ladder Calibration | Z=0 PINS ]---------------------------------------------+ || [O.3] PINS      ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    TranscriptInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
    TranscriptWordMinBits  uint32 = 16                                                                               // | || [PIN] W_MIN=16  ||
    TranscriptWordMaxBits  uint32 = 64                                                                               // | || [PIN] W_MAX=64  ||
    TranscriptTritMinLanes uint32 = 8                                                                                // | || [O.3] T_MIN=8   ||
    TranscriptTritMaxLanes uint32 = 32                                                                               // | || [O.3] T_MAX=32  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & Stream Capture Bounds | Z=0 ENVELOPE ]-------------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_OPEN  ||
    TranscriptFallbackMinCap uint32        = 16                                                                      // | || [PIN] MIN_CAP   ||
    TranscriptIdealCap       uint32        = 64                                                                      // | || [DFLT] IDEAL=64 ||
    TranscriptMaxCap         uint32        = 256                                                                     // | || [PIN] MAX_CAP   ||
    TranscriptBufferCap      uint32        = TranscriptIdealCap                                                      // | || [DFLT] BUF_CAP  ||
    MaxLiveCaptureBytes      int           = 64 * 1024                                                               // | || [PIN] CAP=64K   ||
    MaxLiveStreamFileBytes   int64         = 1024 * 1024                                                             // | || [PIN] FIL=1M    ||
    TranscriptExportTimeout  time.Duration = 20 * time.Second                                                        // | || [PIN] EXP_20S   ||
    MaxToolReceiptRenderLen  int           = 4096                                                                    // | || [PIN] RCP=4096  ||
)                                                                                                                    // | || [O.4] ENV_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Runtime Architecture & Elastic Tier Latches | Z=0 HOST ]------------------------------------------+ || [O.5] HOST      ||
const TranscriptElasticTier uint8 = 1                                                                                // | || [DFLT] TIER=1   ||
const TranscriptHostOS string = runtime.GOOS                                                                         // | || [HOST] OS       ||
const TranscriptHostArch string = runtime.GOARCH                                                                     // | || [HOST] ARCH     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: TranscriptEngine, Export Schemas & Secret Scrub Regexes | Z=0 ONTOLOGY ]-------------------------------+ || [O.6] ONTOLOGY  ||
var (                                                                                                                // | || [O.6] VAR_OPN   ||
    ErrTranscriptBlocked = errors.New("transcript engine blocked by Block 4 preflight gate")                         // | || [O.6] ERR_BLK   ||
    liveTranscriptMu     sync.Mutex                                                                                  // | || [O.6] LIVE_MU   ||
    reSessionID          = regexp.MustCompile(`\bses_[A-Za-z0-9]+\b`)                                                // | || [O.6] RE_SES    ||
    reSecretAQ           = regexp.MustCompile(`AQ\.[A-Za-z0-9._-]{10,}`)                                             // | || [O.6] RE_AQ     ||
    reSecretAIza         = regexp.MustCompile(`AIza[0-9A-Za-z_-]{10,}`)                                              // | || [O.6] RE_AIZA   ||
    reSecretSK           = regexp.MustCompile(`\bsk-[A-Za-z0-9._-]{10,}`)                                            // | || [O.6] RE_SK     ||
    reThoughtTag         = regexp.MustCompile(`(?is)<(?:thought|think)>(.*?)</(?:thought|think)>`)                   // | || [O.6] RE_THG    ||
)                                                                                                                    // | || [O.6] VAR_END   ||
                                                                                                                     // | || [O.6] SP_0      ||
// TranscriptEngine converts OpenCode exports and live router traffic into readable Markdown.                        // | || [O.6] DOC_TE    ||
type TranscriptEngine struct {                                                                                       // | || [O.6] TYPE_TE   ||
    Paths       WorkspacePaths                                                                                       // | || [O.6] TE_P      ||
    OpenCodeBin string                                                                                               // | || [O.6] TE_OC     ||
}                                                                                                                    // | || [O.6] TE_END    ||
                                                                                                                     // | || [O.6] SP_1      ||
type openCodeExportDoc struct {                                                                                      // | || [O.6] TYPE_OCE  ||
    Info struct {                                                                                                    // | || [O.6] OCE_INF   ||
        ID       string `json:"id"`                                                                                  // | || [O.6] OI_ID     ||
        Outcome  string `json:"outcome"`                                                                             // | || [O.6] OI_OUT    ||
        Title    string `json:"title"`                                                                               // | || [O.6] OI_TTL    ||
        Time     struct {                                                                                            // | || [O.6] OI_TM     ||
            Created int64 `json:"created"`                                                                           // | || [O.6] OIT_C     ||
            Updated int64 `json:"updated"`                                                                           // | || [O.6] OIT_U     ||
        } `json:"time"`                                                                                              // | || [O.6] OI_TME    ||
        Location struct {                                                                                            // | || [O.6] OI_LOC    ||
            Directory string `json:"directory"`                                                                      // | || [O.6] OIL_DIR   ||
        } `json:"location"`                                                                                          // | || [O.6] OI_LOCE   ||
    } `json:"info"`                                                                                                  // | || [O.6] OCE_INFE  ||
    Messages []openCodeExportMsg `json:"messages"`                                                                   // | || [O.6] OCE_MSG   ||
}                                                                                                                    // | || [O.6] OCE_END   ||
                                                                                                                     // | || [O.6] SP_2      ||
type openCodeExportMsg struct {                                                                                      // | || [O.6] TYPE_OCM  ||
    ID    string `json:"id"`                                                                                         // | || [O.6] OCM_ID    ||
    Type  string `json:"type"`                                                                                       // | || [O.6] OCM_TYP   ||
    Text  string `json:"text"`                                                                                       // | || [O.6] OCM_TXT   ||
    Agent string `json:"agent"`                                                                                      // | || [O.6] OCM_AGT   ||
    Time  struct {                                                                                                   // | || [O.6] OCM_TM    ||
        Created   int64 `json:"created"`                                                                             // | || [O.6] MT_C      ||
        Completed int64 `json:"completed"`                                                                           // | || [O.6] MT_CMP    ||
    } `json:"time"`                                                                                                  // | || [O.6] OCM_TME   ||
    Model struct {                                                                                                   // | || [O.6] OCM_MOD   ||
        ID         string `json:"id"`                                                                                // | || [O.6] MM_ID     ||
        ProviderID string `json:"providerID"`                                                                        // | || [O.6] MM_PRV    ||
    } `json:"model"`                                                                                                 // | || [O.6] OCM_MODE  ||
    Content []openCodeExportPart `json:"content"`                                                                    // | || [O.6] OCM_CNT   ||
}                                                                                                                    // | || [O.6] OCM_END   ||
                                                                                                                     // | || [O.6] SP_3      ||
type openCodeExportPart struct {                                                                                     // | || [O.6] TYPE_OCP  ||
    Type  string `json:"type"`                                                                                       // | || [O.6] OCP_TYP   ||
    Text  string `json:"text"`                                                                                       // | || [O.6] OCP_TXT   ||
    Name  string `json:"name"`                                                                                       // | || [O.6] OCP_NM    ||
    State struct {                                                                                                   // | || [O.6] OCP_ST    ||
        Status  string         `json:"status"`                                                                       // | || [O.6] PS_ST     ||
        Input   map[string]any `json:"input"`                                                                        // | || [O.6] PS_IN     ||
        Content []struct {                                                                                           // | || [O.6] PS_CNT    ||
            Type string `json:"type"`                                                                                // | || [O.6] PSC_T     ||
            Text string `json:"text"`                                                                                // | || [O.6] PSC_X     ||
        } `json:"content"`                                                                                           // | || [O.6] PS_CNTE   ||
    } `json:"state"`                                                                                                 // | || [O.6] OCP_STE   ||
    Time struct {                                                                                                    // | || [O.6] OCP_TM    ||
        Ran       int64 `json:"ran"`                                                                                 // | || [O.6] PT_RAN    ||
        Completed int64 `json:"completed"`                                                                           // | || [O.6] PT_CMP    ||
    } `json:"time"`                                                                                                  // | || [O.6] OCP_TME   ||
}                                                                                                                    // | || [O.6] OCP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Turns messy machine JSON into clean Markdown notebooks you can click and read easily.  : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Reassembles OpenCode exports & SSE chunks with zero external packages.  : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|cgo=false|python=false|egress=false|read_only=false               : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ chambers=O.1..O.8|omit=none                                                                  : || [O.8] POSTURE2  ||
// ||   : Static Intake Hemisphere settled (O.1..O.8 ordered); yielding cleanly across OPENING --> BODY.                : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Parsers, Scrubbing, Sync & Live Tap       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Scrub & Render | [B.2] OpenCode Sync | [B.3] Live Router Tap | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Scrub & Render  : `SplitThoughtAndSpeech()`, `ScrubTranscriptSecrets()`, readable unpacker.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> OpenCode Sync   : `RenderOpenCodeExportMarkdown()`, `SyncOpenCodeTranscripts()`, `INDEX.md`. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Live Router Tap : `ExtractLiveResponseParts()`, `AppendLiveRouterTurn()`, `LIVE_ROUTER`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract  : Readable Markdown transcript contract yielding cleanly BODY --> AUDIT.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Thought Splitting, Secret Scrubbing & Readable Value Formatting | Z=0 FORMAT ]----------------+ || [B.1] FORMAT    ||
// ||   + - [ DOC: Unpacking Machine JSON & <thought> XML Into Clean Human Prose ] - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Strips raw <thought> tags, redacts API keys, and renders JSON tool outputs as clear bullet lists.   : ||                 ||
// ||   : Systems : Pure-Go recursive value formatter handling nested JSON strings, multi-line output, and maps.        : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// NewTranscriptEngine creates a TranscriptEngine rooted at WorkspacePaths.                                          // | || [B.1] DOC_NTE   ||
func NewTranscriptEngine(paths WorkspacePaths) *TranscriptEngine {                                                   // | || [B.1] FN_NTE    ||
    if strings.TrimSpace(paths.TranscriptsDir) == "" && strings.TrimSpace(paths.EraDir) != "" {                      // | || [B.1] CHK_TD    ||
        paths.TranscriptsDir = filepath.Join(paths.EraDir, "transcripts")                                            // | || [B.1] SET_TD    ||
    }                                                                                                                // | || [B.1] END_TD    ||
    return &TranscriptEngine{Paths: paths, OpenCodeBin: resolveOpenCodeBinary()}                                     // | || [B.1] RET_NTE   ||
}                                                                                                                    // | || [B.1] FN_NTEE   ||
                                                                                                                     // | || [B.1] SP_1      ||
// SplitThoughtAndSpeech extracts <thought>/<think> blocks cleanly away from spoken prose.                           // | || [B.1] DOC_STS   ||
func SplitThoughtAndSpeech(raw string) ([]string, string) {                                                          // | || [B.1] FN_STS    ||
    var thoughts []string                                                                                            // | || [B.1] VAR_TH    ||
    matches := reThoughtTag.FindAllStringSubmatch(raw, -1)                                                           // | || [B.1] FND_TH    ||
    for _, m := range matches {                                                                                      // | || [B.1] LP_M      ||
        if len(m) > 1 {                                                                                              // | || [B.1] CHK_M     ||
            if t := strings.TrimSpace(m[1]); t != "" {                                                               // | || [B.1] TRM_T     ||
                thoughts = append(thoughts, t)                                                                       // | || [B.1] ADD_T     ||
            }                                                                                                        // | || [B.1] END_TT    ||
        }                                                                                                            // | || [B.1] END_CM    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    speech := strings.TrimSpace(reThoughtTag.ReplaceAllString(raw, ""))                                              // | || [B.1] REP_TH    ||
    if idx := strings.Index(strings.ToLower(speech), "<thought>"); idx >= 0 {                                        // | || [B.1] CHK_UN    ||
        unclosed := strings.TrimSpace(speech[idx+len("<thought>"):])                                                 // | || [B.1] GET_UN    ||
        if unclosed != "" {                                                                                          // | || [B.1] CHK_U2    ||
            thoughts = append(thoughts, unclosed)                                                                    // | || [B.1] ADD_UN    ||
        }                                                                                                            // | || [B.1] END_U2    ||
        speech = strings.TrimSpace(speech[:idx])                                                                     // | || [B.1] CUT_SP    ||
    }                                                                                                                // | || [B.1] END_UN    ||
    return thoughts, speech                                                                                          // | || [B.1] RET_STS   ||
}                                                                                                                    // | || [B.1] FN_STSE   ||
                                                                                                                     // | || [B.1] SP_2      ||
// ScrubTranscriptSecrets redacts known provider token prefixes and active .env values cleanly.                      // | || [B.1] DOC_SCR   ||
func ScrubTranscriptSecrets(s, dotEnvPath string) string {                                                           // | || [B.1] FN_SCR    ||
    out := reSecretAQ.ReplaceAllString(s, "[REDACTED_AQ_KEY]")                                                       // | || [B.1] R_AQ      ||
    out = reSecretAIza.ReplaceAllString(out, "[REDACTED_GEMINI_KEY]")                                                // | || [B.1] R_AIZA    ||
    out = reSecretSK.ReplaceAllString(out, "[REDACTED_SK_KEY]")                                                      // | || [B.1] R_SK      ||
    if strings.TrimSpace(dotEnvPath) != "" {                                                                         // | || [B.1] CHK_EP    ||
        keys := []string{"GEMINI_API_KEY", "OLLAMA_API_KEY",                                                         // | || [B.1] KEY_LST1  ||
            "OPENROUTER_API_KEY", "OPENCODE_API_KEY"}                                                                // | || [B.1] KEY_LST2  ||
        for _, k := range keys {                                                                                     // | || [B.1] LP_K      ||
            if val, ok := LookupEnvSecret(dotEnvPath, k); ok && len(val) >= 8 {                                      // | || [B.1] HIT_K     ||
                out = strings.ReplaceAll(out, val, "[REDACTED_"+k+"]")                                               // | || [B.1] REP_K     ||
            }                                                                                                        // | || [B.1] END_HK    ||
        }                                                                                                            // | || [B.1] END_LPK   ||
    }                                                                                                                // | || [B.1] END_EP    ||
    return out                                                                                                       // | || [B.1] RET_SCR   ||
}                                                                                                                    // | || [B.1] FN_SCRE   ||
                                                                                                                     // | || [B.1] SP_3      ||
func writeReadableMapMarkdown(b *strings.Builder, m map[string]any, indent string) {                                 // | || [B.1] FN_WRM    ||
    if len(m) == 0 {                                                                                                 // | || [B.1] CHK_EM    ||
        return                                                                                                       // | || [B.1] RET_EM    ||
    }                                                                                                                // | || [B.1] END_EM    ||
    keys := make([]string, 0, len(m))                                                                                // | || [B.1] MK_KS     ||
    for k := range m {                                                                                               // | || [B.1] LP_K      ||
        keys = append(keys, k)                                                                                       // | || [B.1] ADD_K     ||
    }                                                                                                                // | || [B.1] END_LK    ||
    sort.Strings(keys)                                                                                               // | || [B.1] SRT_K     ||
    for _, k := range keys {                                                                                         // | || [B.1] LP_KS     ||
        v := m[k]                                                                                                    // | || [B.1] GET_V     ||
        switch val := v.(type) {                                                                                     // | || [B.1] SW_V      ||
        case string:                                                                                                 // | || [B.1] CS_S      ||
            tr := strings.TrimSpace(val)                                                                             // | || [B.1] TR_S      ||
            if tr == "" {                                                                                            // | || [B.1] CHK_ES    ||
                continue                                                                                             // | || [B.1] CNT_ES    ||
            }                                                                                                        // | || [B.1] END_ES    ||
            tr, _ = ClampUTF8HeadTail(tr, MaxToolReceiptRenderLen)                                                   // | || [B.1] CLM_S     ||
            if strings.Contains(tr, "\n") {                                                                          // | || [B.1] IS_ML     ||
                b.WriteString(fmt.Sprintf("%s- **%s:**\n", indent, k))                                               // | || [B.1] W_MLK     ||
                b.WriteString(indent + "  ```text\n")                                                                // | || [B.1] W_MLO     ||
                for _, ln := range strings.Split(tr, "\n") {                                                         // | || [B.1] LP_ML     ||
                    b.WriteString(indent + "  " + ln + "\n")                                                         // | || [B.1] W_MLN     ||
                }                                                                                                    // | || [B.1] END_ML    ||
                b.WriteString(indent + "  ```\n")                                                                    // | || [B.1] W_MLC     ||
            } else {                                                                                                 // | || [B.1] IS_SL     ||
                b.WriteString(fmt.Sprintf("%s- **%s:** %s\n", indent, k, tr))                                        // | || [B.1] W_SL      ||
            }                                                                                                        // | || [B.1] END_MLSL  ||
        case map[string]any:                                                                                         // | || [B.1] CS_MAP    ||
            b.WriteString(fmt.Sprintf("%s- **%s:**\n", indent, k))                                                   // | || [B.1] W_MK      ||
            writeReadableMapMarkdown(b, val, indent+"  ")                                                            // | || [B.1] REC_M     ||
        case []any:                                                                                                  // | || [B.1] CS_ARR    ||
            if len(val) == 0 {                                                                                       // | || [B.1] CHK_EA    ||
                continue                                                                                             // | || [B.1] CNT_EA    ||
            }                                                                                                        // | || [B.1] END_EA    ||
            var flat []string                                                                                        // | || [B.1] VAR_FL    ||
            allScalar := true                                                                                        // | || [B.1] SET_SC    ||
            for _, item := range val {                                                                               // | || [B.1] LP_AI     ||
                switch it := item.(type) {                                                                           // | || [B.1] SW_AI     ||
                case string:                                                                                         // | || [B.1] AI_S      ||
                    flat = append(flat, it)                                                                          // | || [B.1] AF_S      ||
                case float64, bool:                                                                                  // | || [B.1] AI_N      ||
                    flat = append(flat, fmt.Sprintf("%v", it))                                                       // | || [B.1] AF_N      ||
                default:                                                                                             // | || [B.1] AI_D      ||
                    allScalar = false                                                                                // | || [B.1] CLR_SC    ||
                }                                                                                                    // | || [B.1] END_SAI   ||
            }                                                                                                        // | || [B.1] END_LAI   ||
            if allScalar {                                                                                           // | || [B.1] CHK_SC    ||
                b.WriteString(fmt.Sprintf("%s- **%s:** %s\n", indent, k, strings.Join(flat, ", ")))                  // | || [B.1] W_SC      ||
            } else {                                                                                                 // | || [B.1] EL_SC     ||
                b.WriteString(fmt.Sprintf("%s- **%s:** (%d items)\n", indent, k, len(val)))                          // | || [B.1] W_OBJ     ||
                for i, item := range val {                                                                           // | || [B.1] LP_OB     ||
                    if i >= 6 {                                                                                      // | || [B.1] CAP_OB    ||
                        b.WriteString(fmt.Sprintf("%s  - ...(%d more)\n", indent, len(val)-i))                       // | || [B.1] W_MORE    ||
                        break                                                                                        // | || [B.1] BRK_OB    ||
                    }                                                                                                // | || [B.1] END_CAP   ||
                    if om, ok := item.(map[string]any); ok {                                                         // | || [B.1] IS_OM     ||
                        b.WriteString(fmt.Sprintf("%s  - Item %d:\n", indent, i+1))                                  // | || [B.1] W_IT      ||
                        writeReadableMapMarkdown(b, om, indent+"    ")                                               // | || [B.1] REC_OM    ||
                    }                                                                                                // | || [B.1] END_OM    ||
                }                                                                                                    // | || [B.1] END_LOB   ||
            }                                                                                                        // | || [B.1] END_CSC   ||
        default:                                                                                                     // | || [B.1] CS_DEF    ||
            b.WriteString(fmt.Sprintf("%s- **%s:** `%v`\n", indent, k, v))                                           // | || [B.1] W_DEF     ||
        }                                                                                                            // | || [B.1] END_SWV   ||
    }                                                                                                                // | || [B.1] END_LKS   ||
}                                                                                                                    // | || [B.1] FN_WRME   ||
                                                                                                                     // | || [B.1] SP_4      ||
func writeReadableToolText(b *strings.Builder, raw, indent string) {                                                 // | || [B.1] FN_WTT    ||
    tr := strings.TrimSpace(raw)                                                                                     // | || [B.1] TRM_R     ||
    if tr == "" {                                                                                                    // | || [B.1] CHK_E     ||
        return                                                                                                       // | || [B.1] RET_E     ||
    }                                                                                                                // | || [B.1] END_E     ||
    if strings.HasPrefix(tr, "{") {                                                                                  // | || [B.1] TRY_JSN   ||
        var obj map[string]any                                                                                       // | || [B.1] VAR_OBJ   ||
        if json.Unmarshal([]byte(tr), &obj) == nil && len(obj) > 0 {                                                 // | || [B.1] PAR_OBJ   ||
            writeReadableMapMarkdown(b, obj, indent)                                                                 // | || [B.1] DO_MAP    ||
            return                                                                                                   // | || [B.1] RET_MAP   ||
        }                                                                                                            // | || [B.1] END_PO    ||
    }                                                                                                                // | || [B.1] END_TJ    ||
    clamped, _ := ClampUTF8HeadTail(tr, MaxToolReceiptRenderLen)                                                     // | || [B.1] CLM_TR    ||
    b.WriteString(indent + "```text\n")                                                                              // | || [B.1] W_OPN     ||
    for _, ln := range strings.Split(clamped, "\n") {                                                                // | || [B.1] LP_LN     ||
        b.WriteString(indent + ln + "\n")                                                                            // | || [B.1] W_LN      ||
    }                                                                                                                // | || [B.1] END_LN    ||
    b.WriteString(indent + "```\n")                                                                                  // | || [B.1] W_CLS     ||
}                                                                                                                    // | || [B.1] FN_WTTE   ||
                                                                                                                     // | || [B.1] SP_5      ||
func writeBlockquotedText(b *strings.Builder, txt string) {                                                          // | || [B.1] FN_WQT    ||
    for _, ln := range strings.Split(strings.TrimSpace(txt), "\n") {                                                 // | || [B.1] LP_Q      ||
        if strings.TrimSpace(ln) == "" {                                                                             // | || [B.1] CHK_EQ    ||
            b.WriteString(">\n")                                                                                     // | || [B.1] W_EQ      ||
        } else {                                                                                                     // | || [B.1] EL_Q      ||
            b.WriteString("> " + ln + "\n")                                                                          // | || [B.1] W_Q       ||
        }                                                                                                            // | || [B.1] END_EQ    ||
    }                                                                                                                // | || [B.1] END_LQ    ||
}                                                                                                                    // | || [B.1] FN_WQTE   ||
                                                                                                                     // | || [B.1] SP_6      ||
func formatLocalMillis(ms int64) string {                                                                            // | || [B.1] FN_FLM    ||
    if ms <= 0 {                                                                                                     // | || [B.1] CHK_MS    ||
        return "unknown"                                                                                             // | || [B.1] RET_UNK   ||
    }                                                                                                                // | || [B.1] END_MS    ||
    return time.UnixMilli(ms).Local().Format("2006-01-02 15:04:05 MST")                                              // | || [B.1] RET_FMT   ||
}                                                                                                                    // | || [B.1] FN_FLME   ||
                                                                                                                     // | || [B.1] SP_7      ||
func deriveReadableTitle(doc openCodeExportDoc) string {                                                             // | || [B.1] FN_DRT    ||
    for _, msg := range doc.Messages {                                                                               // | || [B.1] LP_M      ||
        if msg.Type == "user" {                                                                                      // | || [B.1] HIT_U     ||
            clean := strings.Join(strings.Fields(strings.TrimSpace(msg.Text)), " ")                                  // | || [B.1] CLN_U     ||
            if clean != "" {                                                                                         // | || [B.1] CHK_CU    ||
                if len(clean) > 84 {                                                                                 // | || [B.1] CAP_CU    ||
                    clean = clean[:81] + "..."                                                                       // | || [B.1] CUT_CU    ||
                }                                                                                                    // | || [B.1] END_CAP   ||
                return strings.ReplaceAll(clean, "|", "/")                                                           // | || [B.1] RET_CU    ||
            }                                                                                                        // | || [B.1] END_CU    ||
        }                                                                                                            // | || [B.1] END_HU    ||
    }                                                                                                                // | || [B.1] END_LM    ||
    _, sp := SplitThoughtAndSpeech(doc.Info.Title)                                                                   // | || [B.1] FB_TTL    ||
    clean := strings.Join(strings.Fields(sp), " ")                                                                   // | || [B.1] CLN_FB    ||
    if clean == "" {                                                                                                 // | || [B.1] CHK_CFB   ||
        return "Silas OpenCode Session (" + doc.Info.ID + ")"                                                        // | || [B.1] DEF_FB    ||
    }                                                                                                                // | || [B.1] END_CFB   ||
    return strings.ReplaceAll(clean, "|", "/")                                                                       // | || [B.1] RET_FB    ||
}                                                                                                                    // | || [B.1] FN_DRTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> OpenCode Session Markdown Renderer & Master Index Sync | Z=0 EXPORT ]-----------------------+ || [B.2] EXPORT    ||
// ||   + - [ DOC: Turning opencode session export JSON Into Clickable Markdown Logbooks ] - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Saves every session into sessions/*.md, updates LATEST_SESSION.md, and builds a clean INDEX.md.     : ||                 ||
// ||   : Systems : Parses openCodeExportDoc, renders Turn-by-Turn sections, and writes atomically via WriteIfChanged.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// RenderOpenCodeExportMarkdown turns raw OpenCode session JSON into clean, secret-free Markdown.                    // | || [B.2] DOC_RND   ||
func RenderOpenCodeExportMarkdown(                                                                                   // | || [B.2] FN_RND    ||
    rawJSON []byte, dotEnvPath string,                                                                               // | || [B.2] RND_SIG   ||
) (TranscriptSessionMeta, string, error) {                                                                           // | || [B.2] RND_RET   ||
    var doc openCodeExportDoc                                                                                        // | || [B.2] VAR_DOC   ||
    if err := json.Unmarshal(rawJSON, &doc); err != nil {                                                            // | || [B.2] UNM_DOC   ||
        return TranscriptSessionMeta{}, "", fmt.Errorf("parse opencode export: %w", err)                             // | || [B.2] ERR_DOC   ||
    }                                                                                                                // | || [B.2] END_UNM   ||
    if strings.TrimSpace(doc.Info.ID) == "" {                                                                        // | || [B.2] CHK_ID    ||
        return TranscriptSessionMeta{}, "", errors.New("opencode export missing info.id")                            // | || [B.2] ERR_ID    ||
    }                                                                                                                // | || [B.2] END_ID    ||
    agent := "silas"                                                                                                 // | || [B.2] DEF_AGT   ||
    model := "omni-era/silas-gemma"                                                                                  // | || [B.2] DEF_MOD   ||
    turns := 0                                                                                                       // | || [B.2] VAR_TRN   ||
    toolCalls := 0                                                                                                   // | || [B.2] VAR_TLS   ||
    for _, m := range doc.Messages {                                                                                 // | || [B.2] LP_CNT    ||
        if m.Type == "user" {                                                                                        // | || [B.2] IS_U      ||
            turns++                                                                                                  // | || [B.2] INC_T     ||
        } else if m.Type == "assistant" {                                                                            // | || [B.2] IS_A      ||
            if strings.TrimSpace(m.Agent) != "" {                                                                    // | || [B.2] CHK_AG    ||
                agent = m.Agent                                                                                      // | || [B.2] SET_AG    ||
            }                                                                                                        // | || [B.2] END_AG    ||
            if strings.TrimSpace(m.Model.ID) != "" {                                                                 // | || [B.2] CHK_MD    ||
                if m.Model.ProviderID != "" {                                                                        // | || [B.2] CHK_PR    ||
                    model = m.Model.ProviderID + "/" + m.Model.ID                                                    // | || [B.2] SET_PM    ||
                } else {                                                                                             // | || [B.2] EL_PR     ||
                    model = m.Model.ID                                                                               // | || [B.2] SET_M     ||
                }                                                                                                    // | || [B.2] END_PR    ||
            }                                                                                                        // | || [B.2] END_MD    ||
            for _, pt := range m.Content {                                                                           // | || [B.2] LP_PT     ||
                if pt.Type == "tool" {                                                                               // | || [B.2] IS_TL     ||
                    toolCalls++                                                                                      // | || [B.2] INC_TL    ||
                }                                                                                                    // | || [B.2] END_TL    ||
            }                                                                                                        // | || [B.2] END_LPT   ||
        }                                                                                                            // | || [B.2] END_U_A   ||
    }                                                                                                                // | || [B.2] END_LCNT  ||
    title := ScrubTranscriptSecrets(deriveReadableTitle(doc), dotEnvPath)                                            // | || [B.2] GET_TTL   ||
    created := formatLocalMillis(doc.Info.Time.Created)                                                              // | || [B.2] GET_CRT   ||
    updated := formatLocalMillis(doc.Info.Time.Updated)                                                              // | || [B.2] GET_UPD   ||
    outcome := strings.TrimSpace(doc.Info.Outcome)                                                                   // | || [B.2] GET_OUT   ||
    if outcome == "" {                                                                                               // | || [B.2] DEF_OUT   ||
        outcome = "recorded"                                                                                         // | || [B.2] SET_OUT   ||
    }                                                                                                                // | || [B.2] END_OUT   ||
    stamp := time.UnixMilli(doc.Info.Time.Created).Local().Format("2006-01-02_1504")                                 // | || [B.2] MK_STP    ||
    if doc.Info.Time.Created <= 0 {                                                                                  // | || [B.2] CHK_STP   ||
        stamp = time.Now().Local().Format("2006-01-02_1504")                                                         // | || [B.2] DEF_STP   ||
    }                                                                                                                // | || [B.2] END_STP   ||
    shortID := doc.Info.ID                                                                                           // | || [B.2] GET_SID   ||
    if len(shortID) > 16 {                                                                                           // | || [B.2] CAP_SID   ||
        shortID = shortID[:16]                                                                                       // | || [B.2] CUT_SID   ||
    }                                                                                                                // | || [B.2] END_SID   ||
    relFile := filepath.Join("sessions", stamp+"_"+shortID+".md")                                                    // | || [B.2] MK_REL    ||
    meta := TranscriptSessionMeta{                                                                                   // | || [B.2] MK_META   ||
        SessionID: doc.Info.ID, Title: title, CreatedLocal: created, UpdatedLocal: updated,                          // | || [B.2] M_1       ||
        Agent: agent, Model: model, Outcome: outcome, TurnsCount: turns,                                             // | || [B.2] M_2       ||
        ToolCallsCount: toolCalls, MarkdownFile: relFile,                                                            // | || [B.2] M_3       ||
    }                                                                                                                // | || [B.2] END_META  ||
    var b strings.Builder                                                                                            // | || [B.2] MK_B      ||
    b.WriteString("# Silas Oren Session Transcript\n\n")                                                             // | || [B.2] W_H1      ||
    b.WriteString("> Structured readable transcript by `omni-era transcript` (zero raw JSON).\n\n")                  // | || [B.2] W_SUB     ||
    b.WriteString("## Session Overview\n\n")                                                                         // | || [B.2] W_OV      ||
    b.WriteString("| Field | Value |\n| :--- | :--- |\n")                                                            // | || [B.2] W_TBL     ||
    b.WriteString(fmt.Sprintf("| **Title** | %s |\n", title))                                                        // | || [B.2] W_R1      ||
    b.WriteString(fmt.Sprintf("| **Session ID** | `%s` |\n", doc.Info.ID))                                           // | || [B.2] W_R2      ||
    b.WriteString(fmt.Sprintf("| **Started** | %s |\n", created))                                                    // | || [B.2] W_R3      ||
    b.WriteString(fmt.Sprintf("| **Updated** | %s |\n", updated))                                                    // | || [B.2] W_R4      ||
    b.WriteString(fmt.Sprintf("| **Agent & Vocal Organ** | `%s` / `%s` |\n", agent, model))                          // | || [B.2] W_R5      ||
    b.WriteString(fmt.Sprintf("| **Workspace** | `%s` |\n", doc.Info.Location.Directory))                            // | || [B.2] W_R6      ||
    b.WriteString(fmt.Sprintf("| **Turns / Tool Calls / Outcome** | %d turns, %d tools, `%s` |\n\n",                 // | || [B.2] W_R7A     ||
        turns, toolCalls, outcome))                                                                                  // | || [B.2] W_R7B     ||
    b.WriteString("---\n\n")                                                                                         // | || [B.2] W_HR      ||
    turnNo := 0                                                                                                      // | || [B.2] VAR_TNO   ||
    for _, msg := range doc.Messages {                                                                               // | || [B.2] LP_MSG    ||
        ts := formatLocalMillis(msg.Time.Created)                                                                    // | || [B.2] MSG_TS    ||
        if msg.Type == "user" {                                                                                      // | || [B.2] IS_USR    ||
            turnNo++                                                                                                 // | || [B.2] INC_TNO   ||
            b.WriteString(fmt.Sprintf("## Turn %02d\n\n", turnNo))                                                   // | || [B.2] W_TRN     ||
            b.WriteString(fmt.Sprintf("### Sovereign Operator (Seanje) -- *%s*\n\n", ts))                            // | || [B.2] W_OP      ||
            txt := ScrubTranscriptSecrets(strings.TrimSpace(msg.Text), dotEnvPath)                                   // | || [B.2] SCR_U     ||
            b.WriteString(txt + "\n\n")                                                                              // | || [B.2] W_UTX     ||
            continue                                                                                                 // | || [B.2] CNT_U     ||
        }                                                                                                            // | || [B.2] END_USR   ||
        if msg.Type != "assistant" {                                                                                 // | || [B.2] CHK_AST   ||
            continue                                                                                                 // | || [B.2] CNT_NA    ||
        }                                                                                                            // | || [B.2] END_AST   ||
        if turnNo == 0 {                                                                                             // | || [B.2] CHK_T0    ||
            turnNo = 1                                                                                               // | || [B.2] SET_T1    ||
            b.WriteString("## Turn 01\n\n")                                                                          // | || [B.2] W_T1      ||
        }                                                                                                            // | || [B.2] END_T0    ||
        mAgent := msg.Agent                                                                                          // | || [B.2] GET_MA    ||
        if mAgent == "" {                                                                                            // | || [B.2] DEF_MA    ||
            mAgent = agent                                                                                           // | || [B.2] SET_MA    ||
        }                                                                                                            // | || [B.2] END_MA    ||
        mModel := msg.Model.ID                                                                                       // | || [B.2] GET_MM    ||
        if mModel == "" {                                                                                            // | || [B.2] DEF_MM    ||
            mModel = model                                                                                           // | || [B.2] SET_MM    ||
        }                                                                                                            // | || [B.2] END_MM    ||
        b.WriteString(fmt.Sprintf("### Silas Oren (`%s` / `%s`) -- *%s*\n\n", mAgent, mModel, ts))                   // | || [B.2] W_SIL     ||
        var thoughts []string                                                                                        // | || [B.2] VAR_THT   ||
        var speeches []string                                                                                        // | || [B.2] VAR_SPC   ||
        var tools []openCodeExportPart                                                                               // | || [B.2] VAR_TLP   ||
        for _, pt := range msg.Content {                                                                             // | || [B.2] LP_CP     ||
            if pt.Type == "tool" {                                                                                   // | || [B.2] IS_TP     ||
                tools = append(tools, pt)                                                                            // | || [B.2] ADD_TP    ||
            } else if pt.Type == "reasoning" && strings.TrimSpace(pt.Text) != "" {                                   // | || [B.2] IS_RSN    ||
                thoughts = append(thoughts, strings.TrimSpace(pt.Text))                                              // | || [B.2] ADD_RSN   ||
            } else if strings.TrimSpace(pt.Text) != "" {                                                             // | || [B.2] IS_TX     ||
                th, sp := SplitThoughtAndSpeech(pt.Text)                                                             // | || [B.2] DO_SPL    ||
                thoughts = append(thoughts, th...)                                                                   // | || [B.2] ADD_TH    ||
                if sp != "" {                                                                                        // | || [B.2] CHK_SP    ||
                    speeches = append(speeches, sp)                                                                  // | || [B.2] ADD_SP    ||
                }                                                                                                    // | || [B.2] END_SP    ||
            }                                                                                                        // | || [B.2] END_PT    ||
        }                                                                                                            // | || [B.2] END_LCP   ||
        if len(thoughts) > 0 {                                                                                       // | || [B.2] CHK_TH    ||
            b.WriteString("#### Deliberation (`[BLOCK Eval]`)\n\n")                                                  // | || [B.2] W_THH     ||
            for _, th := range thoughts {                                                                            // | || [B.2] LP_TH     ||
                writeBlockquotedText(&b, ScrubTranscriptSecrets(th, dotEnvPath))                                     // | || [B.2] W_THQ     ||
                b.WriteString("\n")                                                                                  // | || [B.2] W_THN     ||
            }                                                                                                        // | || [B.2] END_LTH   ||
        }                                                                                                            // | || [B.2] END_CTH   ||
        if len(tools) > 0 {                                                                                          // | || [B.2] CHK_TLS   ||
            b.WriteString("#### Tool Organs Invoked\n\n")                                                            // | || [B.2] W_TLH     ||
            for _, tl := range tools {                                                                               // | || [B.2] LP_TL     ||
                dur := int64(0)                                                                                      // | || [B.2] VAR_DR    ||
                if tl.Time.Completed >= tl.Time.Ran && tl.Time.Ran > 0 {                                             // | || [B.2] CHK_DR    ||
                    dur = tl.Time.Completed - tl.Time.Ran                                                            // | || [B.2] SET_DR    ||
                }                                                                                                    // | || [B.2] END_DR    ||
                st := tl.State.Status                                                                                // | || [B.2] GET_ST    ||
                if st == "" {                                                                                        // | || [B.2] DEF_ST    ||
                    st = "completed"                                                                                 // | || [B.2] SET_ST    ||
                }                                                                                                    // | || [B.2] END_ST    ||
                b.WriteString(fmt.Sprintf("- **`%s`** -- status: `%s` (%d ms)\n", tl.Name, st, dur))                 // | || [B.2] W_TLI     ||
                if len(tl.State.Input) > 0 {                                                                         // | || [B.2] CHK_IN    ||
                    b.WriteString("  - **Parameters:**\n")                                                           // | || [B.2] W_PIN     ||
                    writeReadableMapMarkdown(&b, tl.State.Input, "    ")                                             // | || [B.2] W_MIN     ||
                }                                                                                                    // | || [B.2] END_IN    ||
                if len(tl.State.Content) > 0 {                                                                       // | || [B.2] CHK_RC    ||
                    b.WriteString("  - **Receipt:**\n")                                                              // | || [B.2] W_RCH     ||
                    for _, rc := range tl.State.Content {                                                            // | || [B.2] LP_RC     ||
                        cleanRC := ScrubTranscriptSecrets(rc.Text, dotEnvPath)                                       // | || [B.2] SCR_RC    ||
                        writeReadableToolText(&b, cleanRC, "    ")                                                   // | || [B.2] W_RCT     ||
                    }                                                                                                // | || [B.2] END_LRC   ||
                }                                                                                                    // | || [B.2] END_RC    ||
            }                                                                                                        // | || [B.2] END_LTL   ||
            b.WriteString("\n")                                                                                      // | || [B.2] W_TLN     ||
        }                                                                                                            // | || [B.2] END_CTLS  ||
        if len(speeches) > 0 {                                                                                       // | || [B.2] CHK_SPC   ||
            b.WriteString("#### Spoken Block 5 Response\n\n")                                                        // | || [B.2] W_SPH     ||
            joined := ScrubTranscriptSecrets(strings.Join(speeches, "\n\n"), dotEnvPath)                             // | || [B.2] SCR_SP    ||
            b.WriteString(joined + "\n\n")                                                                           // | || [B.2] W_SPT     ||
        }                                                                                                            // | || [B.2] END_SPC   ||
        b.WriteString("---\n\n")                                                                                     // | || [B.2] W_SEP     ||
    }                                                                                                                // | || [B.2] END_LMSG  ||
    return meta, b.String(), nil                                                                                     // | || [B.2] RET_RND   ||
}                                                                                                                    // | || [B.2] FN_RNDE   ||
                                                                                                                     // | || [B.2] SP_1      ||
// SyncOpenCodeTranscripts exports OpenCode sessions into structured Markdown files and INDEX.md.                    // | || [B.2] DOC_SYN   ||
func (t *TranscriptEngine) SyncOpenCodeTranscripts(includeAll bool) (TranscriptSyncReport, error) {                  // | || [B.2] FN_SYN    ||
    dir := t.Paths.TranscriptsDir                                                                                    // | || [B.2] GET_DIR   ||
    if dir == "" {                                                                                                   // | || [B.2] CHK_DIR   ||
        dir = filepath.Join(t.Paths.EraDir, "transcripts")                                                           // | || [B.2] DEF_DIR   ||
    }                                                                                                                // | || [B.2] END_DIR   ||
    rep := TranscriptSyncReport{                                                                                     // | || [B.2] MK_REP    ||
        TranscriptsDir: dir, IndexPath: filepath.Join(dir, "INDEX.md"),                                              // | || [B.2] R_1       ||
        LatestPath: filepath.Join(dir, "LATEST_SESSION.md"),                                                         // | || [B.2] R_2       ||
        LiveStreamPath: filepath.Join(dir, "LIVE_ROUTER_STREAM.md"), T4State: "+1:PROCEED",                          // | || [B.2] R_3       ||
    }                                                                                                                // | || [B.2] END_REP   ||
    if err := os.MkdirAll(filepath.Join(dir, "sessions"), 0o755); err != nil {                                       // | || [B.2] MK_SDIR   ||
        return rep, err                                                                                              // | || [B.2] ERR_SD    ||
    }                                                                                                                // | || [B.2] END_MSD   ||
    ocBin := t.OpenCodeBin                                                                                           // | || [B.2] GET_OC    ||
    if ocBin == "" {                                                                                                 // | || [B.2] CHK_OC    ||
        ocBin = resolveOpenCodeBinary()                                                                              // | || [B.2] RES_OC    ||
    }                                                                                                                // | || [B.2] END_OC    ||
    if ocBin == "" {                                                                                                 // | || [B.2] MISS_OC   ||
        rep.T4State = "0:AWAIT"                                                                                      // | || [B.2] SET_AW    ||
        return rep, nil                                                                                              // | || [B.2] RET_AW    ||
    }                                                                                                                // | || [B.2] END_MOC   ||
    ctx, cancel := context.WithTimeout(context.Background(), TranscriptExportTimeout)                                // | || [B.2] MK_CTX    ||
    listOut, lErr := exec.CommandContext(ctx, ocBin, "session", "list").CombinedOutput()                             // | || [B.2] DO_LST    ||
    cancel()                                                                                                         // | || [B.2] CAN_CTX   ||
    if lErr != nil {                                                                                                 // | || [B.2] CHK_LE    ||
        return rep, fmt.Errorf("opencode session list failed: %w", lErr)                                             // | || [B.2] ERR_LE    ||
    }                                                                                                                // | || [B.2] END_LE    ||
    ids := extractOrderedSessionIDs(string(listOut))                                                                 // | || [B.2] GET_IDS   ||
    rep.SessionsTotal = len(ids)                                                                                     // | || [B.2] SET_TOT   ||
    var latestMD string                                                                                              // | || [B.2] VAR_LMD   ||
    for _, sid := range ids {                                                                                        // | || [B.2] LP_SID    ||
        eCtx, eCancel := context.WithTimeout(context.Background(), TranscriptExportTimeout)                          // | || [B.2] MK_ECTX   ||
        raw, eErr := exec.CommandContext(eCtx, ocBin, "session", "export", sid).Output()                             // | || [B.2] DO_EXP    ||
        eCancel()                                                                                                    // | || [B.2] CAN_E     ||
        if eErr != nil || len(raw) == 0 {                                                                            // | || [B.2] CHK_EE    ||
            continue                                                                                                 // | || [B.2] CNT_EE    ||
        }                                                                                                            // | || [B.2] END_EE    ||
        if !includeAll && t.Paths.RepoRoot != "" {                                                                   // | || [B.2] CHK_DIRF  ||
            var peek struct {                                                                                        // | || [B.2] VAR_PK    ||
                Info struct {                                                                                        // | || [B.2] PK_I      ||
                    Location struct {                                                                                // | || [B.2] PK_L      ||
                        Directory string `json:"directory"`                                                          // | || [B.2] PK_D      ||
                    } `json:"location"`                                                                              // | || [B.2] PK_LE     ||
                } `json:"info"`                                                                                      // | || [B.2] PK_IE     ||
            }                                                                                                        // | || [B.2] END_PK    ||
            if json.Unmarshal(raw, &peek) == nil && peek.Info.Location.Directory != "" {                             // | || [B.2] PAR_PK    ||
                if !strings.HasPrefix(peek.Info.Location.Directory, t.Paths.RepoRoot) {                              // | || [B.2] MIS_DIR   ||
                    continue                                                                                         // | || [B.2] SKP_DIR   ||
                }                                                                                                    // | || [B.2] END_MD2   ||
            }                                                                                                        // | || [B.2] END_PPK   ||
        }                                                                                                            // | || [B.2] END_DF    ||
        meta, md, rErr := RenderOpenCodeExportMarkdown(raw, t.Paths.DotEnvPath)                                      // | || [B.2] DO_RND    ||
        if rErr != nil {                                                                                             // | || [B.2] CHK_RE    ||
            continue                                                                                                 // | || [B.2] CNT_RE    ||
        }                                                                                                            // | || [B.2] END_RE    ||
        absOut := filepath.Join(dir, meta.MarkdownFile)                                                              // | || [B.2] MK_ABS    ||
        meta.AbsPath = absOut                                                                                        // | || [B.2] SET_ABS   ||
        chg, wErr := WriteFileIfChanged(absOut, []byte(md), 0o644)                                                   // | || [B.2] WR_SES    ||
        if wErr != nil {                                                                                             // | || [B.2] CHK_WE    ||
            continue                                                                                                 // | || [B.2] CNT_WE    ||
        }                                                                                                            // | || [B.2] END_WE    ||
        if chg {                                                                                                     // | || [B.2] HIT_CHG   ||
            rep.SessionsChanged++                                                                                    // | || [B.2] INC_CHG   ||
        }                                                                                                            // | || [B.2] END_CHG   ||
        if latestMD == "" {                                                                                          // | || [B.2] HIT_LAT   ||
            latestMD = md                                                                                            // | || [B.2] SET_LAT   ||
        }                                                                                                            // | || [B.2] END_LAT   ||
        rep.Sessions = append(rep.Sessions, meta)                                                                    // | || [B.2] ADD_SES   ||
        rep.SessionsRendered++                                                                                       // | || [B.2] INC_RND   ||
    }                                                                                                                // | || [B.2] END_LSID  ||
    if latestMD != "" {                                                                                              // | || [B.2] WR_LAT    ||
        _, _ = WriteFileIfChanged(rep.LatestPath, []byte(latestMD), 0o644)                                           // | || [B.2] DO_LAT    ||
    }                                                                                                                // | || [B.2] END_WLAT  ||
    idxMD := buildTranscriptIndexMarkdown(rep)                                                                       // | || [B.2] BLD_IDX   ||
    _, _ = WriteFileIfChanged(rep.IndexPath, []byte(idxMD), 0o644)                                                   // | || [B.2] WR_IDX    ||
    return rep, nil                                                                                                  // | || [B.2] RET_SYN   ||
}                                                                                                                    // | || [B.2] FN_SYNE   ||
                                                                                                                     // | || [B.2] SP_2      ||
func extractOrderedSessionIDs(listOut string) []string {                                                             // | || [B.2] FN_EOS    ||
    seen := map[string]bool{}                                                                                        // | || [B.2] MK_SEEN   ||
    var out []string                                                                                                 // | || [B.2] VAR_OUT   ||
    for _, line := range strings.Split(listOut, "\n") {                                                              // | || [B.2] LP_LN     ||
        if m := reSessionID.FindString(line); m != "" && !seen[m] {                                                  // | || [B.2] HIT_ID    ||
            seen[m] = true                                                                                           // | || [B.2] MRK_ID    ||
            out = append(out, m)                                                                                     // | || [B.2] ADD_ID    ||
        }                                                                                                            // | || [B.2] END_HID   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    return out                                                                                                       // | || [B.2] RET_EOS   ||
}                                                                                                                    // | || [B.2] FN_EOSE   ||
                                                                                                                     // | || [B.2] SP_3      ||
func buildTranscriptIndexMarkdown(rep TranscriptSyncReport) string {                                                 // | || [B.2] FN_BIDX   ||
    var b strings.Builder                                                                                            // | || [B.2] MK_B      ||
    b.WriteString("# Silas Oren -- Readable Session Transcripts Index\n\n")                                          // | || [B.2] W_H1      ||
    b.WriteString("> OpenCode & `:11435` Continuity Router sessions in plain Markdown.\n")                           // | || [B.2] W_S1      ||
    b.WriteString(fmt.Sprintf("> Updated: %s | Sessions: %d | Quick open: ",                                         // | || [B.2] W_S2      ||
        time.Now().Local().Format("2006-01-02 15:04:05 MST"), rep.SessionsRendered))                                 // | || [B.2] W_S3      ||
    b.WriteString("[LATEST_SESSION.md](./LATEST_SESSION.md) | ")                                                     // | || [B.2] W_S4A     ||
    b.WriteString("[LIVE_ROUTER_STREAM.md](./LIVE_ROUTER_STREAM.md)\n\n")                                            // | || [B.2] W_S4B     ||
    b.WriteString("| # | Started | Session | Organ | Turns | Tools | Outcome | Topic |\n")                           // | || [B.2] W_TH      ||
    b.WriteString("| :--- | :--- | :--- | :--- | ---: | ---: | :--- | :--- |\n")                                     // | || [B.2] W_TS      ||
    for i, s := range rep.Sessions {                                                                                 // | || [B.2] LP_S      ||
        link := fmt.Sprintf("[`%s`](./%s)", s.SessionID, filepath.ToSlash(s.MarkdownFile))                           // | || [B.2] MK_LNK    ||
        b.WriteString(fmt.Sprintf("| %d | %s | %s | `%s`/`%s` | %d | %d | `%s` | %s |\n",                            // | || [B.2] W_ROW1    ||
            i+1, s.CreatedLocal, link, s.Agent, s.Model, s.TurnsCount, s.ToolCallsCount, s.Outcome,                  // | || [B.2] W_ROW2A   ||
            s.Title))                                                                                                // | || [B.2] W_ROW2B   ||
    }                                                                                                                // | || [B.2] END_LS    ||
    if len(rep.Sessions) == 0 {                                                                                      // | || [B.2] CHK_ES    ||
        b.WriteString("| - | - | *(No sessions recorded yet)* | - | 0 | 0 | - | - |\n")                              // | || [B.2] W_EMP     ||
    }                                                                                                                // | || [B.2] END_ES    ||
    return b.String()                                                                                                // | || [B.2] RET_IDX   ||
}                                                                                                                    // | || [B.2] FN_BIDXE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Live :11435 Continuity Router Stream Tap | Z=0 LIVE TAP ]-------------------------------------+ || [B.3] LIVE_TAP  ||
// ||   + - [ DOC: Zero-Latency SSE & JSON Turn Recorder for Continue IDE, Probes & Direct Clients ] - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Appends clean Markdown turns to LIVE_ROUTER_STREAM.md even for non-OpenCode clients like Continue.  : ||                 ||
// ||   : Systems : Reassembles OpenAI SSE delta chunks or JSON completions, scrubs secrets, and caps file size <=1MiB. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ExtractLiveResponseParts parses OpenAI JSON or SSE delta bytes into thoughts, tools, and speech.                  // | || [B.3] DOC_ELR   ||
func ExtractLiveResponseParts(rawResp []byte) ([]string, []string, string) {                                         // | || [B.3] FN_ELR    ||
    trimmed := strings.TrimSpace(string(rawResp))                                                                    // | || [B.3] TRM_R     ||
    if trimmed == "" {                                                                                               // | || [B.3] CHK_EM    ||
        return nil, nil, ""                                                                                          // | || [B.3] RET_EM    ||
    }                                                                                                                // | || [B.3] END_EM    ||
    var textBuf strings.Builder                                                                                      // | || [B.3] MK_TB     ||
    var reasonBuf strings.Builder                                                                                    // | || [B.3] MK_RB     ||
    toolSeen := map[string]bool{}                                                                                    // | || [B.3] MK_TS     ||
    var toolNames []string                                                                                           // | || [B.3] VAR_TN    ||
    addTool := func(name string) {                                                                                   // | || [B.3] FN_AT     ||
        n := strings.TrimSpace(name)                                                                                 // | || [B.3] TRM_N     ||
        if n != "" && !toolSeen[n] {                                                                                 // | || [B.3] CHK_N     ||
            toolSeen[n] = true                                                                                       // | || [B.3] MRK_N     ||
            toolNames = append(toolNames, n)                                                                         // | || [B.3] APP_N     ||
        }                                                                                                            // | || [B.3] END_CN    ||
    }                                                                                                                // | || [B.3] END_AT    ||
    if strings.Contains(trimmed, "data:") {                                                                          // | || [B.3] IS_SSE    ||
        for _, line := range strings.Split(trimmed, "\n") {                                                          // | || [B.3] LP_SL     ||
            ln := strings.TrimSpace(line)                                                                            // | || [B.3] TRM_SL    ||
            if !strings.HasPrefix(ln, "data:") {                                                                     // | || [B.3] CHK_DP    ||
                continue                                                                                             // | || [B.3] CNT_DP    ||
            }                                                                                                        // | || [B.3] END_DP    ||
            body := strings.TrimSpace(strings.TrimPrefix(ln, "data:"))                                               // | || [B.3] GET_BD    ||
            if body == "" || body == "[DONE]" {                                                                      // | || [B.3] CHK_DN    ||
                continue                                                                                             // | || [B.3] CNT_DN    ||
            }                                                                                                        // | || [B.3] END_DN    ||
            var chunk struct {                                                                                       // | || [B.3] VAR_CK    ||
                Choices []struct {                                                                                   // | || [B.3] CK_CH     ||
                    Delta struct {                                                                                   // | || [B.3] CK_DL     ||
                        Content   string `json:"content"`                                                            // | || [B.3] DL_C      ||
                        Reasoning string `json:"reasoning_content"`                                                  // | || [B.3] DL_R      ||
                        ReasonAlt string `json:"reasoning"`                                                          // | || [B.3] DL_RA     ||
                        ToolCalls []struct {                                                                         // | || [B.3] DL_TC     ||
                            Function struct {                                                                        // | || [B.3] TC_FN     ||
                                Name string `json:"name"`                                                            // | || [B.3] FN_NM     ||
                            } `json:"function"`                                                                      // | || [B.3] TC_FNE    ||
                        } `json:"tool_calls"`                                                                        // | || [B.3] DL_TCE    ||
                    } `json:"delta"`                                                                                 // | || [B.3] CK_DLE    ||
                } `json:"choices"`                                                                                   // | || [B.3] CK_CHE    ||
            }                                                                                                        // | || [B.3] END_CK    ||
            if json.Unmarshal([]byte(body), &chunk) == nil {                                                         // | || [B.3] PAR_CK    ||
                for _, ch := range chunk.Choices {                                                                   // | || [B.3] LP_CH     ||
                    textBuf.WriteString(ch.Delta.Content)                                                            // | || [B.3] W_DC      ||
                    reasonBuf.WriteString(ch.Delta.Reasoning)                                                        // | || [B.3] W_DR      ||
                    reasonBuf.WriteString(ch.Delta.ReasonAlt)                                                        // | || [B.3] W_DRA     ||
                    for _, tc := range ch.Delta.ToolCalls {                                                          // | || [B.3] LP_TC     ||
                        addTool(tc.Function.Name)                                                                    // | || [B.3] ADD_TC    ||
                    }                                                                                                // | || [B.3] END_LTC   ||
                }                                                                                                    // | || [B.3] END_LCH   ||
            }                                                                                                        // | || [B.3] END_PCK   ||
        }                                                                                                            // | || [B.3] END_LSL   ||
    } else {                                                                                                         // | || [B.3] IS_JSN    ||
        var full struct {                                                                                            // | || [B.3] VAR_FL    ||
            Choices []struct {                                                                                       // | || [B.3] FL_CH     ||
                Message struct {                                                                                     // | || [B.3] FL_MS     ||
                    Content   string `json:"content"`                                                                // | || [B.3] MS_C      ||
                    Reasoning string `json:"reasoning_content"`                                                      // | || [B.3] MS_R      ||
                    ReasonAlt string `json:"reasoning"`                                                              // | || [B.3] MS_RA     ||
                    ToolCalls []struct {                                                                             // | || [B.3] MS_TC     ||
                        Function struct {                                                                            // | || [B.3] MF_FN     ||
                            Name string `json:"name"`                                                                // | || [B.3] MF_NM     ||
                        } `json:"function"`                                                                          // | || [B.3] MF_FNE    ||
                    } `json:"tool_calls"`                                                                            // | || [B.3] MS_TCE    ||
                } `json:"message"`                                                                                   // | || [B.3] FL_MSE    ||
            } `json:"choices"`                                                                                       // | || [B.3] FL_CHE    ||
            Message struct {                                                                                         // | || [B.3] OLL_MS    ||
                Content string `json:"content"`                                                                      // | || [B.3] OM_C      ||
            } `json:"message"`                                                                                       // | || [B.3] OLL_MSE   ||
        }                                                                                                            // | || [B.3] END_FL    ||
        if json.Unmarshal([]byte(trimmed), &full) == nil {                                                           // | || [B.3] PAR_FL    ||
            for _, ch := range full.Choices {                                                                        // | || [B.3] LP_FCH    ||
                textBuf.WriteString(ch.Message.Content)                                                              // | || [B.3] W_FC      ||
                reasonBuf.WriteString(ch.Message.Reasoning)                                                          // | || [B.3] W_FR      ||
                reasonBuf.WriteString(ch.Message.ReasonAlt)                                                          // | || [B.3] W_FRA     ||
                for _, tc := range ch.Message.ToolCalls {                                                            // | || [B.3] LP_FTC    ||
                    addTool(tc.Function.Name)                                                                        // | || [B.3] ADD_FTC   ||
                }                                                                                                    // | || [B.3] END_FTC   ||
            }                                                                                                        // | || [B.3] END_LFCH  ||
            if textBuf.Len() == 0 && full.Message.Content != "" {                                                    // | || [B.3] CHK_OM    ||
                textBuf.WriteString(full.Message.Content)                                                            // | || [B.3] W_OM      ||
            }                                                                                                        // | || [B.3] END_OM    ||
        }                                                                                                            // | || [B.3] END_PFL   ||
    }                                                                                                                // | || [B.3] END_SSEJ  ||
    thoughts, speech := SplitThoughtAndSpeech(textBuf.String())                                                      // | || [B.3] DO_SPL    ||
    if rs := strings.TrimSpace(reasonBuf.String()); rs != "" {                                                       // | || [B.3] CHK_RS    ||
        thoughts = append([]string{rs}, thoughts...)                                                                 // | || [B.3] PRE_RS    ||
    }                                                                                                                // | || [B.3] END_RS    ||
    return thoughts, toolNames, speech                                                                               // | || [B.3] RET_ELR   ||
}                                                                                                                    // | || [B.3] FN_ELRE   ||
                                                                                                                     // | || [B.3] SP_1      ||
func extractLastUserPrompt(reqMap map[string]any) string {                                                           // | || [B.3] FN_ELU    ||
    msgs, ok := reqMap["messages"].([]any)                                                                           // | || [B.3] GET_MS    ||
    if !ok {                                                                                                         // | || [B.3] CHK_MS    ||
        return ""                                                                                                    // | || [B.3] RET_EM    ||
    }                                                                                                                // | || [B.3] END_MS    ||
    for i := len(msgs) - 1; i >= 0; i-- {                                                                            // | || [B.3] LP_REV    ||
        m, ok := msgs[i].(map[string]any)                                                                            // | || [B.3] GET_M     ||
        if !ok {                                                                                                     // | || [B.3] CHK_M     ||
            continue                                                                                                 // | || [B.3] CNT_M     ||
        }                                                                                                            // | || [B.3] END_M     ||
        role, _ := m["role"].(string)                                                                                // | || [B.3] GET_RL    ||
        if role != "user" {                                                                                          // | || [B.3] CHK_RL    ||
            continue                                                                                                 // | || [B.3] CNT_RL    ||
        }                                                                                                            // | || [B.3] END_RL    ||
        if s, ok := m["content"].(string); ok {                                                                      // | || [B.3] IS_STR    ||
            return strings.TrimSpace(s)                                                                              // | || [B.3] RET_STR   ||
        }                                                                                                            // | || [B.3] END_STR   ||
        if parts, ok := m["content"].([]any); ok {                                                                   // | || [B.3] IS_ARR    ||
            var sb strings.Builder                                                                                   // | || [B.3] MK_SB     ||
            for _, pt := range parts {                                                                               // | || [B.3] LP_PT     ||
                if pm, ok := pt.(map[string]any); ok {                                                               // | || [B.3] IS_PM     ||
                    if tx, ok := pm["text"].(string); ok {                                                           // | || [B.3] IS_TX     ||
                        sb.WriteString(tx)                                                                           // | || [B.3] W_TX      ||
                        sb.WriteString("\n")                                                                         // | || [B.3] W_NL      ||
                    }                                                                                                // | || [B.3] END_TX    ||
                }                                                                                                    // | || [B.3] END_PM    ||
            }                                                                                                        // | || [B.3] END_LPT   ||
            return strings.TrimSpace(sb.String())                                                                    // | || [B.3] RET_ARR   ||
        }                                                                                                            // | || [B.3] END_ARR   ||
    }                                                                                                                // | || [B.3] END_LPR   ||
    return ""                                                                                                        // | || [B.3] RET_NON   ||
}                                                                                                                    // | || [B.3] FN_ELUE   ||
                                                                                                                     // | || [B.3] SP_2      ||
// AppendLiveRouterTurn appends one readable Markdown entry for a live :11435 completion turn.                       // | || [B.3] DOC_ALR   ||
func AppendLiveRouterTurn(                                                                                           // | || [B.3] FN_ALR    ||
    paths WorkspacePaths, rec RouteReceipt, reqMap map[string]any, rawResp []byte,                                   // | || [B.3] ALR_SIG   ||
) error {                                                                                                            // | || [B.3] ALR_RET   ||
    dir := paths.TranscriptsDir                                                                                      // | || [B.3] GET_DIR   ||
    if dir == "" && paths.EraDir != "" {                                                                             // | || [B.3] CHK_DIR   ||
        dir = filepath.Join(paths.EraDir, "transcripts")                                                             // | || [B.3] DEF_DIR   ||
    }                                                                                                                // | || [B.3] END_DIR   ||
    if dir == "" {                                                                                                   // | || [B.3] CHK_EMP   ||
        return nil                                                                                                   // | || [B.3] RET_NIL   ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    thoughts, tools, speech := ExtractLiveResponseParts(rawResp)                                                     // | || [B.3] EXT_RSP   ||
    prompt := extractLastUserPrompt(reqMap)                                                                          // | || [B.3] EXT_PRM   ||
    if prompt == "" && speech == "" && len(tools) == 0 {                                                             // | || [B.3] CHK_NOP   ||
        return nil                                                                                                   // | || [B.3] RET_NOP   ||
    }                                                                                                                // | || [B.3] END_NOP   ||
    liveTranscriptMu.Lock()                                                                                          // | || [B.3] LOCK      ||
    defer liveTranscriptMu.Unlock()                                                                                  // | || [B.3] UNLOCK    ||
    if err := os.MkdirAll(dir, 0o755); err != nil {                                                                  // | || [B.3] MK_DIR    ||
        return err                                                                                                   // | || [B.3] ERR_MD    ||
    }                                                                                                                // | || [B.3] END_MD    ||
    path := filepath.Join(dir, "LIVE_ROUTER_STREAM.md")                                                              // | || [B.3] P_LIVE    ||
    needHdr := false                                                                                                 // | || [B.3] VAR_NH    ||
    if st, err := os.Stat(path); err != nil || st.Size() == 0 {                                                      // | || [B.3] CHK_ST    ||
        needHdr = true                                                                                               // | || [B.3] SET_NH    ||
    } else if st.Size() > MaxLiveStreamFileBytes {                                                                   // | || [B.3] CHK_ROT   ||
        _ = os.Rename(path, filepath.Join(dir, "LIVE_ROUTER_STREAM.prev.md"))                                        // | || [B.3] DO_ROT    ||
        needHdr = true                                                                                               // | || [B.3] SET_NH2   ||
    }                                                                                                                // | || [B.3] END_ST    ||
    var b strings.Builder                                                                                            // | || [B.3] MK_B      ||
    if needHdr {                                                                                                     // | || [B.3] CHK_NH    ||
        b.WriteString("# Silas Oren -- Live `:11435` Continuity Router Stream\n\n")                                  // | || [B.3] W_LH1     ||
        b.WriteString("> Real-time readable Markdown log via `omni-era` (zero raw JSON).\n\n")                       // | || [B.3] W_LSUB    ||
    }                                                                                                                // | || [B.3] END_NH    ||
    nowLocal := time.Now().Local().Format("2006-01-02 15:04:05 MST")                                                 // | || [B.3] GET_NOW   ||
    b.WriteString(fmt.Sprintf("## %s -- Silas (`%s` via `%s` | `%s`)\n\n",                                           // | || [B.3] W_TH1     ||
        nowLocal, rec.ModelUsed, rec.ActiveRungID, rec.CorridorTier))                                                // | || [B.3] W_TH2     ||
    if prompt != "" {                                                                                                // | || [B.3] CHK_PR    ||
        pClamped, _ := ClampUTF8HeadTail(ScrubTranscriptSecrets(prompt, paths.DotEnvPath), 2048)                     // | || [B.3] CLM_PR    ||
        b.WriteString("### Prompt\n\n" + pClamped + "\n\n")                                                          // | || [B.3] W_PR      ||
    }                                                                                                                // | || [B.3] END_PR    ||
    if len(thoughts) > 0 {                                                                                           // | || [B.3] CHK_TH    ||
        rawTh := ScrubTranscriptSecrets(strings.Join(thoughts, "\n"), paths.DotEnvPath)                              // | || [B.3] CLM_TH1   ||
        thClamped, _ := ClampUTF8HeadTail(rawTh, 1500)                                                               // | || [B.3] CLM_TH2   ||
        b.WriteString("### Deliberation\n\n")                                                                        // | || [B.3] W_THH     ||
        writeBlockquotedText(&b, thClamped)                                                                          // | || [B.3] W_THQ     ||
        b.WriteString("\n")                                                                                          // | || [B.3] W_THN     ||
    }                                                                                                                // | || [B.3] END_TH    ||
    if len(tools) > 0 {                                                                                              // | || [B.3] CHK_TL    ||
        b.WriteString("### Tool Organs Requested\n\n- `" + strings.Join(tools, "`, `") + "`\n\n")                    // | || [B.3] W_TL      ||
    }                                                                                                                // | || [B.3] END_TL    ||
    if speech != "" {                                                                                                // | || [B.3] CHK_SP    ||
        sClamped, _ := ClampUTF8HeadTail(ScrubTranscriptSecrets(speech, paths.DotEnvPath), 4096)                     // | || [B.3] CLM_SP    ||
        b.WriteString("### Spoken Response\n\n" + sClamped + "\n\n")                                                 // | || [B.3] W_SP      ||
    }                                                                                                                // | || [B.3] END_SP    ||
    b.WriteString("---\n\n")                                                                                         // | || [B.3] W_SEP     ||
    f, err := os.OpenFile(path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)                                          // | || [B.3] OPN_F     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_OF    ||
        return err                                                                                                   // | || [B.3] ERR_OF    ||
    }                                                                                                                // | || [B.3] END_OF    ||
    defer func() { _ = f.Close() }()                                                                                 // | || [B.3] DEF_CLS   ||
    _, err = f.WriteString(b.String())                                                                               // | || [B.3] WR_F      ||
    return err                                                                                                       // | || [B.3] RET_ALR   ||
}                                                                                                                    // | || [B.3] FN_ALRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Ensures Seanje always has clean, clickable Markdown transcripts instead of raw JSON.   : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Confines export parsing, SSE reassembly, secret scrubbing, and atomic   : || [B.4] ENGINE    ||
// ||   :   index rendering inside Rank 2E with zero external packages and deterministic in-RAM Block 4 verification.   : ||                 ||
// ||   : @body_contract archetype=operational|subsystems=3|zero_deps=true|cgo=false                                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cell-Level DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Const Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Test Bench Spec    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Bounds Calipers       : `VerifyTranscriptCalipers()` pins Rev 5, capture & file limits.      | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `TranscriptBoundsProbe()` & `PreflightTranscript()` test in RAM.     | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : `TranscriptTriadGate()` enforces +1 / 0 / -1 / NULL-HALT interlock.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   External Test Spec    : `tests/unit/era_test.go` (`go test -race`) & `@audit_contract`.      | || [A.4] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification Helper | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
// VerifyTranscriptCalipers returns true iff all immutable transcript bounds remain consistent.                      // | || [A.1] DOC_CAL   ||
func VerifyTranscriptCalipers() bool {                                                                               // | || [A.1] FN_CAL    ||
    return TranscriptInterfaceRev == 5 &&                                                                            // | || [A.1] REV_PIN   ||
        (TranscriptWordMinBits/2) == TranscriptTritMinLanes &&                                                       // | || [A.1] LAD_MIN   ||
        (TranscriptTritMaxLanes*2) == TranscriptWordMaxBits &&                                                       // | || [A.1] LAD_MAX   ||
        TranscriptFallbackMinCap > 0 &&                                                                              // | || [A.1] ENV_NZ    ||
        TranscriptFallbackMinCap <= TranscriptIdealCap &&                                                            // | || [A.1] ENV_MID   ||
        TranscriptIdealCap <= TranscriptMaxCap &&                                                                    // | || [A.1] ENV_HI    ||
        MaxLiveCaptureBytes >= 16384 &&                                                                              // | || [A.1] CAP_PIN   ||
        MaxLiveStreamFileBytes >= 65536                                                                            // ==| || [A.1] FIL_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive In-Memory Transcript Self-Audit | Z=0 RUNTIME PROBE ]-----------------------+ || [A.2] AUDIT     ||
// TranscriptBoundsProbe checks caller capacity lies inside [MinCap ..= MaxCap].                                     // | || [A.2] DOC_BP    ||
func TranscriptBoundsProbe(capVal uint32) EraStatus {                                                                // | || [A.2] BOUNDS    ||
    if capVal < TranscriptFallbackMinCap || capVal > TranscriptMaxCap {                                              // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
                                                                                                                     // | || [A.2] SP_1      ||
// PreflightTranscript verifies thought splitting, secret redaction & Markdown export purely in RAM.                 // | || [A.2] DOC_SA    ||
func PreflightTranscript() error {                                                                                   // | || [A.2] SELF      ||
    if !VerifyTranscriptCalipers() {                                                                                 // | || [A.2] CAL_CHK   ||
        return errors.New("transcript preflight failed: static caliper bounds drifted")                              // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    th, sp := SplitThoughtAndSpeech("<thought>Check reel.</thought>Clean Block 5 reply.")                            // | || [A.2] TST_SPL   ||
    if len(th) != 1 || th[0] != "Check reel." || sp != "Clean Block 5 reply." {                                      // | || [A.2] CHK_SPL   ||
        return errors.New("transcript preflight failed: thought splitter drifted")                                   // | || [A.2] ERR_SPL   ||
    }                                                                                                                // | || [A.2] END_SPL   ||
    sc := ScrubTranscriptSecrets("key=AQ.Ab8RN6SecretToken123456", "")                                               // | || [A.2] TST_SCR   ||
    if strings.Contains(sc, "SecretToken") {                                                                         // | || [A.2] CHK_SCR   ||
        return errors.New("transcript preflight failed: secret scrubber leaked AQ token")                            // | || [A.2] ERR_SCR   ||
    }                                                                                                                // | || [A.2] END_SCR   ||
    sample := `{"info":{"id":"ses_test123","outcome":"succeeded",` +                                                 // | || [A.2] SMP_1A    ||
        `"time":{"created":1797725402651}},"messages":[{"type":"user","text":"Check host."},` +                      // | || [A.2] SMP_2A    ||
        `{"type":"assistant","agent":"silas","model":{"id":"silas-gemma",` +                                         // | || [A.2] SMP_3A    ||
        `"providerID":"omni-era"},"content":[{"type":"text",` +                                                      // | || [A.2] SMP_3B    ||
        `"text":"<thought>Plan.</thought>Host is green."}]}]}`                                                       // | || [A.2] SMP_4A    ||
    meta, md, err := RenderOpenCodeExportMarkdown([]byte(sample), "")                                                // | || [A.2] DO_RND    ||
    badMD := err != nil || meta.TurnsCount != 1 || strings.Contains(md, "<thought>")                                 // | || [A.2] CHK_RND1  ||
    if badMD || !strings.Contains(md, "Host") {                                                                      // | || [A.2] CHK_RND2  ||
        return errors.New("transcript preflight failed: markdown export check drifted")                              // | || [A.2] ERR_RND   ||
    }                                                                                                                // | || [A.2] END_RND   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// TranscriptTriadGate gates transcript sync behind PreflightTranscript cleanly.                                     // | || [A.3] DOC_TG    ||
func TranscriptTriadGate(te *TranscriptEngine) EraStatus {                                                           // | || [A.3] TRIAD_FN  ||
    if PreflightTranscript() != nil {                                                                                // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if te == nil {                                                                                                   // | || [A.3] CHK_NIL   ||
        return StatusRollback                                                                                        // | || [A.3] RBK_NIL   ||
    }                                                                                                                // | || [A.3] END_NIL   ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on clean export or Await (0) if opencode CLI is absent.      : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Malformed JSON exports return explicit errors without corrupting INDEX.md.        : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : Scrubber or splitter failure inside PreflightTranscript locks closed with Halt.   : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Bench & Audit Contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | Validate external tests cleanly under `tests/unit/era_test.go` via `go test -count=1 -race ./tests/...`:        | || [A.4] TEST_CMD  ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Guarantees no secret leaks or broken tags ever land inside readable transcripts.       : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Exercises thought stripping, AQ/AIza/sk redaction, and SSE parsing.     : || [A.4] ENGINE    ||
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
// || | - [C.1] [EXEC] Exec Procedures & Entry   : `ExecuteTranscriptSync()` gating Markdown export behind TriadGate.   | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status        : `IsTranscriptReady()`, `TranscriptStatusLabel()` ("READY"/"UNAVAIL"). | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch Positions   : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & batons.    | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal & WHY      : `TranscriptModuleID` + Dual-Audience WHY + `@closing_contract`.      | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key (Triadic)        : Derived `@scripture_third_key` (`open:WEB`) in SANCTUARY.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Audit-Gated Transcript Export Entry | Z=0 EXEC ]------------------------------------------------+ || [C.1] EXEC      ||
// ExecuteTranscriptSync gates OpenCode Markdown synchronization behind Block 4 TranscriptTriadGate.                 // | || [C.1] DOC_EX    ||
func ExecuteTranscriptSync(te *TranscriptEngine, includeAll bool) (TranscriptSyncReport, error) {                    // | || [C.1] FN_EX     ||
    if TranscriptTriadGate(te) != StatusProceed {                                                                    // | || [C.1] EX_GATE   ||
        return TranscriptSyncReport{}, ErrTranscriptBlocked                                                          // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return te.SyncOpenCodeTranscripts(includeAll)                                                                    // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsTranscriptReady returns true when PreflightTranscript() passes cleanly.                                         // | || [C.2] DOC_RDY   ||
func IsTranscriptReady() bool {                                                                                      // | || [C.2] FN_RDY    ||
    return PreflightTranscript() == nil                                                                              // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] FN_RDYE   ||
                                                                                                                     // | || [C.2] SP_1      ||
// TranscriptStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                       // | || [C.2] DOC_STS   ||
func TranscriptStatusLabel() string {                                                                                // | || [C.2] FN_STS    ||
    if IsTranscriptReady() {                                                                                         // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Sessions exported cleanly into INDEX.md, LATEST_SESSION.md & sessions/*.md )        | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( OpenCode CLI not present; live router Markdown stream remains ready )               | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Malformed JSON or disk error caught without corrupting existing transcripts )       | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Secret scrubber or parser failure inside PreflightTranscript locks closed )         | || [C.3] POS_4     ||
// || | - batons   : era/proxy.go | era/memory_mcp.go | era/cli.go | tests/unit/era_test.go                             | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// TranscriptModuleID publishes the dot-separated module identity matching Block 1 @id.                              // | || [C.4] DOC_ID    ||
const TranscriptModuleID string = "omnicode.open_source_era.era.transcript"                                          // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Keeps every Silas conversation written plainly in readable Markdown notebooks.         : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Exposes TranscriptEngine, ExecuteTranscriptSync, AppendLiveRouterTurn.   : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Nehemiah 12:45 (open:WEB) [C52.36[-00--]]                                                : || [C.5] THIRD_REF ||
// ||   :   "They kept the charge of their God, and the charge of the purification, and [so did] the singers and the    : || [C.5] THIRD_TXT ||
// ||   :   porters, according to the commandment of David, and of Solomon his son."                                    : ||                 ||
// ||   :   Triadic origin: [C80.229[++000]] + [C22.38[-00-+]] -> [C52.36[-00--]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
