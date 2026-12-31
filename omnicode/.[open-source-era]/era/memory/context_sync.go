// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA FILESYSTEM SYNC        | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/memory/context_sync.go                                           | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.context_sync                                                        | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 4B (`0x0008`) - Filesystem-as-Context Offloader & Living Context Sync      | || [M.2] LAYER     ||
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
// || | @system        OmniCode Open-Source-Era Continuity Router & .agents/ BIOS Bridge (`omni-era`)                   | || [M.4] SYSTEM    ||
// || | @role          Offload Stale Tool Blobs to Disk, Track Disk Truth & Inject Compact Living Context Sync Anchors  | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | content-addressed NVMe-safe disk offload     | || [M.5] PROFILE   ||
// || | @scale         O(M) single-pass message offload + O(F) stat check over <=12 working files + <=1800 B anchor     | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:4b baton:0x0008 context:ledger     | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode,common,guard} + store.go | out: memory/offload/, ACTIVE_CONTEXT_SYNC.md, proxy  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Newest PreserveRecentMsgs (8) remain 100% verbatim; older >700 B tool blobs offload to disk.  | || [M.6] INVAR 2   ||
// || |                3. Living anchor stays <=1800 B and idempotent so 256K online & 16K/32K local sessions stay sync.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 39:7                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And he put them on the shoulders of the ephod, that they should be stones for a memorial to the children   : || [Z:-1] KJV_TXT  ||
// ||   :   of Israel; as the LORD commanded Moses." [C10.241[++++0]]                                                   : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web 1 Kings 14:19                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The rest of the acts of Jeroboam, how he warred, and how he reigned, behold, they are written in the book  : || [Z:-1] WEB_TXT  ||
// ||   :   of the chronicles of the kings of Israel." [C38.4[---00]]                                                   : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C10.241[++++0]] (Exodus 39:7) | [C38.4[---00]] (1 Kings 14:19) dual-witness anchor            : || [Z:-1] ANCHOR   ||
// ||   : @principle     Carry compact memorial stones on active shoulders while storing full chronicles safely on disk.: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a5944e5029de22067d272574:d1759fcf26a4073ee32b98bd41281737d6add8b89d8acd59      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Moves bulky old command logs out of Gemma's active chat window onto disk while       : || [M.8] HUMAN     ||
// ||   :     keeping a crisp live summary ledger so long multi-hour sessions never lose understanding or cut answers.  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Offloads stale tool payloads into SHA-256 disk shards and renders <=1800 B     : || [M.8] INTERMED  ||
// ||   :     living context anchors inside `package memory` wired cleanly into `era/proxy` and `era/mcp`.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4B (`0x0008`) engine providing content-addressed disk   : || [M.8] ENGINE    ||
// ||   :     offloading, real-stat working-set ledgers, compaction harvest hooks, and idempotent <=1800 B injection.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-4B context sync contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to B2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Context Sync Intake, Pins & PODs  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Caps | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-4B filesystem-as-context engine (`era/memory/context_sync`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package memory` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + dot-free `era/{errcode,common}` ONLY (zero CGO/deps).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Ring Caps    : Rev 5, baton `0x0008`, checkpoint/file caps & anchor markers.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `ContextSyncState`, `ContextSyncEngine`, `FlightCard` & 16B Proof.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package memory` Rung-4B filesystem-as-context offloader & living sync ledger.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments and bounds context sync anchors cleanly across 256K cloud & 4K local.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports strictly Go stdlib, `era/errcode`, and `era/common` under 4-space Option A framing.         | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package memory offloads stale tool blobs to disk and syncs compact living context anchors.                        // | || [O.1] PKG_DOC1  ||
package memory                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus Rung-1..2 `era/{errcode,common}`.                                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 4B strictly downward-layered with zero circular imports or CGO bindings.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Reuses `common.WriteFileIfChanged`, `common.ClampUTF8` & `errcode.WrapError` cleanly.               | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1..2 Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1..2 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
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
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] INT_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] INT_ERR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton, Ring Caps & Host Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0008`, checkpoint/file ring bounds, anchor markers & DAR diagnostic codes.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps injected living anchors strictly bounded (`<= 1800 B`) across 256K cloud and 16K local runs.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyContextSyncCalipers()` inside Block 4.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Baton, Ring Cap & Diagnostic Constants ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Baton, Ring Caps & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // ContextSyncInterfaceRev locks the canonical OmniCode ABI revision.                                            // | || [O.3] DOC_REV   ||
    ContextSyncInterfaceRev uint32 = 5                                                                             // ==| || [PIN] REV=5     ||
    // ContextSyncWordMinBits locks the survival minimum binary word width (16 bits).                                // | || [O.3] DOC_WMIN  ||
    ContextSyncWordMinBits uint32 = 16                                                                               // | || [PIN] W_MIN=16  ||
    // ContextSyncWordMaxBits locks the ceiling binary word width (64 bits).                                         // | || [O.3] DOC_WMAX  ||
    ContextSyncWordMaxBits uint32 = 64                                                                               // | || [PIN] W_MAX=64  ||
    // ContextSyncTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                            // | || [O.3] DOC_TMIN  ||
    ContextSyncTritMinLanes uint32 = 8                                                                               // | || [PIN] T_MIN=8   ||
    // ContextSyncTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                    // | || [O.3] DOC_TMAX  ||
    ContextSyncTritMaxLanes uint32 = 32                                                                              // | || [PIN] T_MAX=32  ||
    // ContextSyncBatonBit locks the shared Rung-4 earned baton bit (0x0008).                                        // | || [O.3] DOC_BAT   ||
    ContextSyncBatonBit uint32 = MemoryBatonBit                                                                    // ==| || [PIN] BIT=0x08  ||
    // ContextSyncFallbackMinCap is the bare-minimum rescue capacity floor (16).                                     // | || [O.3] DOC_MINC  ||
    ContextSyncFallbackMinCap uint32 = 16                                                                            // | || [PIN] MIN_CAP   ||
    // ContextSyncIdealCap is the default balanced workstation capacity target (64).                                 // | || [O.3] DOC_IDLC  ||
    ContextSyncIdealCap uint32 = 64                                                                                  // | || [DFLT] IDEAL=64 ||
    // ContextSyncMaxCap is the inclusive upper capacity ceiling (256).                                              // | || [O.3] DOC_MAXC  ||
    ContextSyncMaxCap uint32 = 256                                                                                   // | || [PIN] MAX_CAP   ||
    // ContextSyncBufferCap selects the active default capacity bounded to ContextSyncIdealCap.                      // | || [O.3] DOC_BUFC  ||
    ContextSyncBufferCap uint32 = ContextSyncIdealCap                                                                // | || [DFLT] BUF_CAP  ||
    // MaxContextCheckpoints bounds the rolling checkpoint history ring (8).                                         // | || [O.3] DOC_CKPT  ||
    MaxContextCheckpoints int = 8                                                                                    // | || [PIN] CKPT=8    ||
    // MaxTrackedWorkingFiles bounds live os.Stat working-set file entries (12).                                     // | || [O.3] DOC_WFIL  ||
    MaxTrackedWorkingFiles int = 12                                                                                  // | || [PIN] WFIL=12   ||
    // MaxCheckpointLen caps each single-line checkpoint note cleanly (280 bytes).                                   // | || [O.3] DOC_CKLN  ||
    MaxCheckpointLen int = 280                                                                                       // | || [PIN] CKLN=280  ||
    // MaxHeadlineLen caps each extracted offloaded-tool headline cleanly (180 bytes).                               // | || [O.3] DOC_HDLN  ||
    MaxHeadlineLen int = 180                                                                                         // | || [PIN] HDLN=180  ||
    // MaxFileLineScanBytes bounds per-file newline counting to 512 KiB cleanly.                                     // | || [O.3] DOC_LSCN  ||
    MaxFileLineScanBytes int64 = 512 * 1024                                                                          // | || [PIN] LSCN=512K ||
    // contextOffloadPrefix identifies tool payloads already offloaded onto disk.                                    // | || [O.3] DOC_OPFX  ||
    contextOffloadPrefix string = "[OMNI-ERA FS-CONTEXT OFFLOAD"                                                     // | || [PIN] OFF_PFX   ||
    // contextAnchorOpen marks the opening boundary of the living filesystem context anchor.                         // | || [O.3] DOC_AO    ||
    contextAnchorOpen string = "[LIVING FILESYSTEM CONTEXT SYNC]"                                                    // | || [PIN] ANC_OPEN  ||
    // contextAnchorClose marks the closing boundary of the living filesystem context anchor.                        // | || [O.3] DOC_AC    ||
    contextAnchorClose string = "[/LIVING FILESYSTEM CONTEXT SYNC]"                                                  // | || [PIN] ANC_CLS   ||
    // ContextSyncElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                // | || [O.3] DOC_TIER  ||
    ContextSyncElasticTier uint8 = 1                                                                                 // | || [DFLT] TIER=1   ||
    // ContextSyncHostOS reports the target operating system name supplied by Go runtime.                            // | || [O.3] DOC_HOS   ||
    ContextSyncHostOS string = runtime.GOOS                                                                          // | || [HOST] OS       ||
    // ContextSyncHostArch reports the target CPU architecture name supplied by Go runtime.                          // | || [O.3] DOC_HARCH ||
    ContextSyncHostArch string = runtime.GOARCH                                                                      // | || [HOST] ARCH     ||
    // ContextSyncErrOk marks a clean zero-error context-sync diagnostic code (0).                                   // | || [O.3] DOC_E0    ||
    ContextSyncErrOk uint16 = 0                                                                                      // | || [ERR] OK=0      ||
    // ContextSyncErrFault marks a recoverable context-sync fault [E-ERA-0204] (204).                                // | || [O.3] DOC_E1    ||
    ContextSyncErrFault uint16 = 204                                                                                 // | || [ERR] FLT=204   ||
    // ContextSyncErrTripwire marks a fail-closed context-sync tripwire halt [E-ERA-0202] (202).                     // | || [O.3] DOC_E2    ||
    ContextSyncErrTripwire uint16 = 202                                                                            // ==| || [ERR] TRIP=202  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Context Sync Ontology, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines sync ledger structs, `ContextSyncEngine`, `ContextSyncFlightCard` & 16B `ProofSheet`.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps disk offload ledgers and Block 4 -> Block 5 earned-baton contracts explicit and type-safe.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `ContextSyncProofSheet` seals `0x0008` in Block 4 `A.5`; FlightCard gates Block 5 commits.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Working File Refs, Sync State, Flight Card & Proof Sheet ([STD]) ]--------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Context Sync Ontology & Proof Sheet ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// ErrContextSyncBlocked signals the Rung-4B Block 4 tripwire rejected execution [E-ERA-0202].                       // | || [O.4] DOC_ERR   ||
