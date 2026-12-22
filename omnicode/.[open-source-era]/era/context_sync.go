// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | OPEN-SOURCE-ERA FILESYSTEM-AS-CONTEXT SYNC (Option A 143+1 LF = 144 B Go) | [Z:+1] HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | RANK 2F FILESYSTEM-AS-CONTEXT OFFLOADER & LIVING CONTEXT SYNC LEDGER (0-DEP GO) ]===========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          omnicode/.[open-source-era]/era/context_sync.go                                                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.open_source_era.era.context_sync                                                        | ||                 ||
// || | @group         omnicode.open_source_era                                                                         | ||                 ||
// || | @layer         Workspace Bridge Rank 2F - Filesystem-as-Context Offloader & Living Context Sync Ledger          | ||                 ||
// || | @archetype     operational | context_sync_engine                                                                | ||                 ||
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
// || | @role          Offload Stale Tool Blobs to Disk, Track Disk Truth & Inject Compact Living Context Sync Anchors  | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | content-addressed NVMe-safe disk offload     | ||                 ||
// || | @scale         O(M) single-pass message offload + O(F) stat check over <=12 working files + <=1800 B anchor     | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge lang:go pkg:era rank:2f fs_context:offload context_sync:ledger                     | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: era/cognition.go + era/memory.go | out: memory/offload/, ACTIVE_CONTEXT_SYNC.md & proxy      | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 active code; 80 banner).  | ||                 ||
// || |                2. Newest PreserveRecentMsgs (8) remain 100% verbatim; older >700 B tool blobs offload to disk.  | ||                 ||
// || |                3. Living anchor stays <=1800 B and idempotent so 256K online & 16K/32K local sessions stay sync.| ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 39:7                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "And he put them on the shoulders of the ephod, that they should be stones for a memorial to the children   : ||                 ||
// ||   :   of Israel; as the LORD commanded Moses." [C10.241[++++0]]                                                   : ||                 ||
// ||   : @scripture_web 1 Kings 14:19                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "The rest of the acts of Jeroboam, how he warred, and how he reigned, behold, they are written in the book  : ||                 ||
// ||   :   of the chronicles of the kings of Israel." [C38.4[---00]]                                                   : ||                 ||
// ||   :   Coordinates: [C10.241[++++0]] (Exodus 39:7) | [C38.4[---00]] (1 Kings 14:19) dual-witness anchor            : ||                 ||
// ||   : @principle     Carry compact memorial stones on active shoulders while storing full chronicles safely on disk.: ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d380126a3ed0089f2566b9b1:07e34cc44afa7463555649cb2dadf2d146e3d3e8d09352ae      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Moves bulky old command logs out of Gemma's active chat window onto disk while       : || [M.8] HUMAN     ||
// ||   :     keeping a crisp live summary ledger so long multi-hour sessions never lose understanding or cut answers.  : ||                 ||
// ||   :   For Systems Programmers & Architects: Provides content-addressed SHA-256 tool-output offloading, real-stat  : || [M.8] ENGINE    ||
// ||   :     working-set file ledgers, compaction sync hooks, and idempotent <=1800 B living system-anchor injection.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Context Sync Imports & Ontology   | [Z:+1] THRES   || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Docs | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Types | O.7 Model |O.8 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Anchor & Dual-Audience GoDoc | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] PKG_DOC   ||
// ||   + - [ DOC: Rank-2F Filesystem-as-Context Offloader & Living Sync Engine Inside Package era ] - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Keeps Gemma 4 synchronized with disk truth without drowning its 256K online or 16K local window.    : ||                 ||
// ||   : Systems : Zero-dep Go stdlib using WriteFileIfChanged, CognitionEngine.Status, and ScrubTranscriptSecrets.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
package era                                                                                                          // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "crypto/sha256"                                                                                                  // | || [O.2] STD_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.2] STD_HEX   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "sort"                                                                                                           // | || [O.2] STD_SORT  ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Revision & Width Ladder Pins | Z=0 PINS ]----------------------------------------------------+ || [REQ] O.3 PINS  ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    ContextSyncInterfaceRev uint32 = 5                                                                             // ==| || [PIN] REV=5     ||
    ContextSyncWordMinBits  uint32 = 16                                                                              // | || [PIN] W_MIN=16  ||
    ContextSyncWordMaxBits  uint32 = 64                                                                              // | || [PIN] W_MAX=64  ||
    ContextSyncTritMinLanes uint32 = 8                                                                               // | || [O.3] T_MIN=8   ||
    ContextSyncTritMaxLanes uint32 = 32                                                                              // | || [O.3] T_MAX=32  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope & Filesystem-Context Ring Caps | Z=0 ENVELOPE ]------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_OPEN  ||
    ContextSyncFallbackMinCap uint32 = 16                                                                            // | || [PIN] MIN_CAP   ||
    ContextSyncIdealCap       uint32 = 64                                                                            // | || [DFLT] IDEAL=64 ||
    ContextSyncMaxCap         uint32 = 256                                                                           // | || [PIN] MAX_CAP   ||
    ContextSyncBufferCap      uint32 = ContextSyncIdealCap                                                           // | || [DFLT] BUF_CAP  ||
    MaxContextCheckpoints     int    = 8                                                                             // | || [PIN] CKPT=8    ||
    MaxTrackedWorkingFiles    int    = 12                                                                            // | || [PIN] WFIL=12   ||
    MaxCheckpointLen          int    = 280                                                                           // | || [PIN] CKLN=280  ||
    MaxHeadlineLen            int    = 180                                                                           // | || [PIN] HDLN=180  ||
    MaxFileLineScanBytes      int64  = 512 * 1024                                                                    // | || [PIN] LSCN=512K ||
    contextOffloadPrefix      string = "[OMNI-ERA FS-CONTEXT OFFLOAD"                                                // | || [PIN] OFF_PFX   ||
    contextAnchorOpen         string = "[LIVING FILESYSTEM CONTEXT SYNC]"                                            // | || [PIN] ANC_OPEN  ||
    contextAnchorClose        string = "[/LIVING FILESYSTEM CONTEXT SYNC]"                                           // | || [PIN] ANC_CLS   ||
)                                                                                                                    // | || [O.4] ENV_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Host Runtime Architecture & Elastic Tier Latches | Z=0 HOST ]------------------------------------------+ || [O.5] HOST      ||
const ContextSyncElasticTier uint8 = 1                                                                               // | || [DFLT] TIER=1   ||
const ContextSyncHostOS string = runtime.GOOS                                                                        // | || [HOST] OS       ||
const ContextSyncHostArch string = runtime.GOARCH                                                                    // | || [HOST] ARCH     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: Filesystem-Context Sync Ledger & Offload Telemetry Contracts | Z=0 ONTOLOGY ]--------------------------+ || [O.6] ONTOLOGY  ||
// ErrContextSyncBlocked signals the Rank-2F Block 4 preflight tripwire rejected execution.                          // | || [O.6] DOC_ERR   ||
var ErrContextSyncBlocked = errors.New("context sync engine blocked by Block 4 preflight gate")                      // | || [O.6] ERR_BLK   ||
                                                                                                                     // | || [O.6] SP_0      ||
// WorkingFileRef captures live os.Stat disk truth for one file in the active working set.                           // | || [O.6] DOC_WFR   ||
type WorkingFileRef struct {                                                                                         // | || [O.6] TYPE_WFR  ||
    Path   string `json:"path"`                                                                                      // | || [O.6] WFR_PTH   ||
    Exists bool   `json:"exists"`                                                                                    // | || [O.6] WFR_EX    ||
    Bytes  int64  `json:"bytes"`                                                                                     // | || [O.6] WFR_BYT   ||
    Lines  int    `json:"lines"`                                                                                     // | || [O.6] WFR_LNS   ||
    ModUTC string `json:"mod_utc,omitempty"`                                                                         // | || [O.6] WFR_MOD   ||
}                                                                                                                    // | || [O.6] WFR_END   ||
                                                                                                                     // | || [O.6] SP_1      ||
// OffloadStats reports disk storage telemetry for offloaded stale tool outputs.                                     // | || [O.6] DOC_OFS   ||
type OffloadStats struct {                                                                                           // | || [O.6] TYPE_OFS  ||
    OffloadDir string `json:"offload_dir"`                                                                           // | || [O.6] OFS_DIR   ||
    FilesCount int    `json:"files_count"`                                                                           // | || [O.6] OFS_CNT   ||
    TotalBytes int64  `json:"total_bytes"`                                                                           // | || [O.6] OFS_BYT   ||
}                                                                                                                    // | || [O.6] OFS_END   ||
                                                                                                                     // | || [O.6] SP_2      ||
// ContextSyncState persists the rolling filesystem-as-context baton across long sessions.                           // | || [O.6] DOC_CSS   ||
type ContextSyncState struct {                                                                                       // | || [O.6] TYPE_CSS  ||
    UpdatedUTC       string           `json:"updated_utc"`                                                           // | || [O.6] CSS_UTC   ||
    OperatorID       string           `json:"operator_id"`                                                           // | || [O.6] CSS_OP    ||
    ActiveScene      string           `json:"active_scene"`                                                          // | || [O.6] CSS_SCN   ||
    SceneRail        string           `json:"scene_rail"`                                                            // | || [O.6] CSS_RL    ||
    DoubleRail       string           `json:"double_rail,omitempty"`                                                 // | || [O.6] CSS_DRL   ||
    PrevThoughtPos   string           `json:"prev_thought_pos,omitempty"`                                            // | || [O.6] CSS_TN2   ||
    LastThoughtPos   string           `json:"last_thought_pos,omitempty"`                                            // | || [O.6] CSS_TN1   ||
    AcousticSignal   string           `json:"acoustic_signal,omitempty"`                                             // | || [O.6] CSS_SIG   ||
    Invariants       []string         `json:"invariants,omitempty"`                                                  // | || [O.6] CSS_INV   ||
    OperatorAsides   []string         `json:"operator_asides,omitempty"`                                             // | || [O.6] CSS_ASD   ||
    ActiveBatons     []string         `json:"active_batons,omitempty"`                                               // | || [O.6] CSS_BAT   ||
    LastBlockEval    string           `json:"last_block_eval,omitempty"`                                             // | || [O.6] CSS_BLK   ||
    NextFrontier     string           `json:"next_frontier,omitempty"`                                               // | || [O.6] CSS_FRT   ||
    T4State          string           `json:"t4_state"`                                                              // | || [O.6] CSS_T4    ||
    Checkpoints      []string         `json:"checkpoints,omitempty"`                                                 // | || [O.6] CSS_CKP   ||
    WorkingFiles     []WorkingFileRef `json:"working_files,omitempty"`                                               // | || [O.6] CSS_WFL   ||
    CompactionsCount int              `json:"compactions_count"`                                                     // | || [O.6] CSS_CMP   ||
    LastShardID      string           `json:"last_shard_id,omitempty"`                                               // | || [O.6] CSS_SHD   ||
    Offload          OffloadStats     `json:"offload"`                                                               // | || [O.6] CSS_OFF   ||
    LedgerPath       string           `json:"ledger_path,omitempty"`                                                 // | || [O.6] CSS_LGR   ||
    AgentsMirrorPath string           `json:"agents_mirror_path,omitempty"`                                          // | || [O.6] CSS_MIR   ||
}                                                                                                                    // | || [O.6] CSS_END   ||
                                                                                                                     // | || [O.6] SP_2B     ||
// ContextSyncInput carries full CPI-SI posture, invariants <>, and Operator asides () into Sync.                    // | || [O.6] DOC_CSI   ||
type ContextSyncInput struct {                                                                                       // | || [O.6] TYPE_CSI  ||
    Action         string   `json:"action"`                                                                          // | || [O.6] CSI_ACT   ||
    Summary        string   `json:"summary"`                                                                         // | || [O.6] CSI_SUM   ||
    NextFrontier   string   `json:"next_frontier"`                                                                   // | || [O.6] CSI_FRT   ||
    T4State        string   `json:"t4_state"`                                                                        // | || [O.6] CSI_T4    ||
    DoubleRail     string   `json:"double_rail"`                                                                     // | || [O.6] CSI_DRL   ||
    ThoughtPos     string   `json:"thought_pos"`                                                                     // | || [O.6] CSI_POS   ||
    AcousticSignal string   `json:"acoustic_signal"`                                                                 // | || [O.6] CSI_SIG   ||
    Invariant      string   `json:"invariant"`                                                                       // | || [O.6] CSI_INV   ||
    OperatorAside  string   `json:"operator_aside"`                                                                  // | || [O.6] CSI_ASD   ||
    ActiveFiles    []string `json:"active_files"`                                                                    // | || [O.6] CSI_FIL   ||
}                                                                                                                    // | || [O.6] CSI_END   ||
                                                                                                                     // | || [O.6] SP_3      ||