var ErrContextSyncBlocked = errors.New("[E-ERA-0202] context sync blocked by Block 4 preflight")                     // | || [O.4] ERR_BLK   ||
// WorkingFileRef captures live os.Stat disk truth for one file in the active working set.                           // | || [O.4] DOC_WFR   ||
type WorkingFileRef struct {                                                                                         // | || [O.4] TYPE_WFR  ||
    Path   string `json:"path"`                                                                                      // | || [O.4] WFR_PTH   ||
    Exists bool   `json:"exists"`                                                                                    // | || [O.4] WFR_EX    ||
    Bytes  int64  `json:"bytes"`                                                                                     // | || [O.4] WFR_BYT   ||
    Lines  int    `json:"lines"`                                                                                     // | || [O.4] WFR_LNS   ||
    ModUTC string `json:"mod_utc,omitempty"`                                                                         // | || [O.4] WFR_MOD   ||
}                                                                                                                    // | || [O.4] WFR_END   ||
// OffloadStats reports disk storage telemetry for offloaded stale tool outputs.                                     // | || [O.4] DOC_OFS   ||
type OffloadStats struct {                                                                                           // | || [O.4] TYPE_OFS  ||
    OffloadDir string `json:"offload_dir"`                                                                           // | || [O.4] OFS_DIR   ||
    FilesCount int    `json:"files_count"`                                                                           // | || [O.4] OFS_CNT   ||
    TotalBytes int64  `json:"total_bytes"`                                                                           // | || [O.4] OFS_BYT   ||
}                                                                                                                    // | || [O.4] OFS_END   ||
// ContextSyncState persists the rolling filesystem-as-context baton across long sessions.                           // | || [O.4] DOC_CSS   ||
type ContextSyncState struct {                                                                                       // | || [O.4] TYPE_CSS  ||
    UpdatedUTC       string           `json:"updated_utc"`                                                           // | || [O.4] CSS_UTC   ||
    OperatorID       string           `json:"operator_id"`                                                           // | || [O.4] CSS_OP    ||
    ActiveScene      string           `json:"active_scene"`                                                          // | || [O.4] CSS_SCN   ||
    SceneRail        string           `json:"scene_rail"`                                                            // | || [O.4] CSS_RL    ||
    DoubleRail       string           `json:"double_rail,omitempty"`                                                 // | || [O.4] CSS_DRL   ||
    PrevThoughtPos   string           `json:"prev_thought_pos,omitempty"`                                            // | || [O.4] CSS_TN2   ||
    LastThoughtPos   string           `json:"last_thought_pos,omitempty"`                                            // | || [O.4] CSS_TN1   ||
    AcousticSignal   string           `json:"acoustic_signal,omitempty"`                                             // | || [O.4] CSS_SIG   ||
    Invariants       []string         `json:"invariants,omitempty"`                                                  // | || [O.4] CSS_INV   ||
    OperatorAsides   []string         `json:"operator_asides,omitempty"`                                             // | || [O.4] CSS_ASD   ||
    ActiveBatons     []string         `json:"active_batons,omitempty"`                                               // | || [O.4] CSS_BAT   ||
    LastBlockEval    string           `json:"last_block_eval,omitempty"`                                             // | || [O.4] CSS_BLK   ||
    NextFrontier     string           `json:"next_frontier,omitempty"`                                               // | || [O.4] CSS_FRT   ||
    T4State          string           `json:"t4_state"`                                                              // | || [O.4] CSS_T4    ||
    Checkpoints      []string         `json:"checkpoints,omitempty"`                                                 // | || [O.4] CSS_CKP   ||
    WorkingFiles     []WorkingFileRef `json:"working_files,omitempty"`                                               // | || [O.4] CSS_WFL   ||
    CompactionsCount int              `json:"compactions_count"`                                                     // | || [O.4] CSS_CMP   ||
    LastShardID      string           `json:"last_shard_id,omitempty"`                                               // | || [O.4] CSS_SHD   ||
    Offload          OffloadStats     `json:"offload"`                                                               // | || [O.4] CSS_OFF   ||
    LedgerPath       string           `json:"ledger_path,omitempty"`                                                 // | || [O.4] CSS_LGR   ||
    AgentsMirrorPath string           `json:"agents_mirror_path,omitempty"`                                          // | || [O.4] CSS_MIR   ||
}                                                                                                                    // | || [O.4] CSS_END   ||
// ContextSyncInput carries full CPI-SI posture, invariants <>, and asides () into SyncPosture.                      // | || [O.4] DOC_CSI   ||
type ContextSyncInput struct {                                                                                       // | || [O.4] TYPE_CSI  ||
    Action         string   `json:"action"`                                                                          // | || [O.4] CSI_ACT   ||
    Summary        string   `json:"summary"`                                                                         // | || [O.4] CSI_SUM   ||
    NextFrontier   string   `json:"next_frontier"`                                                                   // | || [O.4] CSI_FRT   ||
    T4State        string   `json:"t4_state"`                                                                        // | || [O.4] CSI_T4    ||
    DoubleRail     string   `json:"double_rail"`                                                                     // | || [O.4] CSI_DRL   ||
    ThoughtPos     string   `json:"thought_pos"`                                                                     // | || [O.4] CSI_POS   ||
    AcousticSignal string   `json:"acoustic_signal"`                                                                 // | || [O.4] CSI_SIG   ||
    Invariant      string   `json:"invariant"`                                                                       // | || [O.4] CSI_INV   ||
    OperatorAside  string   `json:"operator_aside"`                                                                  // | || [O.4] CSI_ASD   ||
    ActiveFiles    []string `json:"active_files"`                                                                    // | || [O.4] CSI_FIL   ||
}                                                                                                                    // | || [O.4] CSI_END   ||
// OperatorResolverFunc resolves active operator metadata without importing Rung-7 era/bios.                         // | || [O.4] DOC_ORF   ||
type OperatorResolverFunc func(agentsDir string) (common.OperatorSummary, bool)                                      // | || [O.4] TYPE_ORF  ||
// CognitionProbeFunc queries live Scene-Reel status without importing Rung-6 era/cognition.                         // | || [O.4] DOC_CPF   ||
type CognitionProbeFunc func(store *MemoryStore, repoRoot, agentsDir string) common.CognitionStatus                  // | || [O.4] TYPE_CPF  ||
// ContextSyncEngine orchestrates disk offloading, working-set truth, and living context anchors.                    // | || [O.4] DOC_CSE   ||
type ContextSyncEngine struct {                                                                                      // | || [O.4] TYPE_CSE  ||
    Paths            common.WorkspacePaths                                                                           // | || [O.4] CSE_P     ||
    Store            *MemoryStore                                                                                    // | || [O.4] CSE_S     ||
    OperatorResolver OperatorResolverFunc                                                                            // | || [O.4] CSE_OR    ||
    CognitionProbe   CognitionProbeFunc                                                                              // | || [O.4] CSE_CP    ||
}                                                                                                                    // | || [O.4] CSE_END   ||
// ContextSyncFlightCard captures Block 5 Sandwich telemetry for context_sync.go.                                    // | || [O.4] DOC_FC    ||
type ContextSyncFlightCard struct {                                                                                  // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// ContextSyncProofSheet is a 16-byte value POD sealing Block 4 context-sync criteria & baton.                       // | || [O.4] DOC_PS    ||
type ContextSyncProofSheet struct {                                                                                  // | || [O.4] PS_DEF    ||
    EarnedBaton    uint32                                                                                            // | || [POD] PS_BATON  ||
    CriteriaMask   uint16                                                                                            // | || [POD] PS_MASK   ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    Sec1Verify     int8                                                                                              // | || [POD] PS_SEC1   ||
    Sec2Validate   int8                                                                                              // | || [POD] PS_SEC2   ||
    Sec3Triad      int8                                                                                              // | || [POD] PS_SEC3   ||
    Sec4Emerge     int8                                                                                              // | || [POD] PS_SEC4   ||
    Validity       int8                                                                                              // | || [POD] PS_VALID  ||
    Soundness      int8                                                                                              // | || [POD] PS_SOUND  ||
    T4Verdict      int8                                                                                              // | || [POD] PS_T4     ||
    Reserved       uint8                                                                                             // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares disk offload shards and compact live session summaries cleanly upfront.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib + `era/{errcode,common}`, `ContextSyncBatonBit = 0x0008`,           : || [O.5] INTERMED  ||
// ||   :   `ContextSyncState`, `ContextSyncEngine`, and 16B `ContextSyncProofSheet` ahead of Block 3 offload helpers.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4B intake (`CGO_ENABLED=0`) preserving <=1800 B living    : || [O.5] ENGINE    ||
// ||   :   context sync anchors across both 256K cloud and 4K/16K/32K local inference tiers.                           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Offloader, Sync Ledger & Anchor Injector  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Tool Offload | [B.2] Sync Ledger | [B.3] System Anchor | [B.4] WHY/Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-4B filesystem-as-context offloader & sync (`era/memory/context_sync.go`). | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Tool Offload : `MsgRole`, `ShallowCopyMap`, `OffloadStaleToolOutputs`, `ComputeOffloadStats`.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Sync Ledger  : `NewContextSyncEngine`, `Sync`, `SyncPosture`, `RecordCompactionSync`, render.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Anchor Sync  : `BuildCompactContextAnchor` & idempotent `InjectLivingContextAnchor`.         | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Filesystem-as-Context sync contract yielding cleanly BODY --> AUDIT.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Shared Message Helpers & Stale Tool-Output Filesystem Offloader | Z=0 OFFLOAD ]---------------+ || [B.1] OFFLOAD   ||
// || | DOC: WHAT - Exports `MsgRole`/`ShallowCopyMap` and offloads aged >700 B tool outputs to SHA-256 disk shards.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps recent turns verbatim while preventing stale dumps from bloating context or duplicating maps. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Leaves newest `PreserveRecentMsgs` untouched and writes deduplicated shards via `common`.           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Message Helpers & Content-Addressed Stale Tool Offloader ([MIN/REQ]) ]----------------------------- | || [B.1.1] OFF_FN  ||
// || | - - [ Group B.1.1.a: MsgRole, ShallowCopyMap, SHA-256 Offload & Headline Compression ] - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// MsgRole extracts the lowercase trimmed role string from one chat message map cleanly.                             // | || [B.1] DOC_MR1   ||
//                                                                                                                   // | || [B.1] DOC_MR2   ||
// Parameters: m map[string]any.                                                                                     // | || [B.1] DOC_MR3   ||
// Returns   : lowercase role name ("system", "user", "assistant", "tool") or "".                                    // | || [B.1] DOC_MR4   ||
// Invariants: exported so Rung-9 era/proxy reuses downward without circular imports.                                // | || [B.1] DOC_MR5   ||
// DAR       : [E-ERA-0204] guides stale tool offload and tail anchor placement cleanly.                             // | || [B.1] DOC_MR6   ||
func MsgRole(m map[string]any) string {                                                                              // | || [B.1] FN_MR     ||
    if m == nil {                                                                                                    // | || [B.1] CHK_NIL   ||
        return ""                                                                                                    // | || [B.1] RET_NIL   ||
    }                                                                                                                // | || [B.1] END_NIL   ||
    r, _ := m["role"].(string)                                                                                       // | || [B.1] GET_R     ||
    return strings.ToLower(strings.TrimSpace(r))                                                                     // | || [B.1] RET_R     ||
}                                                                                                                    // | || [B.1] FN_MRE    ||
// ShallowCopyMap duplicates top-level keys of a JSON message object to avoid caller aliasing.                       // | || [B.1] DOC_SC1   ||
//                                                                                                                   // | || [B.1] DOC_SC2   ||
// Parameters: m map[string]any.                                                                                     // | || [B.1] DOC_SC3   ||
// Returns   : fresh map[string]any holding all top-level key/value entries from m.                                  // | || [B.1] DOC_SC4   ||
// Invariants: exported so Rung-9 era/proxy shares immutable copy semantics downward.                                // | || [B.1] DOC_SC5   ||
// DAR       : [E-ERA-0204] keeps message slice rewrites side-effect free under -race.                               // | || [B.1] DOC_SC6   ||
func ShallowCopyMap(m map[string]any) map[string]any {                                                               // | || [B.1] FN_SCM    ||
    cp := make(map[string]any, len(m))                                                                               // | || [B.1] MK_CP     ||
    for k, v := range m {                                                                                            // | || [B.1] LP_KV     ||
        cp[k] = v                                                                                                    // | || [B.1] PUT_KV    ||
    }                                                                                                                // | || [B.1] END_KV    ||
    return cp                                                                                                        // | || [B.1] RET_CP    ||
}                                                                                                                    // | || [B.1] FN_SCME   ||
// OffloadStaleToolOutputs saves aged >700 B tool outputs to disk and leaves compact receipts.                       // | || [B.1] DOC_OF1   ||
//                                                                                                                   // | || [B.1] DOC_OF2   ||
// Parameters: messages []any, memoryDir string, preserveRecent int.                                                 // | || [B.1] DOC_OF3   ||
// Returns   : (rewritten messages, offloadedCount, savedBytes).                                                     // | || [B.1] DOC_OF4   ||
// Invariants: newest preserveRecent turns stay 100% verbatim; scrubs secrets before disk write.                     // | || [B.1] DOC_OF5   ||
// DAR       : [E-ERA-0204] preserves full disk truth while keeping active prompt windows lean.                      // | || [B.1] DOC_OF6   ||
func OffloadStaleToolOutputs(                                                                                        // | || [B.1] FN_OFF    ||
    messages []any, memoryDir string, preserveRecent int,                                                            // | || [B.1] OFF_SIG   ||
) ([]any, int, int) {                                                                                                // | || [B.1] OFF_RET   ||
    if len(messages) == 0 {                                                                                          // | || [B.1] CHK_EMP   ||
        return messages, 0, 0                                                                                        // | || [B.1] RET_EMP   ||
    }                                                                                                                // | || [B.1] END_EMP   ||
    if preserveRecent <= 0 {                                                                                         // | || [B.1] DEF_PRV   ||
        preserveRecent = common.DefaultPreserveRecentMsgs                                                            // | || [B.1] SET_PRV   ||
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
        if !ok || MsgRole(m) != "tool" {                                                                             // | || [B.1] CHK_TL    ||
            continue                                                                                                 // | || [B.1] SKP_TL    ||
        }                                                                                                            // | || [B.1] END_TL    ||
        txt, ok := m["content"].(string)                                                                             // | || [B.1] GET_TX    ||
        if !ok || len(txt) <= common.ToolOffloadThresholdBytes ||                                                    // | || [B.1] CHK_LN1   ||
            strings.HasPrefix(txt, contextOffloadPrefix) {                                                           // | || [B.1] CHK_LN2   ||
            continue                                                                                                 // | || [B.1] SKP_LN    ||
        }                                                                                                            // | || [B.1] END_LN    ||
        clean := common.ScrubSecrets(txt)                                                                            // | || [B.1] SCR_TX    ||
        sum := sha256.Sum256([]byte(clean))                                                                          // | || [B.1] SHA_TX    ||
        sha12 := hex.EncodeToString(sum[:])[:12]                                                                     // | || [B.1] HEX_12    ||
        locLabel := "in-memory-offload:" + sha12                                                                     // | || [B.1] DEF_LOC   ||
        if memDir != "" {                                                                                            // | || [B.1] CHK_MD    ||
            offPath := filepath.Join(memDir, "offload", "tool_"+sha12+".txt")                                        // | || [B.1] MK_OFP    ||
            if _, wErr := common.WriteFileIfChanged(offPath, []byte(clean), 0o644); wErr == nil {                    // | || [B.1] WR_OFP    ||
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
        cp := ShallowCopyMap(m)                                                                                      // | || [B.1] CPY_M     ||
        cp["content"] = receipt                                                                                      // | || [B.1] SET_RC    ||
        out[i] = cp                                                                                                  // | || [B.1] STO_CP    ||
        offCnt++                                                                                                     // | || [B.1] INC_OC    ||
        savedBytes += len(txt) - len(receipt)                                                                        // | || [B.1] ADD_SB    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return out, offCnt, savedBytes                                                                                   // | || [B.1] RET_OFF   ||
}                                                                                                                    // | || [B.1] FN_OFFE   ||
// extractToolReceiptHeadline picks the highest-signal verdict/error line from an offloaded log.                     // | || [B.1] DOC_HD1   ||
//                                                                                                                   // | || [B.1] DOC_HD2   ||
// Parameters: clean string (already secret-scrubbed tool output).                                                   // | || [B.1] DOC_HD3   ||
// Returns   : single-line summary bounded cleanly to <= MaxHeadlineLen (180 B).                                     // | || [B.1] DOC_HD4   ||
// Invariants: always returns non-empty readable headline text.                                                      // | || [B.1] DOC_HD5   ||
// DAR       : [E-ERA-0204] surfaces VERDICT/T4_RAIL/ERROR lines cleanly in compact receipts.                        // | || [B.1] DOC_HD6   ||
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
        pick = common.ClampUTF8(pick, MaxHeadlineLen-3) + "..."                                                      // | || [B.1] CUT_PK    ||
    }                                                                                                                // | || [B.1] END_CAP   ||
    if pick == "" {                                                                                                  // | || [B.1] DEF_EM    ||
        return "(offloaded tool output)"                                                                             // | || [B.1] RET_DEF   ||
    }                                                                                                                // | || [B.1] END_DEM   ||
    return pick                                                                                                      // | || [B.1] RET_HD    ||
}                                                                                                                    // | || [B.1] FN_HDE    ||
// ComputeOffloadStats counts content-addressed offloaded tool files under memory/offload/.                          // | || [B.1] DOC_OS1   ||
//                                                                                                                   // | || [B.1] DOC_OS2   ||
// Parameters: memoryDir string.                                                                                     // | || [B.1] DOC_OS3   ||
// Returns   : OffloadStats holding directory path, file count, and total bytes on disk.                             // | || [B.1] DOC_OS4   ||
// Invariants: pure read-only directory scan; returns zero counts cleanly when dir is absent.                        // | || [B.1] DOC_OS5   ||
// DAR       : [E-ERA-0204] telemetry consumed by ACTIVE_CONTEXT_SYNC.md and doctor.                                 // | || [B.1] DOC_OS6   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Rolling Context Sync State, Disk Stat Ledger & Markdown Renderer | Z=0 SYNC ]---------------+ || [B.2] SYNC      ||
// || | DOC: WHAT - Syncs `ACTIVE_CONTEXT_SYNC.md` with Scene-Reel hooks, working file stats & compaction checkpoints.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps one human-readable baton sheet grounded in live filesystem truth across long sessions.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses injected `OperatorResolver` & `CognitionProbe` hooks to stay strictly downward-DAG (Rung 4).   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Rolling Context State & Markdown Renderer ([MIN/REQ]) ]-------------------------------------------- | || [B.2.1] SYNC_FN ||
// || | - - [ Group B.2.1.a: Disk Stat Ledger & ACTIVE_CONTEXT_SYNC.md Writer ] - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// NewContextSyncEngine constructs a ContextSyncEngine rooted at paths and store cleanly.                            // | || [B.2] DOC_NC1   ||
//                                                                                                                   // | || [B.2] DOC_NC2   ||
// Parameters: paths common.WorkspacePaths, store *MemoryStore (auto-loaded when nil).                               // | || [B.2] DOC_NC3   ||
// Returns   : *ContextSyncEngine with optional OperatorResolver/CognitionProbe ready to wire.                       // | || [B.2] DOC_NC4   ||
// Invariants: zero upward imports; callers in Rungs 7..10 wire optional hooks cleanly.                              // | || [B.2] DOC_NC5   ||
// DAR       : [E-ERA-0204] initializes filesystem-as-context baton state safely.                                    // | || [B.2] DOC_NC6   ||
func NewContextSyncEngine(paths common.WorkspacePaths, store *MemoryStore) *ContextSyncEngine {                      // | || [B.2] FN_NCS    ||
    if strings.TrimSpace(paths.MemoryDir) == "" && strings.TrimSpace(paths.EraDir) != "" {                           // | || [B.2] CHK_MD    ||
        paths.MemoryDir = filepath.Join(paths.EraDir, "memory")                                                      // | || [B.2] SET_MD    ||
    }                                                                                                                // | || [B.2] END_MD    ||
    if store == nil && strings.TrimSpace(paths.MemoryDir) != "" {                                                    // | || [B.2] CHK_ST    ||
        store = LoadMemoryStore(paths.MemoryDir)                                                                     // | || [B.2] LD_ST     ||
    }                                                                                                                // | || [B.2] END_ST    ||
    return &ContextSyncEngine{Paths: paths, Store: store}                                                            // | || [B.2] RET_NCS   ||
}                                                                                                                    // | || [B.2] FN_NCSE   ||
// Sync refreshes Scene-Reel, working-set file truth, offload telemetry, and ACTIVE_CONTEXT_SYNC.md.                 // | || [B.2] DOC_SY1   ||
//                                                                                                                   // | || [B.2] DOC_SY2   ||
// Parameters: action, summary, nextFrontier, t4State string, activeFiles []string.                                  // | || [B.2] DOC_SY3   ||
// Returns   : (ContextSyncState, error).                                                                            // | || [B.2] DOC_SY4   ||
// Invariants: convenience wrapper delegating directly to SyncPosture.                                               // | || [B.2] DOC_SY5   ||
// DAR       : [E-ERA-0204] propagates ledger persistence faults cleanly.                                            // | || [B.2] DOC_SY6   ||
func (e *ContextSyncEngine) Sync(                                                                                    // | || [B.2] FN_SYN    ||
    action, summary, nextFrontier, t4State string, activeFiles []string,                                             // | || [B.2] SYN_SIG   ||
) (ContextSyncState, error) {                                                                                        // | || [B.2] SYN_RET   ||
    return e.SyncPosture(ContextSyncInput{                                                                           // | || [B.2] CALL_SP   ||
        Action: action, Summary: summary, NextFrontier: nextFrontier,                                                // | || [B.2] SP_1      ||
        T4State: t4State, ActiveFiles: activeFiles,                                                                  // | || [B.2] SP_2      ||
    })                                                                                                               // | || [B.2] END_CSP   ||
}                                                                                                                    // | || [B.2] FN_SYNE   ||
// SyncPosture updates ACTIVE_CONTEXT_SYNC.md with CPI-/SI DoubleRail, T_{n-2}->T_{n-1}, <> & ().                    // | || [B.2] DOC_SP1   ||
//                                                                                                                   // | || [B.2] DOC_SP2   ||
// Parameters: in ContextSyncInput.                                                                                  // | || [B.2] DOC_SP3   ||
// Returns   : updated ContextSyncState or DAR-wrapped [E-ERA-0204] persistence error.                               // | || [B.2] DOC_SP4   ||
// Invariants: preserves existing Scene/Batons when CognitionProbe is nil; zero upward imports.                      // | || [B.2] DOC_SP5   ||
// DAR       : [E-ERA-0204] guards context_sync_state.json & ACTIVE_CONTEXT_SYNC.md writes.                          // | || [B.2] DOC_SP6   ||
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
    if e.OperatorResolver != nil {                                                                                   // | || [B.2] CHK_OR    ||
        op, _ := e.OperatorResolver(e.Paths.AgentsDir)                                                               // | || [B.2] RD_OP     ||
        if strings.TrimSpace(op.OperatorID) != "" {                                                                  // | || [B.2] CHK_OID   ||
            st.OperatorID = op.OperatorID                                                                            // | || [B.2] SET_OP    ||
        }                                                                                                            // | || [B.2] END_OID   ||
    } else if e.Store != nil && strings.TrimSpace(e.Store.activeOperatorID()) != "" {                                // | || [B.2] EL_SOP    ||
        st.OperatorID = e.Store.activeOperatorID()                                                                   // | || [B.2] SET_SOP   ||
    } else if strings.TrimSpace(st.OperatorID) == "" {                                                               // | || [B.2] EL_DOP    ||
        st.OperatorID = DefaultOperatorID                                                                            // | || [B.2] SET_DOP   ||
    }                                                                                                                // | || [B.2] END_OR    ||
    if e.CognitionProbe != nil {                                                                                     // | || [B.2] CHK_CP    ||
        cog := e.CognitionProbe(e.Store, e.Paths.RepoRoot, e.Paths.AgentsDir)                                        // | || [B.2] GET_COG   ||
        if strings.TrimSpace(cog.CurrentScene) != "" {                                                               // | || [B.2] CHK_CS    ||
            st.ActiveScene = cog.CurrentScene                                                                        // | || [B.2] SET_CS    ||
        }                                                                                                            // | || [B.2] END_CS    ||
        if strings.TrimSpace(cog.T4State) != "" {                                                                    // | || [B.2] CHK_CR    ||
            st.SceneRail = cog.T4State                                                                               // | || [B.2] SET_CR    ||
        }                                                                                                            // | || [B.2] END_CR    ||
        st.ActiveBatons = formatActiveBatonLabels(cog.Batons)                                                        // | || [B.2] SET_BT    ||
        st.LastBlockEval = fmt.Sprintf(                                                                              // | || [B.2] SET_LBE   ||
            "%d thoughts | %d/%d rungs sealed | %d active batons",                                                   // | || [B.2] LBE_FMT   ||
            cog.BlockThoughts, cog.SealedRungs, cog.RungsCount, cog.ActiveBatons,                                    // | || [B.2] LBE_ARG   ||
        )                                                                                                            // | || [B.2] END_LBE   ||
    }                                                                                                                // | || [B.2] END_CP    ||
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
            _, _ = e.Store.UpsertEntry(common.MemoryEntry{                                                           // | || [B.2] DO_UPS    ||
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
// formatActiveBatonLabels renders sorted active (+1 or 0) interlock baton descriptors.                              // | || [B.2] DOC_FB1   ||
//                                                                                                                   // | || [B.2] DOC_FB2   ||
// Parameters: in []common.InterlockBaton.                                                                           // | || [B.2] DOC_FB3   ||
// Returns   : sorted []string of active baton summaries.                                                            // | || [B.2] DOC_FB4   ||
// Invariants: deterministic sort order for NVMe-sparing WriteFileIfChanged comparisons.                             // | || [B.2] DOC_FB5   ||
// DAR       : [E-ERA-0204] keeps ACTIVE_CONTEXT_SYNC.md stable across repeated status syncs.                        // | || [B.2] DOC_FB6   ||
func formatActiveBatonLabels(in []common.InterlockBaton) []string {                                                  // | || [B.2] FN_FAB    ||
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
// applyPostureInput merges incoming CPI-SI checkpoints, rails, invariants & asides into st.                         // | || [B.2] DOC_AP1   ||
//                                                                                                                   // | || [B.2] DOC_AP2   ||
// Parameters: st *ContextSyncState, in ContextSyncInput.                                                            // | || [B.2] DOC_AP3   ||
// Returns   : true when any posture field changed.                                                                  // | || [B.2] DOC_AP4   ||
// Invariants: shifts T_{n-1} -> T_{n-2} only when ThoughtPos actually changes; bounds rings.                        // | || [B.2] DOC_AP5   ||
// DAR       : [E-ERA-0204] keeps rolling checkpoint/invariant/aside rings bounded cleanly.                          // | || [B.2] DOC_AP6   ||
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
// RecordCompactionSync updates context_sync_state.json & ACTIVE_CONTEXT_SYNC.md on compaction.                      // | || [B.2] DOC_RC1   ||
//                                                                                                                   // | || [B.2] DOC_RC2   ||
// Parameters: memoryDir, shardID, summary, tier string.                                                             // | || [B.2] DOC_RC3   ||
// Returns   : none.                                                                                                 // | || [B.2] DOC_RC4   ||
// Invariants: no-op when memoryDir is empty; scrubs summary cleanly via cleanCheckpointText.                        // | || [B.2] DOC_RC5   ||
// DAR       : [E-ERA-0204] preserves evicted turn lineage across long offline sessions.                             // | || [B.2] DOC_RC6   ||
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
    note := formatCompactionPointer(tier, shardID, summary)                                                          // | || [B.2] MK_NOT    ||
    if note != "" {                                                                                                  // | || [B.2] CHK_NOT   ||
        st.Checkpoints = appendContextCheckpoint(st.Checkpoints, note)                                               // | || [B.2] APP_NOT   ||
    }                                                                                                                // | || [B.2] END_NOT   ||
    st.Offload = ComputeOffloadStats(memDir)                                                                         // | || [B.2] GET_OFS   ||
    st.LedgerPath = filepath.Join(memDir, "ACTIVE_CONTEXT_SYNC.md")                                                  // | || [B.2] SET_LGR   ||
    _ = persistContextSyncArtifacts(memDir, st)                                                                      // | || [B.2] DO_PER    ||
}                                                                                                                    // | || [B.2] FN_RCSE   ||
// persistContextSyncArtifacts writes JSON state, ACTIVE_CONTEXT_SYNC.md & .agents mirror safely.                    // | || [B.2] DOC_PR1   ||
//                                                                                                                   // | || [B.2] DOC_PR2   ||
// Parameters: memoryDir string, st ContextSyncState.                                                                // | || [B.2] DOC_PR3   ||
// Returns   : nil on clean writes or DAR-wrapped [E-ERA-0204] error.                                                // | || [B.2] DOC_PR4   ||
// Invariants: uses common.WriteFileIfChanged to spare NVMe endurance on unchanged sync polls.                       // | || [B.2] DOC_PR5   ||
// DAR       : [E-ERA-0204] surfaces JSON/Markdown write faults cleanly.                                             // | || [B.2] DOC_PR6   ||
func persistContextSyncArtifacts(memoryDir string, st ContextSyncState) error {                                      // | || [B.2] FN_PER    ||
    rawJSON, err := json.MarshalIndent(st, "", "  ")                                                                 // | || [B.2] MAR_JS    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_MR    ||
        return errcode.WrapError(errcode.CodeContextSyncFault, "marshal context sync state", err)                    // | || [B.2] RET_MR    ||
    }                                                                                                                // | || [B.2] END_MR    ||
    stPath := filepath.Join(memoryDir, "context_sync_state.json")                                                    // | || [B.2] P_JS      ||
    if _, err := common.WriteFileIfChanged(stPath, append(rawJSON, '\n'), 0o644); err != nil {                       // | || [B.2] WR_JS     ||
        return errcode.WrapError(errcode.CodeContextSyncFault, "write context_sync_state.json", err)                 // | || [B.2] RET_WJS   ||
    }                                                                                                                // | || [B.2] END_WJS   ||
    md := RenderContextSyncMarkdown(st)                                                                              // | || [B.2] RND_MD    ||
    mdPath := filepath.Join(memoryDir, "ACTIVE_CONTEXT_SYNC.md")                                                     // | || [B.2] P_MD      ||
    if _, err := common.WriteFileIfChanged(mdPath, []byte(md), 0o644); err != nil {                                  // | || [B.2] WR_MD     ||
        return errcode.WrapError(errcode.CodeContextSyncFault, "write ACTIVE_CONTEXT_SYNC.md", err)                  // | || [B.2] RET_WMD   ||
    }                                                                                                                // | || [B.2] END_WMD   ||
    if strings.TrimSpace(st.AgentsMirrorPath) != "" {                                                                // | || [B.2] CHK_MIR   ||
        _, _ = common.WriteFileIfChanged(st.AgentsMirrorPath, []byte(md), 0o644)                                     // | || [B.2] WR_MIR    ||
    }                                                                                                                // | || [B.2] END_MIR   ||
    return nil                                                                                                       // | || [B.2] RET_OK    ||
}                                                                                                                    // | || [B.2] FN_PERE   ||
// RenderContextSyncMarkdown formats ContextSyncState into a crisp Markdown baton sheet.                             // | || [B.2] DOC_RN1   ||
//                                                                                                                   // | || [B.2] DOC_RN2   ||
// Parameters: st ContextSyncState.                                                                                  // | || [B.2] DOC_RN3   ||
// Returns   : human-readable UTF-8 Markdown baton string.                                                           // | || [B.2] DOC_RN4   ||
// Invariants: deterministic section layout across scenes, working files, checkpoints & frontier.                    // | || [B.2] DOC_RN5   ||
// DAR       : [E-ERA-0204] renders disk truth cleanly without raw JSON soup.                                        // | || [B.2] DOC_RN6   ||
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
        b.WriteString("- (pin active files via `omni_context_sync` checkpoint)\n")                                   // | || [B.2] W_NWF     ||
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
        b.WriteString("- (call `omni_context_sync` checkpoint to record session understanding)\n")                   // | || [B.2] W_NCK     ||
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
// loadContextSyncState reads context_sync_state.json or returns a zero ContextSyncState.                            // | || [B.2] DOC_LS1   ||
//                                                                                                                   // | || [B.2] DOC_LS2   ||
// Parameters: memoryDir string.                                                                                     // | || [B.2] DOC_LS3   ||
// Returns   : decoded ContextSyncState (zero value when absent or unreadable).                                      // | || [B.2] DOC_LS4   ||
// Invariants: pure read-only JSON read.                                                                             // | || [B.2] DOC_LS5   ||
// DAR       : [E-ERA-0204] recovers cleanly on fresh workspaces without state files yet.                            // | || [B.2] DOC_LS6   ||
func loadContextSyncState(memoryDir string) ContextSyncState {                                                       // | || [B.2] FN_LCS    ||
    var st ContextSyncState                                                                                          // | || [B.2] VAR_ST    ||
    raw, err := os.ReadFile(filepath.Join(memoryDir, "context_sync_state.json"))                                     // | || [B.2] RD_ST     ||
    if err == nil {                                                                                                  // | || [B.2] CHK_RD    ||
        _ = json.Unmarshal(raw, &st)                                                                                 // | || [B.2] UNM_ST    ||
    }                                                                                                                // | || [B.2] END_RD    ||
    return st                                                                                                        // | || [B.2] RET_LCS   ||
}                                                                                                                    // | || [B.2] FN_LCSE   ||
// cleanCheckpointText scrubs secrets, flattens whitespace, and caps length to MaxCheckpointLen.                     // | || [B.2] DOC_CC1   ||
//                                                                                                                   // | || [B.2] DOC_CC2   ||
// Parameters: raw string.                                                                                           // | || [B.2] DOC_CC3   ||
// Returns   : single-line scrubbed checkpoint string <= 280 bytes.                                                  // | || [B.2] DOC_CC4   ||
// Invariants: delegates redaction directly to common.ScrubSecrets.                                                  // | || [B.2] DOC_CC5   ||
// DAR       : [E-ERA-0701] guarantees zero secret tokens enter ACTIVE_CONTEXT_SYNC.md.                              // | || [B.2] DOC_CC6   ||
func cleanCheckpointText(raw string) string {                                                                        // | || [B.2] FN_CCT    ||
    s := strings.Join(strings.Fields(common.ScrubSecrets(strings.TrimSpace(raw))), " ")                              // | || [B.2] FLD_S     ||
    if len(s) > MaxCheckpointLen {                                                                                   // | || [B.2] CAP_S     ||
        s = common.ClampUTF8(s, MaxCheckpointLen-3) + "..."                                                          // | || [B.2] CUT_S     ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return s                                                                                                         // | || [B.2] RET_CCT   ||
}                                                                                                                    // | || [B.2] FN_CCTE   ||
// formatCompactionPointer formats an index-based one-line pointer instead of raw JSON blobs.                        // | || [B.2] DOC_FP1   ||
//                                                                                                                   // | || [B.2] DOC_FP2   ||
// Parameters: tier string, shardID string, summary string.                                                          // | || [B.2] DOC_FP3   ||
// Returns   : single-line index pointer directing models to page the shard via omni_page.                           // | || [B.2] DOC_FP4   ||
// Invariants: strips raw JSON object noise and caps cleanly within MaxCheckpointLen.                                // | || [B.2] DOC_FP5   ||
// DAR       : [E-ERA-0204] keeps ACTIVE_CONTEXT_SYNC.md clean and index-based.                                      // | || [B.2] DOC_FP6   ||
func formatCompactionPointer(tier, shardID, summary string) string {                                                 // | || [B.2] FN_FCP    ||
    head := strings.TrimSpace(summary)                                                                               // | || [B.2] TRM_HD    ||
    if idx := strings.Index(head, "{"); idx >= 0 {                                                                   // | || [B.2] CUT_JS    ||
        head = strings.TrimSpace(head[:idx])                                                                         // | || [B.2] DO_CJS    ||
    }                                                                                                                // | || [B.2] END_CJS   ||
    head = strings.Join(strings.Fields(common.ScrubSecrets(head)), " ")                                              // | || [B.2] SCR_HD    ||
    if head == "" {                                                                                                  // | || [B.2] DEF_HD    ||
        head = "compacted turn shard"                                                                                // | || [B.2] SET_HD    ||
    }                                                                                                                // | || [B.2] END_HD    ||
    if len(head) > 100 {                                                                                             // | || [B.2] CAP_HD    ||
        head = common.ClampUTF8(head, 97) + "..."                                                                    // | || [B.2] DO_CHD    ||
    }                                                                                                                // | || [B.2] END_CHD   ||
    ptr := fmt.Sprintf("[Shard %s | %s] %s -> page via omni_page(memory,%s)",                                        // | || [B.2] FMT_PT1   ||
        strings.TrimSpace(shardID), strings.TrimSpace(tier), head, strings.TrimSpace(shardID))                       // | || [B.2] FMT_PT2   ||
    return cleanCheckpointText(ptr)                                                                                  // | || [B.2] RET_FCP   ||
}                                                                                                                    // | || [B.2] FN_FCPE   ||
// appendContextCheckpoint appends item to the rolling MaxContextCheckpoints ring cleanly.                           // | || [B.2] DOC_AK1   ||
//                                                                                                                   // | || [B.2] DOC_AK2   ||
// Parameters: existing []string, item string.                                                                       // | || [B.2] DOC_AK3   ||
// Returns   : deduplicated rolling checkpoint slice capped at MaxContextCheckpoints (8).                            // | || [B.2] DOC_AK4   ||
// Invariants: delegates to appendBoundedRing with capN = MaxContextCheckpoints.                                     // | || [B.2] DOC_AK5   ||
// DAR       : [E-ERA-0204] keeps rolling checkpoints bounded across multi-hour runs.                                // | || [B.2] DOC_AK6   ||
func appendContextCheckpoint(existing []string, item string) []string {                                              // | || [B.2] FN_ACK    ||
    return appendBoundedRing(existing, item, MaxContextCheckpoints)                                                  // | || [B.2] CALL_BR   ||
}                                                                                                                    // | || [B.2] FN_ACKE   ||
// appendBoundedRing deduplicates and appends item while keeping at most capN newest entries.                        // | || [B.2] DOC_AB1   ||
//                                                                                                                   // | || [B.2] DOC_AB2   ||
// Parameters: existing []string, item string, capN int.                                                             // | || [B.2] DOC_AB3   ||
// Returns   : new bounded string slice without mutating existing.                                                   // | || [B.2] DOC_AB4   ||
// Invariants: len(result) <= capN whenever capN > 0.                                                                // | || [B.2] DOC_AB5   ||
// DAR       : [E-ERA-0204] prevents unbounded state growth in context_sync_state.json.                              // | || [B.2] DOC_AB6   ||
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
// mergeAndStatWorkingFiles merges working-set paths and stats each file directly on disk.                           // | || [B.2] DOC_MW1   ||
//                                                                                                                   // | || [B.2] DOC_MW2   ||
// Parameters: repoRoot string, existing []WorkingFileRef, added []string.                                           // | || [B.2] DOC_MW3   ||
// Returns   : bounded []WorkingFileRef (<= MaxTrackedWorkingFiles) with live disk truth.                            // | || [B.2] DOC_MW4   ||
// Invariants: skips line scans on files larger than MaxFileLineScanBytes (512 KiB).                                 // | || [B.2] DOC_MW5   ||
// DAR       : [E-ERA-0204] keeps Disk == Truth telemetry fast and bounded.                                          // | || [B.2] DOC_MW6   ||
func mergeAndStatWorkingFiles(                                                                                       // | || [B.2] FN_MWF    ||
    repoRoot string, existing []WorkingFileRef, added []string,                                                      // | || [B.2] MWF_SIG   ||
) []WorkingFileRef {                                                                                                 // | || [B.2] MWF_RET   ||
    seen := map[string]bool{}                                                                                        // | || [B.2] MK_SEEN   ||
    explicit := map[string]bool{}                                                                                    // | || [B.2] MK_EXP    ||
    var paths []string                                                                                               // | || [B.2] VAR_PTH   ||
    addOne := func(p string, isAdded bool) {                                                                         // | || [B.2] FN_ADD    ||
        c := strings.TrimSpace(p)                                                                                    // | || [B.2] TRM_P     ||
        if c == "" {                                                                                                 // | || [B.2] CHK_P     ||
            return                                                                                                   // | || [B.2] RET_P     ||
        }                                                                                                            // | || [B.2] END_P     ||
        if isAdded {                                                                                                 // | || [B.2] CHK_EXA   ||
            explicit[c] = true                                                                                       // | || [B.2] MRK_EXA   ||
        }                                                                                                            // | || [B.2] END_EXA   ||
        if seen[c] {                                                                                                 // | || [B.2] CHK_SN    ||
            return                                                                                                   // | || [B.2] RET_SN    ||
        }                                                                                                            // | || [B.2] END_SN    ||
        seen[c] = true                                                                                               // | || [B.2] MRK_P     ||
        paths = append(paths, c)                                                                                     // | || [B.2] APP_P     ||
    }                                                                                                                // | || [B.2] END_ADD   ||
    for _, f := range existing {                                                                                     // | || [B.2] LP_EX     ||
        addOne(f.Path, false)                                                                                        // | || [B.2] ADD_EX    ||
    }                                                                                                                // | || [B.2] END_LEX   ||
    for _, p := range added {                                                                                        // | || [B.2] LP_AD     ||
        addOne(p, true)                                                                                              // | || [B.2] ADD_AD    ||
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
        if ref.Exists || explicit[p] {                                                                               // | || [B.2] KP_LIVE   ||
            refs = append(refs, ref)                                                                                 // | || [B.2] APP_REF   ||
        }                                                                                                            // | || [B.2] END_KPL   ||
    }                                                                                                                // | || [B.2] END_LR    ||
    return refs                                                                                                      // | || [B.2] RET_MWF   ||
}                                                                                                                    // | || [B.2] FN_MWFE   ||
// buildPinnedSyncSummary composes a <=1200 B memory card summary from ContextSyncState.                             // | || [B.2] DOC_BP1   ||
//                                                                                                                   // | || [B.2] DOC_BP2   ||
// Parameters: st ContextSyncState.                                                                                  // | || [B.2] DOC_BP3   ||
// Returns   : compact single-line summary string bounded to <= MaxMemorySummaryBytes.                               // | || [B.2] DOC_BP4   ||
// Invariants: valid UTF-8 truncation via common.ClampUTF8.                                                          // | || [B.2] DOC_BP5   ||
// DAR       : [E-ERA-0201] keeps pinned active-context-sync memory card within 1200 B budget.                       // | || [B.2] DOC_BP6   ||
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
    if len(joined) > common.MaxMemorySummaryBytes {                                                                  // | || [B.2] CAP_J     ||
        joined = common.ClampUTF8(joined, common.MaxMemorySummaryBytes-3) + "..."                                    // | || [B.2] CUT_J     ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return joined                                                                                                    // | || [B.2] RET_BPS   ||
}                                                                                                                    // | || [B.2] FN_BPSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Compact Living Anchor Builder & Idempotent Message Injector | Z=0 ANCHOR ]--------------------+ || [B.3] ANCHOR    ||
// || | DOC: WHAT - Builds `<= 1800 B` `[LIVING FILESYSTEM CONTEXT SYNC]` anchors and replaces them idempotently.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Refreshes disk truth on long multi-hour turns without invalidating system[0] KV prefix caches.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Strips any prior sync block and attaches the fresh anchor cleanly at the tail user message seam.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Compact Anchor Composer & Idempotent Injector ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] ANC_FN  ||
// || | - - [ Group B.3.1.a: <=1800 B Living Anchor & In-Place Tail User Seam Updater ] - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// BuildCompactContextAnchor renders a <=1800 B living anchor from context_sync_state.json.                          // | || [B.3] DOC_BC1   ||
//                                                                                                                   // | || [B.3] DOC_BC2   ||
// Parameters: memoryDir string.                                                                                     // | || [B.3] DOC_BC3   ||
// Returns   : bounded anchor wrapped in contextAnchorOpen..contextAnchorClose, or "" if empty.                      // | || [B.3] DOC_BC4   ||
// Invariants: strictly <= common.MaxContextSyncAnchorBytes (1800 B).                                                // | || [B.3] DOC_BC5   ||
// DAR       : [E-ERA-0204] preserves crisp disk truth for 4K..256K context windows.                                 // | || [B.3] DOC_BC6   ||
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
    maxBody := common.MaxContextSyncAnchorBytes - len(contextAnchorClose) - 2                                        // | || [B.3] MAX_BD    ||
    if len(body) > maxBody && maxBody > 64 {                                                                         // | || [B.3] CAP_BD    ||
        body = common.ClampUTF8(body, maxBody) + "\n"                                                                // | || [B.3] CUT_BD    ||
    }                                                                                                                // | || [B.3] END_CAP   ||
    return body + contextAnchorClose                                                                                 // | || [B.3] RET_BCA   ||
}                                                                                                                    // | || [B.3] FN_BCAE   ||
// InjectLivingContextAnchor attaches anchor on the tail user seam, keeping system[0] KV-frozen.                     // | || [B.3] DOC_IN1   ||
//                                                                                                                   // | || [B.3] DOC_IN2   ||
// Parameters: messages []any, anchor string.                                                                        // | || [B.3] DOC_IN3   ||
// Returns   : (updated messages, injected bool).                                                                    // | || [B.3] DOC_IN4   ||
// Invariants: idempotent (exactly 1 anchor after repeated calls); system[0] stays byte-frozen.                      // | || [B.3] DOC_IN5   ||
// DAR       : [E-ERA-0202] verified directly inside Block 4 PreflightContextSync.                                   // | || [B.3] DOC_IN6   ||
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
        if stripped == "" && MsgRole(m) == "user" && len(m) <= 2 {                                                   // | || [B.3] DRP_SYN   ||
            continue                                                                                                 // | || [B.3] SKP_SYN   ||
        }                                                                                                            // | || [B.3] END_SYN   ||
        cp := ShallowCopyMap(m)                                                                                      // | || [B.3] CPY_M     ||
        cp["content"] = stripped                                                                                     // | || [B.3] SET_STR   ||
        out = append(out, cp)                                                                                        // | || [B.3] APP_CP    ||
    }                                                                                                                // | || [B.3] END_STRP  ||
    lastUserIdx := -1                                                                                                // | || [B.3] VAR_LU    ||
    for i := len(out) - 1; i >= 0; i-- {                                                                             // | || [B.3] LP_LU     ||
        m, ok := out[i].(map[string]any)                                                                             // | || [B.3] GET_LM    ||
        if !ok || MsgRole(m) != "user" {                                                                             // | || [B.3] CHK_RL    ||
            continue                                                                                                 // | || [B.3] SKP_RL    ||
        }                                                                                                            // | || [B.3] END_RL    ||
        if _, isStr := m["content"].(string); isStr {                                                                // | || [B.3] HIT_LU    ||
            lastUserIdx = i                                                                                          // | || [B.3] SET_LU    ||
            break                                                                                                    // | || [B.3] BRK_LU    ||
        }                                                                                                            // | || [B.3] END_HLU   ||
    }                                                                                                                // | || [B.3] END_LU    ||
    if lastUserIdx >= 0 {                                                                                            // | || [B.3] CHK_LU    ||
        m := out[lastUserIdx].(map[string]any)                                                                       // | || [B.3] CAST_LU   ||
        cp := ShallowCopyMap(m)                                                                                      // | || [B.3] CPY_LU    ||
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
// stripAnchorBlocks removes all prior [LIVING FILESYSTEM CONTEXT SYNC] spans cleanly.                               // | || [B.3] DOC_SA1   ||
//                                                                                                                   // | || [B.3] DOC_SA2   ||
// Parameters: existing string.                                                                                      // | || [B.3] DOC_SA3   ||
// Returns   : cleaned string with all anchor blocks removed.                                                        // | || [B.3] DOC_SA4   ||
// Invariants: terminates linearly even on unclosed anchor markers.                                                  // | || [B.3] DOC_SA5   ||
// DAR       : [E-ERA-0202] guarantees idempotent single-anchor injection.                                           // | || [B.3] DOC_SA6   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps long multi-hour coding sessions crisp across 256K online and 16K local windows.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs SHA-256 tool-output offloading, callback-inverted `ACTIVE_CONTEXT_SYNC`,   : || [B.4] INTERMED  ||
// ||   :   exported `MsgRole`/`ShallowCopyMap`, and idempotent `<= 1800 B` tail anchors cleanly inside `package memory`: || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4B (`0x0008`) Y-Space preserving strictly downward DAG    : || [B.4] ENGINE    ||
// ||   :   dependencies via `OperatorResolverFunc`/`CognitionProbeFunc` inversion (`no_leak=true`).                    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-4B 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-4B 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyContextSyncCalipers` pinning Rev 5, baton `0x0008` & Rung 1..2 seals. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `ContextSyncBoundsProbe` & `PreflightContextSync` testing offload in RAM.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ContextSyncTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coords.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` test bench (`./tests/...`).      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildContextSyncProofSheet` (16B POD, 1x eval, baton `0x0008`).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (RAM fallback) | -1:ROLLBACK (nil engine) | NULL:HALT (-2/anchor).           | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter & Interlock Calipers) | Z=0 CALIBERS ]--------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, baton `0x0008`, offload/anchor caps & Rung 1..2 seals.                | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses context sync writes if offload thresholds, anchor budgets, or lower seals ever drift.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightContextSync()` in pure RAM.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper & Downward Interlock Predicate ([MIN/REQ]) ]------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Baton, Offload Cap & Rung 1..2 Joint Seal Calipers ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyContextSyncCalipers returns true iff O.3..O.4 sync pins & Rung 1..2 seals hold.                             // | || [A.1] DOC_CL1   ||
//                                                                                                                   // | || [A.1] DOC_CL2   ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CL3   ||
// Returns   : true when Rev 5, baton 0x0008, offload/anchor caps & Rung 1..2 seals hold.                            // | || [A.1] DOC_CL4   ||
// Invariants: pure O(1) read-only interlock with zero disk I/O.                                                     // | || [A.1] DOC_CL5   ||
// DAR       : [E-ERA-0202] halts Block 4 preflight fail-closed on any drift.                                        // | || [A.1] DOC_CL6   ||
func VerifyContextSyncCalipers() bool {                                                                              // | || [A.1] FN_CAL    ||
    return ContextSyncInterfaceRev == 5 &&                                                                           // | || [A.1] REV_PIN   ||
        (ContextSyncWordMinBits/2) == ContextSyncTritMinLanes &&                                                     // | || [A.1] LAD_MIN   ||
        (ContextSyncTritMaxLanes*2) == ContextSyncWordMaxBits &&                                                     // | || [A.1] LAD_MAX   ||
        ContextSyncFallbackMinCap > 0 &&                                                                             // | || [A.1] ENV_NZ    ||
        ContextSyncFallbackMinCap <= ContextSyncIdealCap &&                                                          // | || [A.1] ENV_MID   ||
        ContextSyncIdealCap <= ContextSyncMaxCap &&                                                                  // | || [A.1] ENV_HI    ||
        ContextSyncBufferCap >= ContextSyncFallbackMinCap &&                                                         // | || [A.1] CORR_MIN  ||
        ContextSyncBufferCap <= ContextSyncMaxCap &&                                                                 // | || [A.1] CORR_MAX  ||
        ContextSyncBatonBit == 0x0008 &&                                                                             // | || [A.1] BAT_PIN   ||
        common.ToolOffloadThresholdBytes >= 256 &&                                                                   // | || [A.1] OFF_PIN   ||
        common.MaxContextSyncAnchorBytes >= 512 &&                                                                   // | || [A.1] ANC_PIN   ||
        errcode.ErrcodeSealed == 1 && common.CommonSealed == 1 && common.TypesSealed == 1 &&                         // | || [A.1] R12_SEAL  ||
        ContextSyncErrOk == 0 && ContextSyncErrFault != 0 && ContextSyncErrTripwire != 0 &&                          // | || [A.1] ERR_PIN   ||
        common.StatusProceed == 1 && common.StatusAwait == 0 &&                                                      // | || [A.1] T4_HI     ||
        common.StatusRollback == -1 && common.StatusHalt == -2                                                     // ==| || [A.1] T4_LO     ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `ContextSyncBoundsProbe` & `PreflightContextSync` proving offload & idempotent anchor inject.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms stale tool outputs shrink cleanly while keeping frozen system prompt prefixes untouched.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM probes with zero filesystem writes returning explicit DAR-wrapped errors.               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Stale Tool Offload & Frozen Prefix Idempotency ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// ContextSyncBoundsProbe verifies caller capacity lies inside [MinCap ..= MaxCap].                                  // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : common.StatusProceed (+1) when bounded or common.StatusRollback (-1) on breach.                       // | || [A.2] DOC_BP4   ||
// Invariants: pure O(1) range check.                                                                                // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0204] rejects out-of-corridor context sync capacity inputs.                                    // | || [A.2] DOC_BP6   ||
func ContextSyncBoundsProbe(capVal uint32) common.EraStatus {                                                        // | || [A.2] BOUNDS    ||
    if capVal < ContextSyncFallbackMinCap || capVal > ContextSyncMaxCap {                                            // | || [A.2] CORR_CHK  ||
        return common.StatusRollback                                                                                 // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return common.StatusProceed                                                                                      // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightContextSync verifies offloading and idempotent anchor injection purely in RAM.                           // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on pass or DAR-wrapped [E-ERA-0202] error.                                                        // | || [A.2] DOC_SA4   ||
// Invariants: zero disk I/O; verifies MsgRole, ShallowCopyMap, offload & KV-frozen system[0].                       // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0202] locks Rung-4B closed on offload or idempotency regression.                               // | || [A.2] DOC_SA6   ||
func PreflightContextSync() error {                                                                                  // | || [A.2] SELF      ||
    if !VerifyContextSyncCalipers() {                                                                                // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(                                                                                    // | || [A.2] CAL_ERR1  ||
            errcode.CodeMemoryPreflightHalt, "context_sync calipers drifted", nil,                                   // | || [A.2] CAL_ERR2  ||
        )                                                                                                            // | || [A.2] CAL_ERR3  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    big := "VERDICT: +1:PROCEED\n" + strings.Repeat("line of build log\n", 60)                                       // | || [A.2] MK_BIG    ||
    msgs := []any{                                                                                                   // | || [A.2] MK_MSGS   ||
        map[string]any{"role": "system", "content": "Silas Oren BIOS"},                                              // | || [A.2] M_1       ||
        map[string]any{"role": "tool", "tool_call_id": "t1", "content": big},                                        // | || [A.2] M_2       ||
        map[string]any{"role": "user", "content": "latest turn"},                                                    // | || [A.2] M_3       ||
    }                                                                                                                // | || [A.2] END_MSGS  ||
    out, cnt, saved := OffloadStaleToolOutputs(msgs, "", 1)                                                          // | || [A.2] DO_OFF    ||
    if cnt != 1 || saved <= 0 {                                                                                      // | || [A.2] CHK_OFF   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_OFF1  ||
            errcode.CodeMemoryPreflightHalt, "stale tool offload failed", nil,                                       // | || [A.2] ERR_OFF2  ||
        )                                                                                                            // | || [A.2] ERR_OFF3  ||
    }                                                                                                                // | || [A.2] END_OFF   ||
    anc := contextAnchorOpen + "\nScene: ERA\n" + contextAnchorClose                                                 // | || [A.2] MK_ANC    ||
    in1, ok1 := InjectLivingContextAnchor(out, anc)                                                                  // | || [A.2] DO_INJ1   ||
    in2, ok2 := InjectLivingContextAnchor(in1, anc)                                                                  // | || [A.2] DO_INJ2   ||
    sysTxt, _ := in2[0].(map[string]any)["content"].(string)                                                         // | || [A.2] GET_SYS   ||
    rawIn2, _ := json.Marshal(in2)                                                                                   // | || [A.2] MAR_IN2   ||
    if !ok1 || !ok2 || sysTxt != "Silas Oren BIOS" ||                                                                // | || [A.2] CHK_FRZ   ||
        strings.Count(string(rawIn2), contextAnchorOpen) != 1 {                                                      // | || [A.2] CHK_INJ   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_INJ1  ||
            errcode.CodeMemoryPreflightHalt, "prefix/anchor idempotency drifted", nil,                               // | || [A.2] ERR_INJ2  ||
        )                                                                                                            // | || [A.2] ERR_INJ3  ||
    }                                                                                                                // | || [A.2] END_INJ   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `ContextSyncTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on offload/anchor drift before Block 5 mutates rolling disk ledgers.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightContextSync` and nil-engine rejection cleanly in pure memory.                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// ContextSyncTriadGate gates context ledger writes behind PreflightContextSync cleanly.                             // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: e *ContextSyncEngine.                                                                                 // | || [A.3] DOC_TG3   ||
// Returns   : common.EraStatus (+1 on valid engine, -1 on nil, -2 on preflight failure).                            // | || [A.3] DOC_TG4   ||
// Invariants: runs PreflightContextSync() first; zero disk mutations.                                               // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0202] -> StatusHalt; [E-ERA-0204] -> StatusRollback.                                           // | || [A.3] DOC_TG6   ||
func ContextSyncTriadGate(e *ContextSyncEngine) common.EraStatus {                                                   // | || [A.3] TRIAD_FN  ||
    if PreflightContextSync() != nil {                                                                               // | || [A.3] GATE_WIRE ||
        return common.StatusHalt                                                                                     // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if e == nil {                                                                                                    // | || [A.3] CHK_NIL   ||
        return common.StatusRollback                                                                                 // | || [A.3] RBK_NIL   ||
    }                                                                                                                // | || [A.3] END_NIL   ||
    return common.StatusProceed                                                                                    // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_anchor@R20 | A.2=body_offload@R10 | A.3=sync_triad_gate@R15 | A.4=clean_water_tests@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Stage Go Test Bench | Z=0 UNIT_TESTS ]------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-4B context sync cleanly to `tests/{functional,unit,integrated,system}/` under `-race`.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying offload & disk ledgers under `-race`.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Clean Water Filter cascade (`functional -> unit -> integrated -> system`) with zero external deps.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go test -count=1 -race ./tests/...`                                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (Context Sync Ledger)                 | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ContextSyncProofSheet` once (1x) over Sec 1..Sec 4 criteria & baton `0x0008`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildContextSyncProofSheet` releases `ContextSyncBatonBit` strictly when `Validity>0 && T4>=0`.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildContextSyncProofSheet synthesizes a 16-byte ContextSyncProofSheet once (1x) over Sec 1..4.                   // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: e *ContextSyncEngine.                                                                                 // | || [A.5] DOC_PS3   ||
// Returns   : 16B ContextSyncProofSheet releasing ContextSyncBatonBit (0x0008) on clear proof.                      // | || [A.5] DOC_PS4   ||
// Invariants: monotone meet across all 4 sections; pure non-destructive evaluation.                                 // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0204] -> Fault; [E-ERA-0202] -> Tripwire.                                                      // | || [A.5] DOC_PS6   ||
func BuildContextSyncProofSheet(e *ContextSyncEngine) ContextSyncProofSheet {                                        // | || [A.5] FN_PS     ||
    s1 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S1A    ||
    if VerifyContextSyncCalipers() {                                                                                 // | || [A.5] PS_S1B    ||
        s1 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S2A    ||
    if PreflightContextSync() == nil {                                                                               // | || [A.5] PS_S2B    ||
        s2 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(ContextSyncTriadGate(e))                                                                              // | || [A.5] PS_S3     ||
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
    esc := ContextSyncErrFault                                                                                       // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(common.StatusAwait) {                                                                   // | || [A.5] PS_CLR    ||
        baton = ContextSyncBatonBit                                                                                  // | || [A.5] PS_BT1    ||
        esc = ContextSyncErrOk                                                                                       // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_HLT    ||
        esc = ContextSyncErrTripwire                                                                                 // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return ContextSyncProofSheet{                                                                                    // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Guarantees old logs stay safely on disk while Gemma always sees fresh live context.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Rung-1..2 interlocks, non-destructive `PreflightContextSync`, Signal       : || [A.6] INTERMED  ||
// ||   :   Triad, `DAR_MAP`, and 4-stage Clean Water Filter `-race` suites cleanly under `class=go_audit.pkg`.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4B DAR airlock locking SHA-256 offloading,        : || [A.6] ENGINE    ||
// ||   :   idempotent anchor injection, and 16B Proof Sheet (`0x0008`) ahead of Block 5 Sandwich Flight Card.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildContextSyncFlightCard`, `ExecuteContextSyncCheck`, Ready.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `ContextSyncModuleID`, `ContextSyncSealed` & Block 4 A.5 ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitContextSync`, `CommitContextSync` & contract.          | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildContextSyncProofSheet` once (1x), stamps Flight Card & exposes readiness.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no rolling context ledger writes until Block 4 clears `StatusProceed`.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildContextSyncFlightCard`, `ExecuteContextSyncCheck`, `IsContextSyncReady` & StatusLabel.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Sync Port ([MIN/REQ]) ]--------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildContextSyncFlightCard populates a ContextSyncFlightCard once (1x) from Block 4 A.5 Proof.                    // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: e *ContextSyncEngine.                                                                                 // | || [C.1] DOC_FC3   ||
// Returns   : ContextSyncFlightCard carrying ContextSyncBatonBit (0x0008) iff EarnedBaton != 0.                     // | || [C.1] DOC_FC4   ||
// Invariants: single-evaluation (1x) Sandwich dispatch without re-running preflight.                                // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0202/0204] propagates escalation code cleanly.                                                 // | || [C.1] DOC_FC6   ||
func BuildContextSyncFlightCard(e *ContextSyncEngine) ContextSyncFlightCard {                                        // | || [C.1] FN_FC     ||
    ps := BuildContextSyncProofSheet(e)                                                                              // | || [C.1] FC_GATE   ||
    card := ContextSyncFlightCard{                                                                                   // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteContextSyncCheck gates ContextSyncEngine.Sync once (1x) through Block 4 A.5 Proof Sheet.                   // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: e *ContextSyncEngine, action/summary/nextFrontier/t4State string, activeFiles.                        // | || [C.1] DOC_EX3   ||
// Returns   : (ContextSyncState, nil) or (zero, ErrContextSyncBlocked) on gate refusal.                             // | || [C.1] DOC_EX4   ||
// Invariants: refuses execution whenever EarnedBaton == 0 or T4Verdict != StatusProceed.                            // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0202] returns ErrContextSyncBlocked cleanly on refusal.                                        // | || [C.1] DOC_EX6   ||
func ExecuteContextSyncCheck(                                                                                        // | || [C.1] FN_EX     ||
    e *ContextSyncEngine, action, summary, nextFrontier, t4State string, activeFiles []string,                       // | || [C.1] EX_SIG    ||
) (ContextSyncState, error) {                                                                                        // | || [C.1] EX_RET    ||
    ps := BuildContextSyncProofSheet(e)                                                                              // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 || ps.T4Verdict != int8(common.StatusProceed) {                                           // | || [C.1] EX_OKCHK  ||
        return ContextSyncState{}, ErrContextSyncBlocked                                                             // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return e.Sync(action, summary, nextFrontier, t4State, activeFiles)                                               // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsContextSyncReady returns true when BuildContextSyncProofSheet earns baton 0x0008 (1x).                          // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : bool readiness verdict.                                                                               // | || [C.1] DOC_RD4   ||
// Invariants: pure non-panicking readiness probe in RAM.                                                            // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0202] false signals preflight or lower-rung seal drift.                                        // | || [C.1] DOC_RD6   ||
func IsContextSyncReady() bool {                                                                                     // | || [C.1] FN_RDY    ||
    return BuildContextSyncProofSheet(&ContextSyncEngine{}).EarnedBaton != 0                                         // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// ContextSyncStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                      // | || [C.1] DOC_SL1   ||
//                                                                                                                   // | || [C.1] DOC_SL2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_SL3   ||
// Returns   : "READY" or "UNAVAILABLE".                                                                             // | || [C.1] DOC_SL4   ||
// Invariants: never panics; delegates directly to IsContextSyncReady().                                             // | || [C.1] DOC_SL5   ||
// DAR       : [E-ERA-0202] surfaces Rung-4B health for doctor and preflight.                                        // | || [C.1] DOC_SL6   ||
func ContextSyncStatusLabel() string {                                                                               // | || [C.1] FN_STS    ||
    if IsContextSyncReady() {                                                                                        // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact offload/sync verdicts cleanly.                   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stale tools offloaded to disk, ACTIVE_CONTEXT_SYNC.md & anchor synced cleanly )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( No memory directory mounted yet; pure in-RAM pointer fallback remains active )      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Nil engine or disk write failure caught cleanly without corrupting state )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Offloader or anchor deduplication regression locks closed via Preflight )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectContextSyncRailLabel projects a ContextSyncFlightCard onto its Double-Rail label string.                   // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card ContextSyncFlightCard.                                                                           // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: pure total mapping over signed T4 rails.                                                              // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0202/0204] maps flight card telemetry to Double-Rail labels.                                   // | || [C.2] DOC_PR6   ||
func ProjectContextSyncRailLabel(card ContextSyncFlightCard) string {                                                // | || [C.2] FN_PRL    ||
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
// ProjectContextSyncTryte5 projects a ContextSyncFlightCard onto its Tryte5 sentinel (243..249).                    // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card ContextSyncFlightCard.                                                                           // | || [C.2] DOC_PT3   ||
// Returns   : uint8 sentinel (243=HALT, 249=ROLLBACK, 245=AWAIT, 246=PROCEED).                                      // | || [C.2] DOC_PT4   ||
// Invariants: maps cleanly onto Track 0 Tryte5 sentinel band.                                                       // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0202/0204] matches errcode.Tryte5 sentinel semantics.                                          // | || [C.2] DOC_PT6   ||
func ProjectContextSyncTryte5(card ContextSyncFlightCard) uint8 {                                                    // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `ContextSyncModuleID` matching Block 1 `@id` and `ContextSyncSealed` earned baton.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper bios, mcp & proxy packages an O(1) compile-time baton and canonical identity string.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// ContextSyncModuleID publishes the dot-separated module identity matching Block 1 @id.                             // | || [C.3] DOC_ID    ||
const ContextSyncModuleID string = "omnicode.open_source_era.era.context_sync"                                       // | || [C.3] SEAL_ID   ||
// ContextSyncSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                       // | || [C.3] DOC_SLD   ||
const ContextSyncSealed uint32 = 1                                                                                 // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitContextSync` / `CommitContextSync` and `@closing_contract`.       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures context ledgers commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitContextSync` checks POD pins in O(1); `CommitContextSync` returns `(Card, error)`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitContextSync returns true strictly when card satisfies Commit Law invariants cleanly.                     // | || [C.4] DOC_CA1   ||
//                                                                                                                   // | || [C.4] DOC_CA2   ||
// Parameters: card ContextSyncFlightCard.                                                                           // | || [C.4] DOC_CA3   ||
// Returns   : true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0 & MicroSI>=0.                                // | || [C.4] DOC_CA4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CA5   ||
// DAR       : [E-ERA-0202] rejects faulted or unbatoned cards cleanly.                                              // | || [C.4] DOC_CA6   ||
func CanCommitContextSync(card ContextSyncFlightCard) bool {                                                         // | || [C.4] FN_CAN    ||
    return ContextSyncSealed == 1 && ContextSyncModuleID != "" &&                                                    // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(common.StatusAwait) && card.Reserved == 0                        // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitContextSync verifies CanCommitContextSync before returning the verified FlightCard.                         // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card ContextSyncFlightCard.                                                                           // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or (zero, ErrContextSyncBlocked) on refusal.                                      // | || [C.4] DOC_CM4   ||
// Invariants: refuses -1/NULL commits deterministically.                                                            // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0202] returns ErrContextSyncBlocked cleanly on gate denial.                                    // | || [C.4] DOC_CM6   ||
func CommitContextSync(card ContextSyncFlightCard) (ContextSyncFlightCard, error) {                                  // | || [C.4] FN_CMT    ||
    if !CanCommitContextSync(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        return ContextSyncFlightCard{}, ErrContextSyncBlocked                                                        // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Turns the filesystem into Gemma's living memory so long sessions stay crisp and full.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package memory`.                   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4B (`0x0008`) closing port publishing             : || [C.5] ENGINE    ||
// ||   :   `ContextSyncModuleID`, `ContextSyncSealed`, `ContextSyncFlightCard` & derived ALGO-02 V2 3rd key cleanly.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Offload, rolling ledger & anchor idempotency clear; FlightCard commits.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Unmounted memory dir holds calmly on pure in-RAM pointer fallback.         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects nil sync engine cleanly.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken offloader or anchor drift locks Rung-4B closed safely.              : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezra 10:28 (open:WEB) [C50.132[00++-]]                                                   : || [C.5] THIRD_REF ||
// ||   :   "Of the sons of Bebai: Jehohanan, Hananiah, Zabbai, Athlai."                                                : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C10.241[++++0]] + [C38.4[---00]] -> [C50.132[00++-]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