// ContextSyncEngine binds WorkspacePaths and MemoryStore to maintain ACTIVE_CONTEXT_SYNC.md.                        // | || [O.6] DOC_CSE   ||
type ContextSyncEngine struct {                                                                                      // | || [O.6] TYPE_CSE  ||
    Paths WorkspacePaths                                                                                             // | || [O.6] CSE_PTH   ||
    Store *MemoryStore                                                                                               // | || [O.6] CSE_ST    ||
}                                                                                                                    // | || [O.6] CSE_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Keeps long sessions sharp on a 256K or 16K window by letting the disk hold old logs.   : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Separates rolling checkpoints, disk stat ledgers, and SHA-256 offloads. : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|cgo=false|python=false|egress=false|read_only=false               : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ chambers=O.1..O.8|omit=none                                                                  : || [O.8] POSTURE2  ||
// ||   : Static Intake Hemisphere settled (O.1..O.8 ordered); yielding cleanly across OPENING --> BODY.                : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Offloader, Sync Ledger & Anchor Injector  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Tool Offload | [B.2] Sync Ledger | [B.3] System Anchor | [B.4] WHY/Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Tool Offload : `OffloadStaleToolOutputs()`, `ComputeOffloadStats()`, headline extractor.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Sync Ledger  : `ContextSyncEngine.Sync()`, `RecordCompactionSync()`, Markdown renderer.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Anchor Sync  : `BuildCompactContextAnchor()` & idempotent `InjectLivingContextAnchor()`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Gate   : Filesystem-as-Context sync contract yielding cleanly across BODY --> AUDIT.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Continuous Stale Tool-Output Filesystem Offloader | Z=0 OFFLOAD ]-----------------------------+ || [B.1] OFFLOAD   ||
// ||   + - [ DOC: Content-Addressed SHA-256 Disk Offload Preserving Recent Turns Verbatim ] - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Moves old verbose tool dumps onto disk and leaves a crisp 220 B pointer card in chat history.       : ||                 ||
// ||   : Systems : Guards newest PreserveRecentMsgs untouched; deduplicates writes by SHA-256 prefix via atomic write. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// OffloadStaleToolOutputs saves aged >700 B tool outputs to disk and leaves compact receipts.                       // | || [B.1] DOC_OFF   ||
func OffloadStaleToolOutputs(                                                                                        // | || [B.1] FN_OFF    ||
    messages []any, memoryDir string, preserveRecent int,                                                            // | || [B.1] OFF_SIG   ||
) ([]any, int, int) {                                                                                                // | || [B.1] OFF_RET   ||
    if len(messages) == 0 {                                                                                          // | || [B.1] CHK_EMP   ||
        return messages, 0, 0                                                                                        // | || [B.1] RET_EMP   ||
    }                                                                                                                // | || [B.1] END_EMP   ||
    if preserveRecent <= 0 {                                                                                         // | || [B.1] DEF_PRV   ||
        preserveRecent = DefaultPreserveRecentMsgs                                                                   // | || [B.1] SET_PRV   ||
    }                                                                                                                // | || [B.1] END_PRV   ||
    cutoff := len(messages) - preserveRecent                                                                         // | || [B.1] MK_CUT    ||
    if cutoff <= 0 {                                                                                                 // | || [B.1] CHK_CUT   ||
        return messages, 0, 0                                                                                        // | || [B.1] RET_CUT   ||
    }                                                                                                                // | || [B.1] END_CUT   ||
    out := make([]any, len(messages))                                                                                // | || [B.1] MK_OUT    ||
    copy(out, messages)                                                                                              // | || [B.1] CPY_OUT   ||
    offCnt, savedBytes := 0, 0                                                                                       // | || [B.1] VAR_CNT   ||
    memDir := strings.TrimSpace(memoryDir)                                                                           // | || [B.1] TRM_MD    ||
    for i := 0; i < cutoff; i++ {                                                                                    // | || [B.1] LP_MSG    ||
        m, ok := out[i].(map[string]any)                                                                             // | || [B.1] GET_M     ||
        if !ok || msgRole(m) != "tool" {                                                                             // | || [B.1] CHK_TL    ||
            continue                                                                                                 // | || [B.1] SKP_TL    ||
        }                                                                                                            // | || [B.1] END_TL    ||
        txt, ok := m["content"].(string)                                                                             // | || [B.1] GET_TX    ||
        if !ok || len(txt) <= ToolOffloadThresholdBytes ||                                                           // | || [B.1] CHK_LN1   ||
            strings.HasPrefix(txt, contextOffloadPrefix) {                                                           // | || [B.1] CHK_LN2   ||
            continue                                                                                                 // | || [B.1] SKP_LN    ||
        }                                                                                                            // | || [B.1] END_LN    ||
        clean := ScrubTranscriptSecrets(txt, "")                                                                     // | || [B.1] SCR_TX    ||
        sum := sha256.Sum256([]byte(clean))                                                                          // | || [B.1] SHA_TX    ||
        sha12 := hex.EncodeToString(sum[:])[:12]                                                                     // | || [B.1] HEX_12    ||
        locLabel := "in-memory-offload:" + sha12                                                                     // | || [B.1] DEF_LOC   ||
        if memDir != "" {                                                                                            // | || [B.1] CHK_MD    ||
            offPath := filepath.Join(memDir, "offload", "tool_"+sha12+".txt")                                        // | || [B.1] MK_OFP    ||
            if _, wErr := WriteFileIfChanged(offPath, []byte(clean), 0o644); wErr == nil {                           // | || [B.1] WR_OFP    ||
                locLabel = offPath                                                                                   // | || [B.1] SET_LOC   ||
            }                                                                                                        // | || [B.1] END_WR    ||
        }                                                                                                            // | || [B.1] END_MD    ||
        head := extractToolReceiptHeadline(clean)                                                                    // | || [B.1] GET_HD    ||
        receipt := fmt.Sprintf(                                                                                      // | || [B.1] MK_REC    ||
            "%s | %d B -> %s]\nSummary: %s\n"+                                                                       // | || [B.1] RC_1      ||
                "(Full output preserved on disk; use read/grep on disk if exact lines are needed.)",                 // | || [B.1] RC_2      ||
            contextOffloadPrefix, len(txt), locLabel, head,                                                          // | || [B.1] RC_3      ||
        )                                                                                                            // | || [B.1] RC_END    ||
        if len(receipt) >= len(txt) {                                                                                // | || [B.1] CHK_SAV   ||
            continue                                                                                                 // | || [B.1] SKP_SAV   ||
        }                                                                                                            // | || [B.1] END_SAV   ||
        cp := shallowCopyMap(m)                                                                                      // | || [B.1] CPY_M     ||
        cp["content"] = receipt                                                                                      // | || [B.1] SET_RC    ||
        out[i] = cp                                                                                                  // | || [B.1] STO_CP    ||
        offCnt++                                                                                                     // | || [B.1] INC_OC    ||
        savedBytes += len(txt) - len(receipt)                                                                        // | || [B.1] ADD_SB    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return out, offCnt, savedBytes                                                                                   // | || [B.1] RET_OFF   ||
}                                                                                                                    // | || [B.1] FN_OFFE   ||
                                                                                                                     // | || [B.1] SP_1      ||
func extractToolReceiptHeadline(clean string) string {                                                               // | || [B.1] FN_HD     ||
    var first, last, signal string                                                                                   // | || [B.1] VAR_HL    ||
    for _, raw := range strings.Split(clean, "\n") {                                                                 // | || [B.1] LP_LN     ||
        t := strings.TrimSpace(raw)                                                                                  // | || [B.1] TRM_LN    ||
        if t == "" {                                                                                                 // | || [B.1] SKP_EM    ||
            continue                                                                                                 // | || [B.1] CNT_EM    ||
        }                                                                                                            // | || [B.1] END_EM    ||
        if first == "" {                                                                                             // | || [B.1] SET_FR    ||
            first = t                                                                                                // | || [B.1] DO_FR     ||
        }                                                                                                            // | || [B.1] END_FR    ||
        last = t                                                                                                     // | || [B.1] SET_LS    ||
        up := strings.ToUpper(t)                                                                                     // | || [B.1] UP_LN     ||
        hasSig := strings.Contains(up, "VERDICT") || strings.Contains(up, "T4_RAIL") ||                              // | || [B.1] SIG_1     ||
            strings.Contains(up, "PREFLIGHT") || strings.Contains(up, "[PASS]") ||                                   // | || [B.1] SIG_2     ||
            strings.Contains(up, "FAIL") || strings.Contains(up, "ERROR")                                            // | || [B.1] SIG_3     ||
        if hasSig {                                                                                                  // | || [B.1] HIT_SIG   ||
            signal = t                                                                                               // | || [B.1] SET_SIG   ||
        }                                                                                                            // | || [B.1] END_SIG   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    pick := signal                                                                                                   // | || [B.1] DEF_PK    ||
    if pick == "" {                                                                                                  // | || [B.1] CHK_PK    ||
        if first != "" && last != "" && last != first {                                                              // | || [B.1] CMB_FL    ||
            pick = first + " ... " + last                                                                            // | || [B.1] DO_CMB    ||
        } else {                                                                                                     // | || [B.1] EL_FL     ||
            pick = first                                                                                             // | || [B.1] USE_FR    ||
        }                                                                                                            // | || [B.1] END_FL    ||
    }                                                                                                                // | || [B.1] END_PK    ||
    pick = strings.Join(strings.Fields(pick), " ")                                                                   // | || [B.1] FLD_PK    ||
    if len(pick) > MaxHeadlineLen {                                                                                  // | || [B.1] CAP_PK    ||
        pick = pick[:MaxHeadlineLen-3] + "..."                                                                       // | || [B.1] CUT_PK    ||
    }                                                                                                                // | || [B.1] END_CAP   ||
    if pick == "" {                                                                                                  // | || [B.1] DEF_EM    ||
        return "(offloaded tool output)"                                                                             // | || [B.1] RET_DEF   ||
    }                                                                                                                // | || [B.1] END_DEM   ||
    return pick                                                                                                      // | || [B.1] RET_HD    ||
}                                                                                                                    // | || [B.1] FN_HDE    ||
                                                                                                                     // | || [B.1] SP_2      ||
// ComputeOffloadStats counts content-addressed offloaded tool files under memory/offload/.                          // | || [B.1] DOC_OST   ||
func ComputeOffloadStats(memoryDir string) OffloadStats {                                                            // | || [B.1] FN_OST    ||
    if strings.TrimSpace(memoryDir) == "" {                                                                          // | || [B.1] CHK_MD    ||
        return OffloadStats{}                                                                                        // | || [B.1] RET_EM    ||
    }                                                                                                                // | || [B.1] END_MD    ||
    offDir := filepath.Join(memoryDir, "offload")                                                                    // | || [B.1] MK_OD     ||
    st := OffloadStats{OffloadDir: offDir}                                                                           // | || [B.1] INIT_ST   ||
    ents, err := os.ReadDir(offDir)                                                                                  // | || [B.1] RD_OD     ||
    if err != nil {                                                                                                  // | || [B.1] CHK_RD    ||
        return st                                                                                                    // | || [B.1] RET_ST0   ||
    }                                                                                                                // | || [B.1] END_RD    ||
    for _, ent := range ents {                                                                                       // | || [B.1] LP_ENT    ||
        if ent.IsDir() || !strings.HasPrefix(ent.Name(), "tool_") {                                                  // | || [B.1] CHK_NM    ||
            continue                                                                                                 // | || [B.1] SKP_NM    ||
        }                                                                                                            // | || [B.1] END_NM    ||
        if info, iErr := ent.Info(); iErr == nil {                                                                   // | || [B.1] GET_INF   ||
            st.FilesCount++                                                                                          // | || [B.1] INC_FC    ||
            st.TotalBytes += info.Size()                                                                             // | || [B.1] ADD_TB    ||
        }                                                                                                            // | || [B.1] END_INF   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return st                                                                                                        // | || [B.1] RET_OST   ||
}                                                                                                                    // | || [B.1] FN_OSTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Rolling Context Sync State, Disk Stat Ledger & Markdown Renderer | Z=0 SYNC ]---------------+ || [B.2] SYNC      ||
// ||   + - [ DOC: Living ACTIVE_CONTEXT_SYNC.md Synchronized With Scene-Reel, Disk Files & SQLite ] - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Keeps a clear human-readable baton sheet on disk showing active scenes, key files, and checkpoints. : ||                 ||
// ||   : Systems : Merges CognitionEngine.Status, os.Stat working files, and ring checkpoints without write churn.     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// NewContextSyncEngine constructs a ContextSyncEngine rooted at paths and store.                                    // | || [B.2] DOC_NCS   ||
func NewContextSyncEngine(paths WorkspacePaths, store *MemoryStore) *ContextSyncEngine {                             // | || [B.2] FN_NCS    ||
    if strings.TrimSpace(paths.MemoryDir) == "" && strings.TrimSpace(paths.EraDir) != "" {                           // | || [B.2] CHK_MD    ||
        paths.MemoryDir = filepath.Join(paths.EraDir, "memory")                                                      // | || [B.2] SET_MD    ||
    }                                                                                                                // | || [B.2] END_MD    ||
    if store == nil && strings.TrimSpace(paths.MemoryDir) != "" {                                                    // | || [B.2] CHK_ST    ||
        store = LoadMemoryStore(paths.MemoryDir)                                                                     // | || [B.2] LD_ST     ||
    }                                                                                                                // | || [B.2] END_ST    ||
    return &ContextSyncEngine{Paths: paths, Store: store}                                                            // | || [B.2] RET_NCS   ||
}                                                                                                                    // | || [B.2] FN_NCSE   ||
                                                                                                                     // | || [B.2] SP_1      ||
// Sync refreshes Scene-Reel, working-set file truth, offload telemetry, and ACTIVE_CONTEXT_SYNC.md.                 // | || [B.2] DOC_SYN   ||
func (e *ContextSyncEngine) Sync(                                                                                    // | || [B.2] FN_SYN    ||
    action, summary, nextFrontier, t4State string, activeFiles []string,                                             // | || [B.2] SYN_SIG   ||
) (ContextSyncState, error) {                                                                                        // | || [B.2] SYN_RET   ||
    return e.SyncPosture(ContextSyncInput{                                                                           // | || [B.2] CALL_SP   ||
        Action: action, Summary: summary, NextFrontier: nextFrontier,                                                // | || [B.2] SP_1      ||
        T4State: t4State, ActiveFiles: activeFiles,                                                                  // | || [B.2] SP_2      ||
    })                                                                                                               // | || [B.2] END_CSP   ||
}                                                                                                                    // | || [B.2] FN_SYNE   ||
                                                                                                                     // | || [B.2] SP_1B     ||
// SyncPosture updates ACTIVE_CONTEXT_SYNC.md with CPI-/SI DoubleRail, T_{n-2}->T_{n-1}, <> & ().                    // | || [B.2] DOC_SP    ||
func (e *ContextSyncEngine) SyncPosture(in ContextSyncInput) (ContextSyncState, error) {                             // | || [B.2] FN_SP     ||
    if e == nil || strings.TrimSpace(e.Paths.MemoryDir) == "" {                                                      // | || [B.2] CHK_NIL   ||
        return ContextSyncState{T4State: "0:AWAIT"}, nil                                                             // | || [B.2] RET_NIL   ||
    }                                                                                                                // | || [B.2] END_NIL   ||
    act := strings.ToLower(strings.TrimSpace(in.Action))                                                             // | || [B.2] NRM_ACT   ||
    if act == "" {                                                                                                   // | || [B.2] DEF_ACT   ||
        act = "status"                                                                                               // | || [B.2] SET_ACT   ||
    }                                                                                                                // | || [B.2] END_ACT   ||
    st := loadContextSyncState(e.Paths.MemoryDir)                                                                    // | || [B.2] LD_ST     ||
    st.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)                                                            // | || [B.2] SET_UTC   ||
    op, _ := ReadActiveOperatorSummary(e.Paths.AgentsDir)                                                            // | || [B.2] RD_OP     ||
    st.OperatorID = op.OperatorID                                                                                    // | || [B.2] SET_OP    ||
    ce := NewCognitionEngine(e.Store, e.Paths.RepoRoot, e.Paths.AgentsDir)                                           // | || [B.2] MK_CE     ||
    cog := ce.Status()                                                                                               // | || [B.2] GET_COG   ||
    if strings.TrimSpace(cog.CurrentScene) != "" {                                                                   // | || [B.2] CHK_CS    ||
        st.ActiveScene = cog.CurrentScene                                                                            // | || [B.2] SET_CS    ||
    }                                                                                                                // | || [B.2] END_CS    ||
    if strings.TrimSpace(cog.T4State) != "" {                                                                        // | || [B.2] CHK_CR    ||
        st.SceneRail = cog.T4State                                                                                   // | || [B.2] SET_CR    ||
    }                                                                                                                // | || [B.2] END_CR    ||
    st.ActiveBatons = formatActiveBatonLabels(cog.Batons)                                                            // | || [B.2] SET_BT    ||
    st.LastBlockEval = fmt.Sprintf(                                                                                  // | || [B.2] SET_LBE   ||
        "%d thoughts | %d/%d rungs sealed | %d active batons",                                                       // | || [B.2] LBE_FMT   ||
        cog.BlockThoughts, cog.SealedRungs, cog.RungsCount, cog.ActiveBatons,                                        // | || [B.2] LBE_ARG   ||
    )                                                                                                                // | || [B.2] END_LBE   ||
    hasUpdate := applyPostureInput(&st, in)                                                                          // | || [B.2] APP_POS   ||
    st.WorkingFiles = mergeAndStatWorkingFiles(e.Paths.RepoRoot, st.WorkingFiles, in.ActiveFiles)                    // | || [B.2] MRG_WF    ||
    st.Offload = ComputeOffloadStats(e.Paths.MemoryDir)                                                              // | || [B.2] GET_OFS   ||
    ledgerPath := filepath.Join(e.Paths.MemoryDir, "ACTIVE_CONTEXT_SYNC.md")                                         // | || [B.2] P_LGR     ||
    st.LedgerPath = ledgerPath                                                                                       // | || [B.2] SET_LGR   ||
    if strings.TrimSpace(e.Paths.AgentsDir) != "" {                                                                  // | || [B.2] CHK_AG    ||
        st.AgentsMirrorPath = filepath.Join(                                                                         // | || [B.2] P_MIR1    ||
            e.Paths.AgentsDir, "scratchpads", "active", "era_active_context_sync.md",                                // | || [B.2] P_MIR2    ||
        )                                                                                                            // | || [B.2] P_MIRE    ||
    }                                                                                                                // | || [B.2] END_AG    ||
    shouldWrite := act != "offload_stats"                                                                            // | || [B.2] CHK_WR    ||
    if act == "status" {                                                                                             // | || [B.2] ST_EX     ||
        if _, err := os.Stat(ledgerPath); err == nil && !hasUpdate && len(in.ActiveFiles) == 0 {                     // | || [B.2] ST_CHK1   ||
            shouldWrite = false                                                                                      // | || [B.2] NO_WR     ||
        }                                                                                                            // | || [B.2] END_SC    ||
    }                                                                                                                // | || [B.2] END_STE   ||
    if shouldWrite {                                                                                                 // | || [B.2] DO_WR     ||
        if err := persistContextSyncArtifacts(e.Paths.MemoryDir, st); err != nil {                                   // | || [B.2] SAV_ART   ||
            return st, err                                                                                           // | || [B.2] ERR_ART   ||
        }                                                                                                            // | || [B.2] END_ART   ||
        if e.Store != nil {                                                                                          // | || [B.2] CHK_UPS   ||
            cardSum := buildPinnedSyncSummary(st)                                                                    // | || [B.2] MK_CSUM   ||
            _, _ = e.Store.UpsertEntry(MemoryEntry{                                                                  // | || [B.2] DO_UPS    ||
                Key: "active-context-sync", Kind: "progress",                                                        // | || [B.2] UP_1      ||
                Topic:   "Active Filesystem-Context Sync Ledger",                                                    // | || [B.2] UP_2      ||
                Summary: cardSum, Tags: []string{"context-sync", "fs-context", "living-baton"},                      // | || [B.2] UP_3      ||
                FileRefs: []string{ledgerPath}, Source: "context-sync",                                              // | || [B.2] UP_4      ||
                T4State: st.T4State, Pinned: true,                                                                   // | || [B.2] UP_5      ||
            })                                                                                                       // | || [B.2] END_UPS   ||
        }                                                                                                            // | || [B.2] END_CU    ||
    }                                                                                                                // | || [B.2] END_WR    ||
    return st, nil                                                                                                   // | || [B.2] RET_SYN   ||
}                                                                                                                    // | || [B.2] FN_SPE    ||
                                                                                                                     // | || [B.2] SP_1C     ||
func formatActiveBatonLabels(in []InterlockBaton) []string {                                                         // | || [B.2] FN_FAB    ||
    var batons []string                                                                                              // | || [B.2] VAR_BT    ||
    for _, b := range in {                                                                                           // | || [B.2] LP_BT     ||
        if strings.HasPrefix(b.State, "+1") || strings.HasPrefix(b.State, "0") {                                     // | || [B.2] CHK_BST   ||
            batons = append(batons, fmt.Sprintf(                                                                     // | || [B.2] APP_BT    ||
                "%s (%s:%d %s)", b.BatonID, b.LadderID, b.RungNo, b.State,                                           // | || [B.2] BT_FMT    ||
            ))                                                                                                       // | || [B.2] END_ABT   ||
        }                                                                                                            // | || [B.2] END_BST   ||
    }                                                                                                                // | || [B.2] END_LBT   ||
    sort.Strings(batons)                                                                                             // | || [B.2] SRT_BT    ||
    return batons                                                                                                    // | || [B.2] RET_BT    ||
}                                                                                                                    // | || [B.2] FN_FABE   ||
                                                                                                                     // | || [B.2] SP_1D     ||
func applyPostureInput(st *ContextSyncState, in ContextSyncInput) bool {                                             // | || [B.2] FN_API    ||
    changed := false                                                                                                 // | || [B.2] VAR_CH    ||
    if sClean := cleanCheckpointText(in.Summary); sClean != "" {                                                     // | || [B.2] CHK_SUM   ||
        st.Checkpoints = appendContextCheckpoint(st.Checkpoints, sClean)                                             // | || [B.2] APP_CKP   ||
        changed = true                                                                                               // | || [B.2] CHG_1     ||
    }                                                                                                                // | || [B.2] END_SUM   ||
    if nf := strings.TrimSpace(in.NextFrontier); nf != "" {                                                          // | || [B.2] CHK_NF    ||
        st.NextFrontier = cleanCheckpointText(nf)                                                                    // | || [B.2] SET_NF    ||
        changed = true                                                                                               // | || [B.2] CHG_2     ||
    }                                                                                                                // | || [B.2] END_NF    ||
    if dr := strings.ToUpper(strings.TrimSpace(in.DoubleRail)); dr != "" {                                           // | || [B.2] CHK_DR    ||
        st.DoubleRail = dr                                                                                           // | || [B.2] SET_DR    ||
        changed = true                                                                                               // | || [B.2] CHG_3     ||
    }                                                                                                                // | || [B.2] END_DR    ||
    if pos := cleanCheckpointText(in.ThoughtPos); pos != "" && pos != st.LastThoughtPos {                            // | || [B.2] CHK_POS   ||
        st.PrevThoughtPos = st.LastThoughtPos                                                                        // | || [B.2] SHF_TN2   ||
        st.LastThoughtPos = pos                                                                                      // | || [B.2] SHF_TN1   ||
        changed = true                                                                                               // | || [B.2] CHG_4     ||
    }                                                                                                                // | || [B.2] END_POS   ||
    if sig := strings.ToUpper(strings.TrimSpace(in.AcousticSignal)); sig != "" {                                     // | || [B.2] CHK_SIG   ||
        st.AcousticSignal = sig                                                                                      // | || [B.2] SET_SIG   ||
        changed = true                                                                                               // | || [B.2] CHG_5     ||
    }                                                                                                                // | || [B.2] END_SIG   ||
    if inv := cleanCheckpointText(in.Invariant); inv != "" {                                                         // | || [B.2] CHK_INV   ||
        st.Invariants = appendBoundedRing(st.Invariants, inv, 6)                                                     // | || [B.2] APP_INV   ||
        changed = true                                                                                               // | || [B.2] CHG_6     ||
    }                                                                                                                // | || [B.2] END_INV   ||
    if asd := cleanCheckpointText(in.OperatorAside); asd != "" {                                                     // | || [B.2] CHK_ASD   ||
        st.OperatorAsides = appendBoundedRing(st.OperatorAsides, asd, 6)                                             // | || [B.2] APP_ASD   ||
        changed = true                                                                                               // | || [B.2] CHG_7     ||
    }                                                                                                                // | || [B.2] END_ASD   ||
    if t4 := strings.TrimSpace(in.T4State); t4 != "" {                                                               // | || [B.2] CHK_T4    ||
        st.T4State = t4                                                                                              // | || [B.2] SET_T4    ||
        changed = true                                                                                               // | || [B.2] CHG_8     ||
    } else if st.T4State == "" {                                                                                     // | || [B.2] DEF_T4    ||
        st.T4State = "+1:PROCEED"                                                                                    // | || [B.2] SET_DT4   ||
    }                                                                                                                // | || [B.2] END_T4    ||
    return changed                                                                                                   // | || [B.2] RET_API   ||
}                                                                                                                    // | || [B.2] FN_APIE   ||
                                                                                                                     // | || [B.2] SP_2      ||
// RecordCompactionSync updates context_sync_state.json & ACTIVE_CONTEXT_SYNC.md on compaction.                      // | || [B.2] DOC_RCS   ||
func RecordCompactionSync(memoryDir, shardID, summary, tier string) {                                                // | || [B.2] FN_RCS    ||
    memDir := strings.TrimSpace(memoryDir)                                                                           // | || [B.2] TRM_MD    ||
    if memDir == "" {                                                                                                // | || [B.2] CHK_MD    ||
        return                                                                                                       // | || [B.2] RET_0     ||
    }                                                                                                                // | || [B.2] END_MD    ||
    st := loadContextSyncState(memDir)                                                                               // | || [B.2] LD_ST     ||
    st.UpdatedUTC = time.Now().UTC().Format(time.RFC3339)                                                            // | || [B.2] SET_UTC   ||
    st.CompactionsCount++                                                                                            // | || [B.2] INC_CMP   ||
    st.LastShardID = shardID                                                                                         // | || [B.2] SET_SHD   ||
    if st.T4State == "" {                                                                                            // | || [B.2] DEF_T4    ||
        st.T4State = "0:CATCH"                                                                                       // | || [B.2] SET_T4    ||
    }                                                                                                                // | || [B.2] END_T4    ||
    note := cleanCheckpointText(fmt.Sprintf("[Auto-Compact %s -> %s] %s", tier, shardID, summary))                   // | || [B.2] MK_NOT    ||
    if note != "" {                                                                                                  // | || [B.2] CHK_NOT   ||
        st.Checkpoints = appendContextCheckpoint(st.Checkpoints, note)                                               // | || [B.2] APP_NOT   ||
    }                                                                                                                // | || [B.2] END_NOT   ||
    st.Offload = ComputeOffloadStats(memDir)                                                                         // | || [B.2] GET_OFS   ||
    st.LedgerPath = filepath.Join(memDir, "ACTIVE_CONTEXT_SYNC.md")                                                  // | || [B.2] SET_LGR   ||
    _ = persistContextSyncArtifacts(memDir, st)                                                                      // | || [B.2] DO_PER    ||
}                                                                                                                    // | || [B.2] FN_RCSE   ||
                                                                                                                     // | || [B.2] SP_3      ||
func persistContextSyncArtifacts(memoryDir string, st ContextSyncState) error {                                      // | || [B.2] FN_PER    ||
    rawJSON, err := json.MarshalIndent(st, "", "  ")                                                                 // | || [B.2] MAR_JS    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_MR    ||
        return err                                                                                                   // | || [B.2] RET_MR    ||
    }                                                                                                                // | || [B.2] END_MR    ||
    stPath := filepath.Join(memoryDir, "context_sync_state.json")                                                    // | || [B.2] P_JS      ||
    if _, err := WriteFileIfChanged(stPath, append(rawJSON, '\n'), 0o644); err != nil {                              // | || [B.2] WR_JS     ||
        return err                                                                                                   // | || [B.2] RET_WJS   ||
    }                                                                                                                // | || [B.2] END_WJS   ||
    md := RenderContextSyncMarkdown(st)                                                                              // | || [B.2] RND_MD    ||
    mdPath := filepath.Join(memoryDir, "ACTIVE_CONTEXT_SYNC.md")                                                     // | || [B.2] P_MD      ||
    if _, err := WriteFileIfChanged(mdPath, []byte(md), 0o644); err != nil {                                         // | || [B.2] WR_MD     ||
        return err                                                                                                   // | || [B.2] RET_WMD   ||
    }                                                                                                                // | || [B.2] END_WMD   ||
    if strings.TrimSpace(st.AgentsMirrorPath) != "" {                                                                // | || [B.2] CHK_MIR   ||
        _, _ = WriteFileIfChanged(st.AgentsMirrorPath, []byte(md), 0o644)                                            // | || [B.2] WR_MIR    ||
    }                                                                                                                // | || [B.2] END_MIR   ||
    return nil                                                                                                       // | || [B.2] RET_OK    ||
}                                                                                                                    // | || [B.2] FN_PERE   ||
                                                                                                                     // | || [B.2] SP_4      ||
// RenderContextSyncMarkdown formats ContextSyncState into a crisp <=2400 B Markdown baton sheet.                    // | || [B.2] DOC_RND   ||
func RenderContextSyncMarkdown(st ContextSyncState) string {                                                         // | || [B.2] FN_RND    ||
    var b strings.Builder                                                                                            // | || [B.2] MK_B      ||
    b.WriteString("# Active Filesystem-Context Sync Ledger (`ACTIVE_CONTEXT_SYNC.md`)\n\n")                          // | || [B.2] W_H1      ||
    b.WriteString(fmt.Sprintf("- **Updated UTC:** `%s` | **T4 Rail:** `%s` | **Operator:** `%s`\n",                  // | || [B.2] W_META1   ||
        st.UpdatedUTC, st.T4State, st.OperatorID))                                                                   // | || [B.2] W_META2   ||
    b.WriteString(fmt.Sprintf("- **Active Scene:** `%s` (%s) | **5-Block:** %s\n",                                   // | || [B.2] W_SCN1    ||
        st.ActiveScene, st.SceneRail, st.LastBlockEval))                                                             // | || [B.2] W_SCN2    ||
    if st.DoubleRail != "" || st.AcousticSignal != "" || st.LastThoughtPos != "" {                                   // | || [B.2] CHK_POSR  ||
        b.WriteString(fmt.Sprintf(                                                                                   // | || [B.2] W_POS1    ||
            "- **CPI-SI Posture:** DoubleRail=`%s` | Signal=`%s` | T_{n-2}->T_{n-1}=`%s` -> `%s`\n",                 // | || [B.2] W_POS2    ||
            st.DoubleRail, st.AcousticSignal, st.PrevThoughtPos, st.LastThoughtPos,                                  // | || [B.2] W_POS3    ||
        ))                                                                                                           // | || [B.2] W_POSE    ||
    }                                                                                                                // | || [B.2] END_POSR  ||
    b.WriteString(fmt.Sprintf("- **Offload Disk Pool:** %d files (%d B) | **Compactions:** %d",                      // | || [B.2] W_OFF1    ||
        st.Offload.FilesCount, st.Offload.TotalBytes, st.CompactionsCount))                                          // | || [B.2] W_OFF2    ||
    if st.LastShardID != "" {                                                                                        // | || [B.2] CHK_SH    ||
        b.WriteString(fmt.Sprintf(" (last shard `%s`)", st.LastShardID))                                             // | || [B.2] W_SH      ||
    }                                                                                                                // | || [B.2] END_SH    ||
    b.WriteString("\n\n## 1. Active Crossing-Ladder Batons\n")                                                       // | || [B.2] W_S1      ||
    if len(st.ActiveBatons) == 0 {                                                                                   // | || [B.2] CHK_BT    ||
        b.WriteString("- (none recorded yet)\n")                                                                     // | || [B.2] W_NBT     ||
    } else {                                                                                                         // | || [B.2] EL_BT     ||
        for _, bt := range st.ActiveBatons {                                                                         // | || [B.2] LP_BT     ||
            b.WriteString("- " + bt + "\n")                                                                          // | || [B.2] W_BT      ||
        }                                                                                                            // | || [B.2] END_LBT   ||
    }                                                                                                                // | || [B.2] END_BT    ||
    b.WriteString("\n## 2. Working-Set Filesystem Anchor (Disk == Truth)\n")                                         // | || [B.2] W_S2      ||
    if len(st.WorkingFiles) == 0 {                                                                                   // | || [B.2] CHK_WF    ||
        b.WriteString("- (pin active files via `cpisi_context_sync` checkpoint)\n")                                  // | || [B.2] W_NWF     ||
    } else {                                                                                                         // | || [B.2] EL_WF     ||
        for _, f := range st.WorkingFiles {                                                                          // | || [B.2] LP_WF     ||
            statStr := "MISSING"                                                                                     // | || [B.2] DEF_ST    ||
            if f.Exists {                                                                                            // | || [B.2] CHK_EX    ||
                statStr = fmt.Sprintf("%d lines, %d B, mtime %s", f.Lines, f.Bytes, f.ModUTC)                        // | || [B.2] FMT_ST    ||
            }                                                                                                        // | || [B.2] END_EX    ||
            b.WriteString(fmt.Sprintf("- `%s` (%s)\n", f.Path, statStr))                                             // | || [B.2] W_WF      ||
        }                                                                                                            // | || [B.2] END_LWF   ||
    }                                                                                                                // | || [B.2] END_WF    ||
    b.WriteString("\n## 3. Rolling Checkpoints, Invariants <> & Asides ()\n")                                        // | || [B.2] W_S3      ||
    for _, inv := range st.Invariants {                                                                              // | || [B.2] LP_INV    ||
        b.WriteString("- <Invariant> " + inv + "\n")                                                                 // | || [B.2] W_INV     ||
    }                                                                                                                // | || [B.2] END_INV   ||
    for _, asd := range st.OperatorAsides {                                                                          // | || [B.2] LP_ASD    ||
        b.WriteString("- (Operator Aside) " + asd + "\n")                                                            // | || [B.2] W_ASD     ||
    }                                                                                                                // | || [B.2] END_ASD   ||
    if len(st.Checkpoints) == 0 && len(st.Invariants) == 0 && len(st.OperatorAsides) == 0 {                          // | || [B.2] CHK_CK    ||
        b.WriteString("- (call `cpisi_context_sync` checkpoint to record session understanding)\n")                  // | || [B.2] W_NCK     ||
    } else {                                                                                                         // | || [B.2] EL_CK     ||
        for _, ck := range st.Checkpoints {                                                                          // | || [B.2] LP_CK     ||
            b.WriteString("- " + ck + "\n")                                                                          // | || [B.2] W_CK      ||
        }                                                                                                            // | || [B.2] END_LCK   ||
    }                                                                                                                // | || [B.2] END_CK    ||
    b.WriteString("\n## 4. Active Frontier & Next Stride\n")                                                         // | || [B.2] W_S4      ||
    if st.NextFrontier != "" {                                                                                       // | || [B.2] CHK_FR    ||
        b.WriteString("- " + st.NextFrontier + "\n")                                                                 // | || [B.2] W_FR      ||
    } else {                                                                                                         // | || [B.2] EL_FR     ||
        b.WriteString("- Standing clear at CLEAR:AWAIT for Sovereign Operator direction.\n")                         // | || [B.2] W_NFR     ||
    }                                                                                                                // | || [B.2] END_FR    ||
    return b.String()                                                                                                // | || [B.2] RET_RND   ||
}                                                                                                                    // | || [B.2] FN_RNDE   ||
                                                                                                                     // | || [B.2] SP_5      ||
func loadContextSyncState(memoryDir string) ContextSyncState {                                                       // | || [B.2] FN_LCS    ||
    var st ContextSyncState                                                                                          // | || [B.2] VAR_ST    ||
    raw, err := os.ReadFile(filepath.Join(memoryDir, "context_sync_state.json"))                                     // | || [B.2] RD_ST     ||
    if err == nil {                                                                                                  // | || [B.2] CHK_RD    ||
        _ = json.Unmarshal(raw, &st)                                                                                 // | || [B.2] UNM_ST    ||
    }                                                                                                                // | || [B.2] END_RD    ||
    return st                                                                                                        // | || [B.2] RET_LCS   ||
}                                                                                                                    // | || [B.2] FN_LCSE   ||
                                                                                                                     // | || [B.2] SP_6      ||
func cleanCheckpointText(raw string) string {                                                                        // | || [B.2] FN_CCT    ||
    s := strings.Join(strings.Fields(ScrubTranscriptSecrets(strings.TrimSpace(raw), "")), " ")                       // | || [B.2] FLD_S     ||
    if len(s) > MaxCheckpointLen {                                                                                   // | || [B.2] CAP_S     ||
        s = s[:MaxCheckpointLen-3] + "..."                                                                           // | || [B.2] CUT_S     ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return s                                                                                                         // | || [B.2] RET_CCT   ||
}                                                                                                                    // | || [B.2] FN_CCTE   ||
                                                                                                                     // | || [B.2] SP_7      ||
func appendContextCheckpoint(existing []string, item string) []string {                                              // | || [B.2] FN_ACK    ||
    return appendBoundedRing(existing, item, MaxContextCheckpoints)                                                  // | || [B.2] CALL_BR   ||
}                                                                                                                    // | || [B.2] FN_ACKE   ||
                                                                                                                     // | || [B.2] SP_7B     ||
func appendBoundedRing(existing []string, item string, capN int) []string {                                          // | || [B.2] FN_ABR    ||
    out := make([]string, 0, len(existing)+1)                                                                        // | || [B.2] MK_OUT    ||
    for _, cur := range existing {                                                                                   // | || [B.2] LP_EX     ||
        if cur != item && strings.TrimSpace(cur) != "" {                                                             // | || [B.2] CHK_DUP   ||
            out = append(out, cur)                                                                                   // | || [B.2] APP_CUR   ||
        }                                                                                                            // | || [B.2] END_DUP   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    out = append(out, item)                                                                                          // | || [B.2] APP_NEW   ||
    if capN > 0 && len(out) > capN {                                                                                 // | || [B.2] CAP_OUT   ||
        out = out[len(out)-capN:]                                                                                    // | || [B.2] SL_OUT    ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return out                                                                                                       // | || [B.2] RET_ACK   ||
}                                                                                                                    // | || [B.2] FN_ABRE   ||
                                                                                                                     // | || [B.2] SP_8      ||
func mergeAndStatWorkingFiles(                                                                                       // | || [B.2] FN_MWF    ||
    repoRoot string, existing []WorkingFileRef, added []string,                                                      // | || [B.2] MWF_SIG   ||
) []WorkingFileRef {                                                                                                 // | || [B.2] MWF_RET   ||
    seen := map[string]bool{}                                                                                        // | || [B.2] MK_SEEN   ||
    var paths []string                                                                                               // | || [B.2] VAR_PTH   ||
    addOne := func(p string) {                                                                                       // | || [B.2] FN_ADD    ||
        c := strings.TrimSpace(p)                                                                                    // | || [B.2] TRM_P     ||
        if c == "" || seen[c] {                                                                                      // | || [B.2] CHK_P     ||
            return                                                                                                   // | || [B.2] RET_P     ||
        }                                                                                                            // | || [B.2] END_P     ||
        seen[c] = true                                                                                               // | || [B.2] MRK_P     ||
        paths = append(paths, c)                                                                                     // | || [B.2] APP_P     ||
    }                                                                                                                // | || [B.2] END_ADD   ||
    for _, f := range existing {                                                                                     // | || [B.2] LP_EX     ||
        addOne(f.Path)                                                                                               // | || [B.2] ADD_EX    ||
    }                                                                                                                // | || [B.2] END_LEX   ||
    for _, p := range added {                                                                                        // | || [B.2] LP_AD     ||
        addOne(p)                                                                                                    // | || [B.2] ADD_AD    ||
    }                                                                                                                // | || [B.2] END_LAD   ||
    if len(paths) > MaxTrackedWorkingFiles {                                                                         // | || [B.2] CAP_P     ||
        paths = paths[len(paths)-MaxTrackedWorkingFiles:]                                                            // | || [B.2] SL_P      ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    refs := make([]WorkingFileRef, 0, len(paths))                                                                    // | || [B.2] MK_REF    ||
    for _, p := range paths {                                                                                        // | || [B.2] LP_REF    ||
        abs := p                                                                                                     // | || [B.2] SET_ABS   ||
        if !filepath.IsAbs(abs) && strings.TrimSpace(repoRoot) != "" {                                               // | || [B.2] CHK_ABS   ||
            abs = filepath.Join(repoRoot, p)                                                                         // | || [B.2] JN_ABS    ||
        }                                                                                                            // | || [B.2] END_ABS   ||
        ref := WorkingFileRef{Path: p}                                                                               // | || [B.2] INIT_R    ||
        if info, err := os.Stat(abs); err == nil && !info.IsDir() {                                                  // | || [B.2] DO_STAT   ||
            ref.Exists = true                                                                                        // | || [B.2] SET_EX    ||
            ref.Bytes = info.Size()                                                                                  // | || [B.2] SET_BYT   ||
            ref.ModUTC = info.ModTime().UTC().Format("2006-01-02T15:04Z")                                            // | || [B.2] SET_MOD   ||
            if info.Size() <= MaxFileLineScanBytes {                                                                 // | || [B.2] CHK_SZ    ||
                if data, rErr := os.ReadFile(abs); rErr == nil {                                                     // | || [B.2] RD_FL     ||
                    ref.Lines = bytes.Count(data, []byte("\n"))                                                      // | || [B.2] CNT_NL    ||
                }                                                                                                    // | || [B.2] END_RF    ||
            }                                                                                                        // | || [B.2] END_SZ    ||
        }                                                                                                            // | || [B.2] END_ST    ||
        refs = append(refs, ref)                                                                                     // | || [B.2] APP_REF   ||
    }                                                                                                                // | || [B.2] END_LR    ||
    return refs                                                                                                      // | || [B.2] RET_MWF   ||
}                                                                                                                    // | || [B.2] FN_MWFE   ||
                                                                                                                     // | || [B.2] SP_9      ||
func buildPinnedSyncSummary(st ContextSyncState) string {                                                            // | || [B.2] FN_BPS    ||
    parts := []string{                                                                                               // | || [B.2] MK_PRT    ||
        fmt.Sprintf("Scene=%s (%s)", st.ActiveScene, st.T4State),                                                    // | || [B.2] P_1       ||
        fmt.Sprintf("Offload=%d files (%d B)", st.Offload.FilesCount, st.Offload.TotalBytes),                        // | || [B.2] P_2       ||
    }                                                                                                                // | || [B.2] END_PRT   ||
    if st.NextFrontier != "" {                                                                                       // | || [B.2] CHK_FR    ||
        parts = append(parts, "Frontier="+st.NextFrontier)                                                           // | || [B.2] ADD_FR    ||
    }                                                                                                                // | || [B.2] END_FR    ||
    if n := len(st.Checkpoints); n > 0 {                                                                             // | || [B.2] CHK_CK    ||
        parts = append(parts, "Latest="+st.Checkpoints[n-1])                                                         // | || [B.2] ADD_CK    ||
    }                                                                                                                // | || [B.2] END_CK    ||
    joined := strings.Join(parts, " | ")                                                                             // | || [B.2] JN_P      ||
    if len(joined) > MaxMemorySummaryBytes {                                                                         // | || [B.2] CAP_J     ||
        joined = joined[:MaxMemorySummaryBytes-3] + "..."                                                            // | || [B.2] CUT_J     ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return joined                                                                                                    // | || [B.2] RET_BPS   ||
}                                                                                                                    // | || [B.2] FN_BPSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: {Circle} Compact Living Anchor Builder & Idempotent Message Injector | Z=0 ANCHOR ]--------------------+ || [B.3] ANCHOR    ||
// ||   + - [ DOC: <=1800 B Living Filesystem Sync Block Injected Cleanly Without Duplication ] - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Gives Gemma a fresh compact snapshot of disk truth every long turn without repeating itself.        : ||                 ||
// ||   : Systems : Replaces existing [LIVING FILESYSTEM CONTEXT SYNC] blocks in-place on system/developer role slots.  : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// BuildCompactContextAnchor renders a <=1800 B living anchor from context_sync_state.json.                          // | || [B.3] DOC_BCA   ||
func BuildCompactContextAnchor(memoryDir string) string {                                                            // | || [B.3] FN_BCA    ||
    memDir := strings.TrimSpace(memoryDir)                                                                           // | || [B.3] TRM_MD    ||
    if memDir == "" {                                                                                                // | || [B.3] CHK_MD    ||
        return ""                                                                                                    // | || [B.3] RET_0     ||
    }                                                                                                                // | || [B.3] END_MD    ||
    st := loadContextSyncState(memDir)                                                                               // | || [B.3] LD_ST     ||
    if st.UpdatedUTC == "" && len(st.Checkpoints) == 0 && st.ActiveScene == "" {                                     // | || [B.3] CHK_EMP   ||
        return ""                                                                                                    // | || [B.3] RET_EMP   ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    var b strings.Builder                                                                                            // | || [B.3] MK_B      ||
    b.WriteString(contextAnchorOpen + "\n")                                                                          // | || [B.3] W_OPEN    ||
    b.WriteString(fmt.Sprintf(                                                                                       // | || [B.3] W_HDR     ||
        "Scene: %s (%s) | T4: %s | Offloaded: %d files (%d B) | Compactions: %d\n",                                  // | || [B.3] HDR_FMT   ||
        st.ActiveScene, st.SceneRail, st.T4State, st.Offload.FilesCount,                                             // | || [B.3] HDR_A1    ||
        st.Offload.TotalBytes, st.CompactionsCount,                                                                  // | || [B.3] HDR_A2    ||
    ))                                                                                                               // | || [B.3] END_HDR   ||
    if st.DoubleRail != "" || st.LastThoughtPos != "" || st.AcousticSignal != "" {                                   // | || [B.3] CHK_PR    ||
        b.WriteString(fmt.Sprintf(                                                                                   // | || [B.3] W_PR      ||
            "PostureRail: %s | Signal: %s | Trajectory: %s -> %s\n",                                                 // | || [B.3] PR_FMT    ||
            st.DoubleRail, st.AcousticSignal, st.PrevThoughtPos, st.LastThoughtPos,                                  // | || [B.3] PR_ARGS   ||
        ))                                                                                                           // | || [B.3] END_WPR   ||
    }                                                                                                                // | || [B.3] END_PR    ||
    if len(st.Invariants) > 0 {                                                                                      // | || [B.3] CHK_IN    ||
        b.WriteString("Invariants<>: " + strings.Join(st.Invariants, "; ") + "\n")                                   // | || [B.3] W_IN      ||
    }                                                                                                                // | || [B.3] END_IN    ||
    if len(st.OperatorAsides) > 0 {                                                                                  // | || [B.3] CHK_AS    ||
        b.WriteString("Asides(): " + strings.Join(st.OperatorAsides, "; ") + "\n")                                   // | || [B.3] W_AS      ||
    }                                                                                                                // | || [B.3] END_AS    ||
    if len(st.ActiveBatons) > 0 {                                                                                    // | || [B.3] CHK_BT    ||
        b.WriteString("Batons: " + strings.Join(st.ActiveBatons, "; ") + "\n")                                       // | || [B.3] W_BT      ||
    }                                                                                                                // | || [B.3] END_BT    ||
    if st.NextFrontier != "" {                                                                                       // | || [B.3] CHK_FR    ||
        b.WriteString("Frontier: " + st.NextFrontier + "\n")                                                         // | || [B.3] W_FR      ||
    }                                                                                                                // | || [B.3] END_FR    ||
    if len(st.WorkingFiles) > 0 {                                                                                    // | || [B.3] CHK_WF    ||
        var wfParts []string                                                                                         // | || [B.3] VAR_WFP   ||
        for _, f := range st.WorkingFiles {                                                                          // | || [B.3] LP_WF     ||
            if f.Exists {                                                                                            // | || [B.3] CHK_EX    ||
                wfParts = append(wfParts, fmt.Sprintf("%s[%dL]", f.Path, f.Lines))                                   // | || [B.3] ADD_WF    ||
            }                                                                                                        // | || [B.3] END_EX    ||
        }                                                                                                            // | || [B.3] END_LWF   ||
        if len(wfParts) > 0 {                                                                                        // | || [B.3] CHK_WFP   ||
            b.WriteString("DiskFiles: " + strings.Join(wfParts, ", ") + "\n")                                        // | || [B.3] W_WFP     ||
        }                                                                                                            // | || [B.3] END_WFP   ||
    }                                                                                                                // | || [B.3] END_WF    ||
    if n := len(st.Checkpoints); n > 0 {                                                                             // | || [B.3] CHK_CK    ||
        start := n - 4                                                                                               // | || [B.3] ST_CK     ||
        if start < 0 {                                                                                               // | || [B.3] CLM_CK    ||
            start = 0                                                                                                // | || [B.3] ZRO_CK    ||
        }                                                                                                            // | || [B.3] END_CLM   ||
        b.WriteString("RollingSync:\n")                                                                              // | || [B.3] W_CKH     ||
        for _, ck := range st.Checkpoints[start:] {                                                                  // | || [B.3] LP_CK     ||
            b.WriteString("- " + ck + "\n")                                                                          // | || [B.3] W_CK      ||
        }                                                                                                            // | || [B.3] END_LCK   ||
    }                                                                                                                // | || [B.3] END_CK    ||
    b.WriteString("Posture: Filesystem holds full logs (ACTIVE_CONTEXT_SYNC.md); ")                                  // | || [B.3] W_POS1    ||
    b.WriteString("give full-depth answers.\n")                                                                      // | || [B.3] W_POS2    ||
    body := b.String()                                                                                               // | || [B.3] GET_BD    ||
    maxBody := MaxContextSyncAnchorBytes - len(contextAnchorClose) - 2                                               // | || [B.3] MAX_BD    ||
    if len(body) > maxBody && maxBody > 64 {                                                                         // | || [B.3] CAP_BD    ||
        body = body[:maxBody] + "\n"                                                                                 // | || [B.3] CUT_BD    ||
    }                                                                                                                // | || [B.3] END_CAP   ||
    return body + contextAnchorClose                                                                                 // | || [B.3] RET_BCA   ||
}                                                                                                                    // | || [B.3] FN_BCAE   ||
                                                                                                                     // | || [B.3] SP_1      ||
// InjectLivingContextAnchor attaches anchor on the tail user seam, keeping system[0] KV-frozen.                     // | || [B.3] DOC_INJ   ||
func InjectLivingContextAnchor(messages []any, anchor string) ([]any, bool) {                                        // | || [B.3] FN_INJ    ||
    anc := strings.TrimSpace(anchor)                                                                                 // | || [B.3] TRM_ANC   ||
    if anc == "" || len(messages) == 0 {                                                                             // | || [B.3] CHK_EMP   ||
        return messages, false                                                                                       // | || [B.3] RET_NO    ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    out := make([]any, 0, len(messages)+1)                                                                           // | || [B.3] MK_OUT    ||
    for _, rawMsg := range messages {                                                                                // | || [B.3] LP_STRP   ||
        m, ok := rawMsg.(map[string]any)                                                                             // | || [B.3] GET_M     ||
        if !ok {                                                                                                     // | || [B.3] CHK_M     ||
            out = append(out, rawMsg)                                                                                // | || [B.3] KP_RAW    ||
            continue                                                                                                 // | || [B.3] SKP_M     ||
        }                                                                                                            // | || [B.3] END_M     ||
        txt, isStr := m["content"].(string)                                                                          // | || [B.3] GET_TX    ||
        if !isStr || !strings.Contains(txt, contextAnchorOpen) {                                                     // | || [B.3] CHK_TX    ||
            out = append(out, rawMsg)                                                                                // | || [B.3] KP_CLN    ||
            continue                                                                                                 // | || [B.3] SKP_TX    ||
        }                                                                                                            // | || [B.3] END_TX    ||
        stripped := stripAnchorBlocks(txt)                                                                           // | || [B.3] DO_STRP   ||
        if stripped == "" && msgRole(m) == "user" && len(m) <= 2 {                                                   // | || [B.3] DRP_SYN   ||
            continue                                                                                                 // | || [B.3] SKP_SYN   ||
        }                                                                                                            // | || [B.3] END_SYN   ||
        cp := shallowCopyMap(m)                                                                                      // | || [B.3] CPY_M     ||
        cp["content"] = stripped                                                                                     // | || [B.3] SET_STR   ||
        out = append(out, cp)                                                                                        // | || [B.3] APP_CP    ||
    }                                                                                                                // | || [B.3] END_STRP  ||
    lastUserIdx := -1                                                                                                // | || [B.3] VAR_LU    ||
    for i := len(out) - 1; i >= 0; i-- {                                                                             // | || [B.3] LP_LU     ||
        m, ok := out[i].(map[string]any)                                                                             // | || [B.3] GET_LM    ||
        if !ok || msgRole(m) != "user" {                                                                             // | || [B.3] CHK_RL    ||
            continue                                                                                                 // | || [B.3] SKP_RL    ||
        }                                                                                                            // | || [B.3] END_RL    ||
        if _, isStr := m["content"].(string); isStr {                                                                // | || [B.3] HIT_LU    ||
            lastUserIdx = i                                                                                          // | || [B.3] SET_LU    ||
            break                                                                                                    // | || [B.3] BRK_LU    ||
        }                                                                                                            // | || [B.3] END_HLU   ||
    }                                                                                                                // | || [B.3] END_LU    ||
    if lastUserIdx >= 0 {                                                                                            // | || [B.3] CHK_LU    ||
        m := out[lastUserIdx].(map[string]any)                                                                       // | || [B.3] CAST_LU   ||
        cp := shallowCopyMap(m)                                                                                      // | || [B.3] CPY_LU    ||
        orig, _ := cp["content"].(string)                                                                            // | || [B.3] GET_ORIG  ||
        if strings.TrimSpace(orig) == "" {                                                                           // | || [B.3] CHK_OR    ||
            cp["content"] = anc                                                                                      // | || [B.3] SET_AN    ||
        } else {                                                                                                     // | || [B.3] EL_OR     ||
            cp["content"] = anc + "\n\n" + orig                                                                      // | || [B.3] PRP_AN    ||
        }                                                                                                            // | || [B.3] END_OR    ||
        out[lastUserIdx] = cp                                                                                        // | || [B.3] STO_LU    ||
        return out, true                                                                                             // | || [B.3] RET_INJ   ||
    }                                                                                                                // | || [B.3] END_CLU   ||
    out = append(out, map[string]any{"role": "user", "content": anc})                                                // | || [B.3] APP_TAIL  ||
    return out, true                                                                                                 // | || [B.3] RET_TAIL  ||
}                                                                                                                    // | || [B.3] FN_INJE   ||
                                                                                                                     // | || [B.3] SP_2      ||
func stripAnchorBlocks(existing string) string {                                                                     // | || [B.3] FN_SAB    ||
    cur := existing                                                                                                  // | || [B.3] VAR_CUR   ||
    for {                                                                                                            // | || [B.3] LP_SAB    ||
        sIdx := strings.Index(cur, contextAnchorOpen)                                                                // | || [B.3] FND_OP    ||
        if sIdx < 0 {                                                                                                // | || [B.3] CHK_OP    ||
            break                                                                                                    // | || [B.3] BRK_OP    ||
        }                                                                                                            // | || [B.3] END_OP    ||
        eIdx := strings.Index(cur[sIdx:], contextAnchorClose)                                                        // | || [B.3] FND_CL    ||
        if eIdx < 0 {                                                                                                // | || [B.3] CHK_CL    ||
            cur = strings.TrimSpace(cur[:sIdx])                                                                      // | || [B.3] CUT_OP    ||
            break                                                                                                    // | || [B.3] BRK_CL    ||
        }                                                                                                            // | || [B.3] END_CL    ||
        end := sIdx + eIdx + len(contextAnchorClose)                                                                 // | || [B.3] END_POS   ||
        left := strings.TrimSpace(cur[:sIdx])                                                                        // | || [B.3] GET_L     ||
        right := strings.TrimSpace(cur[end:])                                                                        // | || [B.3] GET_R     ||
        if left != "" && right != "" {                                                                               // | || [B.3] CHK_LR    ||
            cur = left + "\n\n" + right                                                                              // | || [B.3] JN_LR     ||
        } else {                                                                                                     // | || [B.3] EL_LR     ||
            cur = left + right                                                                                       // | || [B.3] CAT_LR    ||
        }                                                                                                            // | || [B.3] END_LR    ||
    }                                                                                                                // | || [B.3] END_LS    ||
    return strings.TrimSpace(cur)                                                                                    // | || [B.3] RET_SAB   ||
}                                                                                                                    // | || [B.3] FN_SABE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps long multi-hour coding sessions crisp across 256K online and 16K local windows.  : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Offloads aged >700 B tool blobs to SHA-256 disk files & injects sync.   : || [B.4] ENGINE    ||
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
// || | - [A.1] [VERIFY]   Bounds Calipers       : `VerifyContextSyncCalipers()` pins Rev 5, threshold & anchor caps.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `ContextSyncBoundsProbe()` & `PreflightContextSync()` in pure RAM.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : `ContextSyncTriadGate()` enforces +1 / 0 / -1 / NULL-HALT interlock. | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   External Test Spec    : `tests/unit/era_test.go` (`go test -race`) & `@audit_contract`.      | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification Helper | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
// VerifyContextSyncCalipers returns true iff immutable O.3..O.4 sync pins remain consistent.                        // | || [A.1] DOC_CAL   ||
func VerifyContextSyncCalipers() bool {                                                                              // | || [A.1] FN_CAL    ||
    return ContextSyncInterfaceRev == 5 &&                                                                           // | || [A.1] REV_PIN   ||
        (ContextSyncWordMinBits/2) == ContextSyncTritMinLanes &&                                                     // | || [A.1] LAD_MIN   ||
        (ContextSyncTritMaxLanes*2) == ContextSyncWordMaxBits &&                                                     // | || [A.1] LAD_MAX   ||
        ContextSyncFallbackMinCap > 0 &&                                                                             // | || [A.1] ENV_NZ    ||
        ContextSyncFallbackMinCap <= ContextSyncIdealCap &&                                                          // | || [A.1] ENV_MID   ||
        ContextSyncIdealCap <= ContextSyncMaxCap &&                                                                  // | || [A.1] ENV_HI    ||
        ToolOffloadThresholdBytes >= 256 &&                                                                          // | || [A.1] OFF_PIN   ||
        MaxContextSyncAnchorBytes >= 512                                                                           // ==| || [A.1] ANC_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive In-Memory Context Sync Self-Audit | Z=0 RUNTIME PROBE ]---------------------+ || [A.2] AUDIT     ||
// ContextSyncBoundsProbe verifies caller capacity lies inside [MinCap ..= MaxCap].                                  // | || [A.2] DOC_BP    ||
func ContextSyncBoundsProbe(capVal uint32) EraStatus {                                                               // | || [A.2] BOUNDS    ||
    if capVal < ContextSyncFallbackMinCap || capVal > ContextSyncMaxCap {                                            // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
                                                                                                                     // | || [A.2] SP_1      ||
// PreflightContextSync verifies offloading and idempotent anchor injection purely in RAM.                           // | || [A.2] DOC_SA    ||
func PreflightContextSync() error {                                                                                  // | || [A.2] SELF      ||
    if !VerifyContextSyncCalipers() {                                                                                // | || [A.2] CAL_CHK   ||
        return errors.New("context_sync preflight failed: static caliper bounds drifted")                            // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    big := "VERDICT: +1:PROCEED\n" + strings.Repeat("line of build log\n", 60)                                       // | || [A.2] MK_BIG    ||
    msgs := []any{                                                                                                   // | || [A.2] MK_MSGS   ||
        map[string]any{"role": "system", "content": "Silas Oren BIOS"},                                              // | || [A.2] M_1       ||
        map[string]any{"role": "tool", "tool_call_id": "t1", "content": big},                                        // | || [A.2] M_2       ||
        map[string]any{"role": "user", "content": "latest turn"},                                                    // | || [A.2] M_3       ||
    }                                                                                                                // | || [A.2] END_MSGS  ||
    out, cnt, saved := OffloadStaleToolOutputs(msgs, "", 1)                                                          // | || [A.2] DO_OFF    ||
    if cnt != 1 || saved <= 0 {                                                                                      // | || [A.2] CHK_OFF   ||
        return errors.New("context_sync preflight failed: stale tool offload did not fire")                          // | || [A.2] ERR_OFF   ||
    }                                                                                                                // | || [A.2] END_OFF   ||
    anc := contextAnchorOpen + "\nScene: ERA\n" + contextAnchorClose                                                 // | || [A.2] MK_ANC    ||
    in1, ok1 := InjectLivingContextAnchor(out, anc)                                                                  // | || [A.2] DO_INJ1   ||
    in2, ok2 := InjectLivingContextAnchor(in1, anc)                                                                  // | || [A.2] DO_INJ2   ||
    sysTxt, _ := in2[0].(map[string]any)["content"].(string)                                                         // | || [A.2] GET_SYS   ||
    rawIn2, _ := json.Marshal(in2)                                                                                   // | || [A.2] MAR_IN2   ||
    if !ok1 || !ok2 || sysTxt != "Silas Oren BIOS" ||                                                                // | || [A.2] CHK_FRZ   ||
        strings.Count(string(rawIn2), contextAnchorOpen) != 1 {                                                      // | || [A.2] CHK_INJ   ||
        return errors.New("context_sync preflight failed: frozen prefix or idempotency drifted")                     // | || [A.2] ERR_INJ   ||
    }                                                                                                                // | || [A.2] END_INJ   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// ContextSyncTriadGate gates context ledger writes behind PreflightContextSync cleanly.                             // | || [A.3] DOC_TG    ||
func ContextSyncTriadGate(e *ContextSyncEngine) EraStatus {                                                          // | || [A.3] TRIAD_FN  ||
    if PreflightContextSync() != nil {                                                                               // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if e == nil {                                                                                                    // | || [A.3] CHK_NIL   ||
        return StatusRollback                                                                                        // | || [A.3] RBK_NIL   ||
    }                                                                                                                // | || [A.3] END_NIL   ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on clean sync or Await (0) if memoryDir is unset.            : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects nil engine cleanly with StatusRollback (-1) without panicking.            : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : Offload or anchor regression inside PreflightContextSync locks closed with Halt.  : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Bench & Audit Contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | Validate external tests cleanly under `tests/unit/era_test.go` via `go test -count=1 -race ./tests/...`:        | || [A.4] TEST_CMD  ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Guarantees old logs stay safely on disk while Gemma always sees fresh live context.    : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Exercises SHA-256 disk offloading, os.Stat ledger, and anchor replace.  : || [A.4] ENGINE    ||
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
// || | - [C.1] [EXEC] Exec Procedures & Entry   : `ExecuteContextSyncCheck()` gating context sync behind TriadGate.    | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status        : `IsContextSyncReady()`, `ContextSyncStatusLabel()` ("READY"/"UNAV").  | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch Positions   : Explicit +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & batons.    | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Module Seal & WHY      : `ContextSyncModuleID` + Dual-Audience WHY + `@closing_contract`.     | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key (Triadic)        : Derived `@scripture_third_key` (`open:WEB`) in SANCTUARY.            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Audit-Gated Context Sync Entry | Z=0 EXEC ]-----------------------------------------------------+ || [C.1] EXEC      ||
// ExecuteContextSyncCheck gates ContextSyncEngine.Sync behind Block 4 ContextSyncTriadGate cleanly.                 // | || [C.1] DOC_EX    ||
func ExecuteContextSyncCheck(                                                                                        // | || [C.1] FN_EX     ||
    e *ContextSyncEngine, action, summary, nextFrontier, t4State string, activeFiles []string,                       // | || [C.1] EX_SIG    ||
) (ContextSyncState, error) {                                                                                        // | || [C.1] EX_RET    ||
    if ContextSyncTriadGate(e) != StatusProceed {                                                                    // | || [C.1] EX_GATE   ||
        return ContextSyncState{}, ErrContextSyncBlocked                                                             // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return e.Sync(action, summary, nextFrontier, t4State, activeFiles)                                               // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsContextSyncReady returns true when PreflightContextSync() passes cleanly.                                       // | || [C.2] DOC_RDY   ||
func IsContextSyncReady() bool {                                                                                     // | || [C.2] FN_RDY    ||
    return PreflightContextSync() == nil                                                                             // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] FN_RDYE   ||
                                                                                                                     // | || [C.2] SP_1      ||
// ContextSyncStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                      // | || [C.2] DOC_STS   ||
func ContextSyncStatusLabel() string {                                                                               // | || [C.2] FN_STS    ||
    if IsContextSyncReady() {                                                                                        // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Stale tools offloaded to disk, ACTIVE_CONTEXT_SYNC.md & anchor synced cleanly )     | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( No memory directory mounted yet; pure in-RAM pointer fallback remains active )      | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Nil engine or disk write failure caught cleanly without corrupting state )          | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Offloader or anchor deduplication regression locks closed via Preflight )           | || [C.3] POS_4     ||
// || | - batons   : era/proxy_adapt.go | era/memory.go | era/memory_mcp.go | era/proxy.go | era/cli.go                 | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// ContextSyncModuleID publishes the dot-separated module identity matching Block 1 @id.                             // | || [C.4] DOC_ID    ||
const ContextSyncModuleID string = "omnicode.open_source_era.era.context_sync"                                       // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Turns the filesystem into Gemma's living memory so long sessions stay crisp and full.  : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Exposes OffloadStaleToolOutputs, ContextSyncEngine & anchor injector.    : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Ezra 10:28 (open:WEB) [C50.132[00++-]]                                                   : || [C.5] THIRD_REF ||
// ||   :   "Of the sons of Bebai: Jehohanan, Hananiah, Zabbai, Athlai."                                                : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C10.241[++++0]] + [C38.4[---00]] -> [C50.132[00++-]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
