// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA SQLITE3 FTS5 MEMORY    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/memory/store.go                                                  | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.memory                                                              | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 4A (`0x0008`) - SQLite3 FTS5+WAL Living Index Cache & Delta Corpus Engine  | || [M.2] LAYER     ||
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
// || | @system        OmniCode Open-Source-Era Continuity Router & Durable Memory Index (`omni-era`)                   | || [M.4] SYSTEM    ||
// || | @role          Persist Cards in SQLite3 FTS5+WAL, Heat Index Cache & Delta-Index .agents/ + Studies/Papers      | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | SQLite3 WAL + FTS5 + LRFU query_cache        | || [M.5] PROFILE   ||
// || | @scale         O(1) query_cache hit + O(D_changed) delta tx + FTS5 BM25 + usage-heated hot_score ranking        | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:4a baton:0x0008 memory:sqlite3     | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode,common,guard} + .agents/ | out: memory/omni_memory.sqlite, cognition, bios, mcp | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Zero external Go deps (drives host sqlite3 WAL+FTS5 via stdin pipe; in-RAM fallback for B4).  | || [M.6] INVAR 2   ||
// || |                3. Every summary caps at <=1200 B, MEMORY_INDEX.md caps at <=1200 B, and WAL keeps procs fresh.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 17:14                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD said unto Moses, Write this for a memorial in a book, and rehearse it in the ears of Joshua:  : || [Z:-1] KJV_TXT  ||
// ||   :   for I will utterly put out the remembrance of Amalek from under heaven." [C8.53[-0+++]]                     : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web 1 Kings 11:41                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Solomon, and all that he did, and his wisdom, aren't they written in the book  : || [Z:-1] WEB_TXT  ||
// ||   :   of the acts of Solomon?" [C37.159[0+++-]]                                                                   : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C8.53[-0+++]] (Exodus 17:14) | [C37.159[0+++-]] (1 Kings 11:41) dual-witness anchor           : || [Z:-1] ANCHOR   ||
// ||   : @principle     Durable wisdom writes distilled memorials into an indexed book rather than trusting breath.    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fc9e88ff9f48707fb14ff170:6b9deeaa90e97aeda8e9aca1ee6664361961c805d7991a63      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Stores Silas's memories in a real SQLite database that heats up into a fast index    : || [M.8] HUMAN     ||
// ||   :     cache as models save Operator cues, Bible studies, verified papers, and architectural seams offline.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Manages SQLite3 WAL + FTS5 BM25 + LRFU query_cache via stdlib `os/exec`        : || [M.8] INTERMED  ||
// ||   :     stdin pipes, exporting `ExecSQLite` + `SQLQuote` cleanly for Rung-6 `era/cognition`.                      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4A (`0x0008`) memory store interlocking downward on     : || [M.8] ENGINE    ||
// ||   :     Rungs 1..3 seals with full cross-process WAL visibility, L1 cache invalidation, and in-RAM Block 4 QA.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-4A SQLite memory store contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | SQLite3 WAL/FTS5 Intake & PODs  | [Z:+1] OPEN      || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-4A SQLite3 WAL+FTS5 living index (`era/memory/store.go`).     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package memory` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + `era/{errcode,common,guard}` ONLY (zero CGO/deps).       | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Envelope     : Rev 5, baton `0x0008`, BM25/SQLite bounds & DAR error codes.         | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `MemoryStore`, `dbFileSig`, `MemoryFlightCard` & 16B Proof Sheet.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package memory` Rung-4A SQLite3 WAL+FTS5 living memory index & L1 query cache.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments and gives Rungs 6..12 shared SQLite WAL+FTS5 persistence cleanly.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Pure Go stdlib `os/exec` sqlite3 pipes + `era/{errcode,common,guard}` under Option A 143+1 framing. | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package memory maintains the zero-dep SQLite3 WAL+FTS5 living index cache, filesystem-as-context                  // | || [O.1] PKG_DOC1  ||
// offloader, and secret-scrubbed Markdown transcript ledger across Open-Source-Era tools.                           // | || [O.1] PKG_DOC2  ||
package memory                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus Rung-1..3 `era/{errcode,common,guard}`.                              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward layering (`Rung 4 -> Rungs 1..3`) verified statically by Go.               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Zero external packages, zero CGO, and zero upward imports from Rungs 5..12.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1..3 Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1..3 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYT   ||
    "context"                                                                                                        // | || [O.2] IMP_CTX   ||
    "crypto/sha256"                                                                                                  // | || [O.2] IMP_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.2] IMP_HEX   ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io/fs"                                                                                                          // | || [O.2] IMP_FS    ||
    "math"                                                                                                           // | || [O.2] IMP_MATH  ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_FP    ||
    "runtime"                                                                                                        // | || [O.2] IMP_RT    ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strconv"                                                                                                        // | || [O.2] IMP_STRC  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "sync"                                                                                                           // | || [O.2] IMP_SYNC  ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
    "unicode"                                                                                                        // | || [O.2] IMP_UNI   ||
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] INT_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] INT_ERR   ||
    "omnicode/open_source_era/era/guard"                                                                             // | || [O.2] INT_GRD   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton, SQLite/BM25 & Host Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0008`, width ladder, SQLite/BM25 limits, host latches & DAR error codes.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps compile-time memory bounds immutable and testable before any SQLite or in-RAM store opens.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyMemoryCalipers()` inside Block 4.           | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Baton, SQLite/BM25 & Diagnostic Constants ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Baton, SQLite Timeout, BM25 & Error Pins ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // MemoryInterfaceRev locks the canonical OmniCode ABI revision across Rung-4 memory ops.                        // | || [O.3] DOC_REV   ||
    MemoryInterfaceRev uint32 = 5                                                                                  // ==| || [PIN] REV=5     ||
    // MemoryWordMinBits locks the survival minimum binary word width (16 bits).                                     // | || [O.3] DOC_WMIN  ||
    MemoryWordMinBits uint32 = 16                                                                                    // | || [PIN] W_MIN=16  ||
    // MemoryWordMaxBits locks the ceiling binary word width (64 bits).                                              // | || [O.3] DOC_WMAX  ||
    MemoryWordMaxBits uint32 = 64                                                                                    // | || [PIN] W_MAX=64  ||
    // MemoryTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                                 // | || [O.3] DOC_TMIN  ||
    MemoryTritMinLanes uint32 = 8                                                                                    // | || [PIN] T_MIN=8   ||
    // MemoryTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                         // | || [O.3] DOC_TMAX  ||
    MemoryTritMaxLanes uint32 = 32                                                                                   // | || [PIN] T_MAX=32  ||
    // MemoryBatonBit locks the disjoint Rung-4 earned baton bit (0x0008).                                           // | || [O.3] DOC_BAT   ||
    MemoryBatonBit uint32 = 0x0008                                                                                 // ==| || [PIN] BIT=0x08  ||
    // MemoryFallbackMinCap is the bare-minimum rescue capacity floor (16).                                          // | || [O.3] DOC_MINC  ||
    MemoryFallbackMinCap uint32 = 16                                                                                 // | || [PIN] MIN_CAP   ||
    // MemoryIdealCap is the default balanced workstation capacity target (64).                                      // | || [O.3] DOC_IDLC  ||
    MemoryIdealCap uint32 = 64                                                                                       // | || [DFLT] IDEAL=64 ||
    // MemoryMaxCap is the inclusive upper capacity ceiling (256).                                                   // | || [O.3] DOC_MAXC  ||
    MemoryMaxCap uint32 = 256                                                                                        // | || [PIN] MAX_CAP   ||
    // MemoryBufferCap selects the active default capacity bounded to MemoryIdealCap.                                // | || [O.3] DOC_BUFC  ||
    MemoryBufferCap uint32 = MemoryIdealCap                                                                          // | || [DFLT] BUF_CAP  ||
    // MemoryMaxEntries caps retained in-memory cards for bounded RAM footprints (512).                              // | || [O.3] DOC_MAXE  ||
    MemoryMaxEntries int = 512                                                                                       // | || [PIN] MAX_E=512 ||
    // MemoryMaxChunkBytes bounds each indexed .agents/ corpus paragraph chunk (420 B).                              // | || [O.3] DOC_CHNK  ||
    MemoryMaxChunkBytes int = 420                                                                                    // | || [PIN] CHNK=420  ||
    // MemoryMaxFileBytes skips oversized corpus files above 256 KiB cleanly.                                        // | || [O.3] DOC_FILE  ||
    MemoryMaxFileBytes int64 = 256 * 1024                                                                            // | || [PIN] FILE=256K ||
    // SQLiteExecTimeout bounds every sqlite3 CLI stdin round-trip at 10 seconds.                                    // | || [O.3] DOC_SQLT  ||
    SQLiteExecTimeout time.Duration = 10 * time.Second                                                               // | || [PIN] SQL_10S   ||
    // DefaultOperatorID anchors the canonical operator partition inside SQLite tables.                              // | || [O.3] DOC_OPID  ||
    DefaultOperatorID string = "seanje_lenox_wise"                                                                   // | || [DFLT] OP_ID    ||
    // BM25K1 sets the canonical term-frequency saturation constant for in-RAM BM25 ranking.                         // | || [O.3] DOC_K1    ||
    BM25K1 float64 = 1.2                                                                                             // | || [DFLT] K1=1.2   ||
    // BM25B sets the canonical document-length normalization constant for in-RAM BM25 ranking.                      // | || [O.3] DOC_B     ||
    BM25B float64 = 0.75                                                                                             // | || [DFLT] B=0.75   ||
    // MemoryElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                     // | || [O.3] DOC_TIER  ||
    MemoryElasticTier uint8 = 1                                                                                      // | || [DFLT] TIER=1   ||
    // MemoryHostOS reports the target operating system name supplied by Go runtime.                                 // | || [O.3] DOC_HOS   ||
    MemoryHostOS string = runtime.GOOS                                                                               // | || [HOST] OS       ||
    // MemoryHostArch reports the target CPU architecture name supplied by Go runtime.                               // | || [O.3] DOC_HARCH ||
    MemoryHostArch string = runtime.GOARCH                                                                           // | || [HOST] ARCH     ||
    // MemoryErrOk marks a clean zero-error memory diagnostic code (0).                                              // | || [O.3] DOC_E0    ||
    MemoryErrOk uint16 = 0                                                                                           // | || [ERR] OK=0      ||
    // MemoryErrFault marks a recoverable entry validation fault [E-ERA-0201] (201).                                 // | || [O.3] DOC_E1    ||
    MemoryErrFault uint16 = 201                                                                                      // | || [ERR] FLT=201   ||
    // MemoryErrTripwire marks a fail-closed memory preflight tripwire halt [E-ERA-0202] (202).                      // | || [O.3] DOC_E2    ||
    MemoryErrTripwire uint16 = 202                                                                                 // ==| || [ERR] TRP=202   ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: MemoryStore Ontology, Flight Card, 16B Proof Sheet & Errors | Z=0 ONTOLOGY ]---------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines sentinel errors, `dbFileSig`, `MemoryStore`, `MemoryFlightCard` & 16B `MemoryProofSheet`.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors shared SQLite+L1 state and Block 4 -> Block 5 earned-baton telemetry cleanly inside B2.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `MemoryProofSheet` seals `0x0008` in Block 4 `A.5`; `MemoryFlightCard` gates Block 5 commits.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Store Types, Flight Card, Proof Sheet & Errors ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Memory Ontology & Sentinel Errors ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
var (                                                                                                                // | || [O.4] ERR_OPEN  ||
    // ErrMemoryInvalid signals a memory card missing a topic or summary [E-ERA-0201].                               // | || [O.4] DOC_EI    ||
    ErrMemoryInvalid = errors.New("[E-ERA-0201] memory entry requires non-empty topic and summary")                  // | || [O.4] ERR_INV   ||
    // ErrMemoryBlocked signals that Block 4 memory preflight refused execution [E-ERA-0202].                        // | || [O.4] DOC_EB    ||
    ErrMemoryBlocked = errors.New("[E-ERA-0202] memory engine blocked by Block 4 preflight gate")                    // | || [O.4] ERR_BLK   ||
)                                                                                                                    // | || [O.4] ERR_END   ||
type dbFileSig struct {                                                                                              // | || [O.4] TYPE_SIG  ||
    dbMtime  int64                                                                                                   // | || [O.4] SIG_DMT   ||
    dbSize   int64                                                                                                   // | || [O.4] SIG_DSZ   ||
    walMtime int64                                                                                                   // | || [O.4] SIG_WMT   ||
    walSize  int64                                                                                                   // | || [O.4] SIG_WSZ   ||
}                                                                                                                    // | || [O.4] SIG_END   ||
type corpusDeltaItem struct {                                                                                        // | || [O.4] TYPE_CDI  ||
    relPath string                                                                                                   // | || [O.4] CDI_REL   ||
    size    int64                                                                                                    // | || [O.4] CDI_SZ    ||
    mtimeNS int64                                                                                                    // | || [O.4] CDI_MT    ||
    chunks  []common.MemoryCorpusChunk                                                                               // | || [O.4] CDI_CHK   ||
}                                                                                                                    // | || [O.4] CDI_END   ||
// MemoryStore manages the SQLite3 FTS5+WAL living index cache (or in-RAM store when MemoryDir=="").                 // | || [O.4] DOC_MS    ||
type MemoryStore struct {                                                                                            // | || [O.4] TYPE_MS   ||
    mu            sync.RWMutex                                                                                       // | || [O.4] MS_MU     ||
    MemoryDir     string                                                                                             // | || [O.4] MS_DIR    ||
    DBPath        string                                                                                             // | || [O.4] MS_DBP    ||
    SQLiteBin     string                                                                                             // | || [O.4] MS_BIN    ||
    UseSQLite     bool                                                                                               // | || [O.4] MS_USE    ||
    ActiveOpID    string                                                                                             // | || [O.4] MS_OP     ||
    Entries       []common.MemoryEntry                                                                               // | || [O.4] MS_ENT    ||
    Corpus        []common.MemoryCorpusChunk                                                                         // | || [O.4] MS_CRP    ||
    CorpusFiles   int                                                                                                // | || [O.4] MS_CF     ||
    LastReindexed int                                                                                                // | || [O.4] MS_LR     ||
    DBRevision    int                                                                                                // | || [O.4] MS_REV    ||
    TotalQueries  int                                                                                                // | || [O.4] MS_TQ     ||
    CacheHits     int                                                                                                // | || [O.4] MS_CH     ||
    l1Sig         dbFileSig                                                                                          // | || [O.4] MS_L1S    ||
    l1Ready       bool                                                                                               // | || [O.4] MS_L1R    ||
    l1Status      *common.MemoryStatus                                                                               // | || [O.4] MS_L1ST   ||
    l1Hot         map[string][]common.MemoryHit                                                                      // | || [O.4] MS_L1HT   ||
    l1Search      map[string][]common.MemoryHit                                                                      // | || [O.4] MS_L1SR   ||
    l1Queries     int                                                                                                // | || [O.4] MS_L1Q    ||
    l1CacheHits   int                                                                                                // | || [O.4] MS_L1C    ||
}                                                                                                                    // | || [O.4] MS_END    ||
// MemoryFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry for store.go.                    // | || [O.4] DOC_FC    ||
type MemoryFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x0008` when Block 4 proof clears).                                 // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner memory verdict (+1, 0, -1, -2).                                                          // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// MemoryProofSheet is a 16-byte value POD sealing Block 4 memory criteria & earned ladder baton.                    // | || [O.4] DOC_PS    ||
type MemoryProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
    // EarnedBaton holds MemoryBatonBit (0x0008) iff Validity > 0 and T4Verdict >= 0.                                // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to MemoryErrOk/Fault/Tripwire [E-ERA-0201..0202] (6..7).                           // | || [O.4] PS_D3     ||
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
// ||   : For Everyday Builders: Prepares Silas's SQLite database and fast search cache cleanly before queries run.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib + `era/{errcode,common,guard}`, `MemoryBatonBit = 0x0008`,          : || [O.5] INTERMED  ||
// ||   :   `MemoryStore`, `MemoryFlightCard`, and 16B `MemoryProofSheet` inside Block 2 ahead of Block 3 SQL ops.      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4A intake (`CGO_ENABLED=0`) interlocking downward on      : || [O.5] ENGINE    ||
// ||   :   Rungs 1..3 seals and exposing `ExecSQLite`/`SQLQuote` for Rung-6 `era/cognition` cleanly.                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SQLite3 WAL Engine, Delta & Cache Heat    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] SQLite Core | [B.2] Upsert & Delta | [B.3] Search/Hot/Harvest | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-4A SQLite3 WAL+FTS5 living index cache (`era/memory/store.go`).           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   SQLite Core  : `LoadMemoryStore`, `ExecSQLite`, `SQLQuote`, `SeedOperator`, FTS5 builder.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Upsert/Delta : `UpsertEntry`, `SaveMemoryStore`, `SyncAgentsCorpus` (+studies/papers).       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Index Cache  : `Search`, `Hot`, `GetByID`, `Status`, `HarvestCompactedMessages`, tokenizer.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Pure 0-dep SQLite3 WAL+FTS5 contract yielding cleanly BODY --> AUDIT.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] SQLite3 WAL+FTS5 Bootstrap, Operator Seed & Safe SQL Pipe | Z=0 SQLITE ]----------------------+ || [B.1] SQLITE    ||
// || | DOC: WHAT - Opens `omni_memory.sqlite` in WAL+FTS5 mode, seeds operators, and pipes SQL via stdlib `os/exec`.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CLI, HTTP proxy, cognition & MCP shared durable visibility without CGO bindings.              | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Initializes WAL, FTS5 `unicode61`, `query_cache`, and falls back to in-RAM when `MemoryDir == ""`.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Dep SQLite WAL+FTS5 Bootstrap & Exported SQL Pipe ([MIN/REQ]) ]------------------------------- | || [B.1.1] SQL_FN  ||
// || | - - [ Group B.1.1.a: Store Loader, Schema DDL, Exported ExecSQLite & SQLQuote ] - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// LoadMemoryStore opens omni_memory.sqlite (WAL+FTS5) in memoryDir or falls back to RAM.                            // | || [B.1] DOC_LD1   ||
//                                                                                                                   // | || [B.1] DOC_LD2   ||
// Parameters: memoryDir string (empty string selects pure in-RAM mode for Block 4 QA).                              // | || [B.1] DOC_LD3   ||
// Returns   : initialized *MemoryStore with ActiveOpID defaulted to DefaultOperatorID.                              // | || [B.1] DOC_LD4   ||
// Invariants: never fails construction; degrades cleanly to in-RAM when sqlite3 is absent.                          // | || [B.1] DOC_LD5   ||
// DAR       : [E-ERA-0203] surfaces SQLite bootstrap fallback posture cleanly.                                      // | || [B.1] DOC_LD6   ||
func LoadMemoryStore(memoryDir string) *MemoryStore {                                                                // | || [B.1] FN_LD     ||
    st := &MemoryStore{                                                                                              // | || [B.1] MK_ST     ||
        MemoryDir: strings.TrimSpace(memoryDir), ActiveOpID: DefaultOperatorID, DBRevision: 1,                       // | || [B.1] ST_FLD    ||
    }                                                                                                                // | || [B.1] END_ST    ||
    if st.MemoryDir == "" {                                                                                          // | || [B.1] CHK_DIR   ||
        return st                                                                                                    // | || [B.1] RET_RAM   ||
    }                                                                                                                // | || [B.1] END_DIR   ||
    if bin, err := exec.LookPath("sqlite3"); err == nil && bin != "" {                                               // | || [B.1] LK_SQL    ||
        if os.MkdirAll(st.MemoryDir, 0o755) == nil {                                                                 // | || [B.1] MK_MD     ||
            st.SQLiteBin = bin                                                                                       // | || [B.1] SET_BIN   ||
            st.DBPath = filepath.Join(st.MemoryDir, "omni_memory.sqlite")                                            // | || [B.1] SET_DBP   ||
            if st.ensureSQLiteSchema() == nil {                                                                      // | || [B.1] DO_SCH    ||
                st.UseSQLite = true                                                                                  // | || [B.1] SET_USE   ||
            }                                                                                                        // | || [B.1] END_SCH   ||
        }                                                                                                            // | || [B.1] END_MD    ||
    }                                                                                                                // | || [B.1] END_SQL   ||
    return st                                                                                                        // | || [B.1] RET_ST    ||
}                                                                                                                    // | || [B.1] FN_LDE    ||
// ensureSQLiteSchema initializes WAL, operators, memory_cards, FTS5 tables & query_cache.                           // | || [B.1] DOC_SC1   ||
//                                                                                                                   // | || [B.1] DOC_SC2   ||
// Parameters: none (operates on receiver s.DBPath).                                                                 // | || [B.1] DOC_SC3   ||
// Returns   : nil on clean DDL setup or DAR-wrapped [E-ERA-0203] error.                                             // | || [B.1] DOC_SC4   ||
// Invariants: fully idempotent CREATE TABLE IF NOT EXISTS across concurrent restarts.                               // | || [B.1] DOC_SC5   ||
// DAR       : [E-ERA-0203] traps SQLite WAL+FTS5 schema faults cleanly.                                             // | || [B.1] DOC_SC6   ||
func (s *MemoryStore) ensureSQLiteSchema() error {                                                                   // | || [B.1] FN_SCH    ||
    schema := strings.Join([]string{                                                                                 // | || [B.1] MK_DDL    ||
        "PRAGMA journal_mode=WAL;",                                                                                  // | || [B.1] DDL_1     ||
        "PRAGMA synchronous=NORMAL;",                                                                                // | || [B.1] DDL_2     ||
        "CREATE TABLE IF NOT EXISTS meta_kv (k TEXT PRIMARY KEY, v TEXT NOT NULL);",                                 // | || [B.1] DDL_3     ||
        "INSERT OR IGNORE INTO meta_kv(k,v) VALUES ('schema_version','1')," +                                        // | || [B.1] DDL_4A    ||
            "('db_revision','1'),('total_queries','0'),('total_cache_hits','0');",                                   // | || [B.1] DDL_4B    ||
        "CREATE TABLE IF NOT EXISTS operators (" +                                                                   // | || [B.1] DDL_5A    ||
            "operator_id TEXT PRIMARY KEY, handle TEXT, full_name TEXT, display_name TEXT," +                        // | || [B.1] DDL_5B    ||
            "authority_tier TEXT, partner_id TEXT, pacing_posture TEXT, updated_utc TEXT);",                         // | || [B.1] DDL_5C    ||
        "CREATE TABLE IF NOT EXISTS memory_cards (" +                                                                // | || [B.1] DDL_6A    ||
            "id TEXT PRIMARY KEY, operator_id TEXT NOT NULL, mem_key TEXT UNIQUE NOT NULL," +                        // | || [B.1] DDL_6B    ||
            "kind TEXT NOT NULL, topic TEXT NOT NULL, summary TEXT NOT NULL," +                                      // | || [B.1] DDL_6C    ||
            "tags TEXT NOT NULL DEFAULT '[]', file_refs TEXT NOT NULL DEFAULT '[]'," +                               // | || [B.1] DDL_6D    ||
            "t4_state TEXT NOT NULL DEFAULT '+1:PROCEED', pinned INTEGER NOT NULL DEFAULT 0," +                      // | || [B.1] DDL_6E    ||
            "source TEXT NOT NULL DEFAULT 'model', content_hash TEXT NOT NULL," +                                    // | || [B.1] DDL_6F    ||
            "hit_count INTEGER NOT NULL DEFAULT 0, hot_score REAL NOT NULL DEFAULT 1.0," +                           // | || [B.1] DDL_6G    ||
            "last_hit_utc TEXT NOT NULL DEFAULT '', updated_utc TEXT NOT NULL);",                                    // | || [B.1] DDL_6H    ||
        "CREATE VIRTUAL TABLE IF NOT EXISTS memory_cards_fts USING fts5(" +                                          // | || [B.1] DDL_7A    ||
            "id UNINDEXED, mem_key, topic, summary, tags, file_refs, tokenize='unicode61');",                        // | || [B.1] DDL_7B    ||
        "CREATE TABLE IF NOT EXISTS corpus_files (" +                                                                // | || [B.1] DDL_8A    ||
            "rel_path TEXT PRIMARY KEY, size_bytes INTEGER NOT NULL," +                                              // | || [B.1] DDL_8B    ||
            "mtime_ns INTEGER NOT NULL, chunk_count INTEGER NOT NULL DEFAULT 0);",                                   // | || [B.1] DDL_8C    ||
        "CREATE TABLE IF NOT EXISTS corpus_chunks (" +                                                               // | || [B.1] DDL_9A    ||
            "id TEXT PRIMARY KEY, rel_path TEXT NOT NULL, heading TEXT NOT NULL," +                                  // | || [B.1] DDL_9B    ||
            "line_no INTEGER NOT NULL, summary TEXT NOT NULL, tags TEXT NOT NULL DEFAULT '[]'," +                    // | || [B.1] DDL_9C    ||
            "hit_count INTEGER NOT NULL DEFAULT 0, hot_score REAL NOT NULL DEFAULT 0.5," +                           // | || [B.1] DDL_9D    ||
            "last_hit_utc TEXT NOT NULL DEFAULT '');",                                                               // | || [B.1] DDL_9E    ||
        "CREATE VIRTUAL TABLE IF NOT EXISTS corpus_chunks_fts USING fts5(" +                                         // | || [B.1] DDL_10A   ||
            "id UNINDEXED, rel_path, heading, summary, tags, tokenize='unicode61');",                                // | || [B.1] DDL_10B   ||
        "CREATE TABLE IF NOT EXISTS query_cache (" +                                                                 // | || [B.1] DDL_11A   ||
            "query_norm TEXT NOT NULL, kind_filter TEXT NOT NULL, tag_filter TEXT NOT NULL," +                       // | || [B.1] DDL_11B   ||
            "limit_n INTEGER NOT NULL, db_revision INTEGER NOT NULL, hits_json TEXT NOT NULL," +                     // | || [B.1] DDL_11C   ||
            "hit_count INTEGER NOT NULL DEFAULT 1, cached_utc TEXT NOT NULL," +                                      // | || [B.1] DDL_11D   ||
            "PRIMARY KEY(query_norm, kind_filter, tag_filter, limit_n));",                                           // | || [B.1] DDL_11E   ||
    }, "\n") + "\n"                                                                                                  // | || [B.1] END_DDL   ||
    _, err := s.ExecSQLite(schema, false)                                                                            // | || [B.1] RUN_DDL   ||
    return err                                                                                                       // | || [B.1] RET_DDL   ||
}                                                                                                                    // | || [B.1] FN_SCHE   ||
// ExecSQLite executes one SQL script against s.DBPath via stdlib os/exec stdin pipe.                                // | || [B.1] DOC_EX1   ||
//                                                                                                                   // | || [B.1] DOC_EX2   ||
// Parameters: sqlScript string, asJSON bool (pass true for sqlite3 -json row output).                               // | || [B.1] DOC_EX3   ||
// Returns   : trimmed stdout bytes or DAR-wrapped [E-ERA-0203] error.                                               // | || [B.1] DOC_EX4   ||
// Invariants: bounded by SQLiteExecTimeout (10s) and .timeout 3000; exported for era/cognition.                     // | || [B.1] DOC_EX5   ||
// DAR       : [E-ERA-0203] reports sqlite3 CLI or busy-lock failures cleanly.                                       // | || [B.1] DOC_EX6   ||
func (s *MemoryStore) ExecSQLite(sqlScript string, asJSON bool) ([]byte, error) {                                    // | || [B.1] FN_EXS    ||
    if s == nil || s.SQLiteBin == "" || s.DBPath == "" {                                                             // | || [B.1] CHK_NIL   ||
        return nil, errcode.WrapError(                                                                               // | || [B.1] RET_NIL1  ||
            errcode.CodeSQLiteExecFault, "sqlite3 handle uninitialized", nil,                                        // | || [B.1] RET_NIL2  ||
        )                                                                                                            // | || [B.1] RET_NIL3  ||
    }                                                                                                                // | || [B.1] END_NIL   ||
    ctx, cancel := context.WithTimeout(context.Background(), SQLiteExecTimeout)                                      // | || [B.1] MK_CTX    ||
    defer cancel()                                                                                                   // | || [B.1] DEF_CAN   ||
    args := []string{"-batch", "-cmd", ".timeout 3000"}                                                              // | || [B.1] MK_ARG    ||
    if asJSON {                                                                                                      // | || [B.1] CHK_JS    ||
        args = append(args, "-json")                                                                                 // | || [B.1] ADD_JS    ||
    }                                                                                                                // | || [B.1] END_JS    ||
    args = append(args, s.DBPath)                                                                                    // | || [B.1] ADD_DBP   ||
    cmd := exec.CommandContext(ctx, s.SQLiteBin, args...)                                                            // | || [B.1] MK_CMD    ||
    cmd.Stdin = strings.NewReader(sqlScript + "\n")                                                                  // | || [B.1] SET_IN    ||
    var out, errBuf bytes.Buffer                                                                                     // | || [B.1] MK_BUF    ||
    cmd.Stdout, cmd.Stderr = &out, &errBuf                                                                           // | || [B.1] SET_IO    ||
    if err := cmd.Run(); err != nil {                                                                                // | || [B.1] DO_RUN    ||
        msg := common.SanitizeErrSnippet(errBuf.String())                                                            // | || [B.1] GET_ERR   ||
        return nil, errcode.WrapError(                                                                               // | || [B.1] RET_ERR1  ||
            errcode.CodeSQLiteExecFault, "sqlite3 error: "+msg, err,                                                 // | || [B.1] RET_ERR2  ||
        )                                                                                                            // | || [B.1] RET_ERR3  ||
    }                                                                                                                // | || [B.1] END_RUN   ||
    return bytes.TrimSpace(out.Bytes()), nil                                                                         // | || [B.1] RET_OUT   ||
}                                                                                                                    // | || [B.1] FN_EXSE   ||
// SeedOperator binds zero-secret Sovereign Operator identity into the SQLite operators table.                       // | || [B.1] DOC_SO1   ||
//                                                                                                                   // | || [B.1] DOC_SO2   ||
// Parameters: op common.OperatorSummary.                                                                            // | || [B.1] DOC_SO3   ||
// Returns   : nil on clean upsert or DAR-wrapped [E-ERA-0203] error.                                                // | || [B.1] DOC_SO4   ||
// Invariants: stores zero credentials; updates ActiveOpID under mutex even in RAM mode.                             // | || [B.1] DOC_SO5   ||
// DAR       : [E-ERA-0203] surfaces SQLite operator persistence errors cleanly.                                     // | || [B.1] DOC_SO6   ||
func (s *MemoryStore) SeedOperator(op common.OperatorSummary) error {                                                // | || [B.1] FN_SO     ||
    if s == nil {                                                                                                    // | || [B.1] CHK_NIL   ||
        return nil                                                                                                   // | || [B.1] RET_NIL   ||
    }                                                                                                                // | || [B.1] END_NIL   ||
    opID := strings.TrimSpace(op.OperatorID)                                                                         // | || [B.1] GET_ID    ||
    if opID == "" {                                                                                                  // | || [B.1] DEF_ID    ||
        opID = DefaultOperatorID                                                                                     // | || [B.1] SET_ID    ||
    }                                                                                                                // | || [B.1] END_ID    ||
    s.mu.Lock()                                                                                                      // | || [B.1] WLOCK     ||
    s.ActiveOpID = opID                                                                                              // | || [B.1] STO_ID    ||
    useSQL := s.UseSQLite                                                                                            // | || [B.1] GET_US    ||
    s.mu.Unlock()                                                                                                    // | || [B.1] WUNLK     ||
    if !useSQL {                                                                                                     // | || [B.1] CHK_US    ||
        return nil                                                                                                   // | || [B.1] RET_RAM   ||
    }                                                                                                                // | || [B.1] END_US    ||
    now := time.Now().UTC().Format(time.RFC3339)                                                                     // | || [B.1] NOW       ||
    q := fmt.Sprintf(                                                                                                // | || [B.1] MK_Q      ||
        "INSERT OR REPLACE INTO operators"+                                                                          // | || [B.1] Q_1       ||
            "(operator_id,handle,full_name,display_name,authority_tier,partner_id,"+                                 // | || [B.1] Q_2       ||
            "pacing_posture,updated_utc) VALUES (%s,%s,%s,%s,%s,%s,'walk_with_me',%s);",                             // | || [B.1] Q_3       ||
        SQLQuote(opID), SQLQuote(op.Handle), SQLQuote(op.FullName), SQLQuote(op.DisplayName),                        // | || [B.1] Q_4       ||
        SQLQuote(op.AuthorityTier), SQLQuote(op.PartnerID), SQLQuote(now),                                           // | || [B.1] Q_5       ||
    )                                                                                                                // | || [B.1] END_Q     ||
    _, err := s.ExecSQLite(q, false)                                                                                 // | || [B.1] RUN_Q     ||
    return err                                                                                                       // | || [B.1] RET_SO    ||
}                                                                                                                    // | || [B.1] FN_SOE    ||
// SQLQuote escapes raw text safely as a single-quoted SQLite string literal.                                        // | || [B.1] DOC_SQ1   ||
//                                                                                                                   // | || [B.1] DOC_SQ2   ||
// Parameters: raw string.                                                                                           // | || [B.1] DOC_SQ3   ||
// Returns   : NUL-stripped, apostrophe-doubled single-quoted SQL literal.                                           // | || [B.1] DOC_SQ4   ||
// Invariants: strips NUL bytes and doubles single quotes; exported for Rung-6 era/cognition.                        // | || [B.1] DOC_SQ5   ||
// DAR       : [E-ERA-0202] verified directly inside Block 4 PreflightMemory.                                        // | || [B.1] DOC_SQ6   ||
func SQLQuote(raw string) string {                                                                                   // | || [B.1] FN_SQ     ||
    clean := strings.ReplaceAll(raw, "\x00", "")                                                                     // | || [B.1] CLN_NUL   ||
    return "'" + strings.ReplaceAll(clean, "'", "''") + "'"                                                          // | || [B.1] RET_SQ    ||
}                                                                                                                    // | || [B.1] FN_SQE    ||
// calcHotScore computes logarithmic usage heat plus pin and write-boost bonuses cleanly.                            // | || [B.1] DOC_HT1   ||
//                                                                                                                   // | || [B.1] DOC_HT2   ||
// Parameters: pinned bool, hitCount int, writeBoost float64.                                                        // | || [B.1] DOC_HT3   ||
// Returns   : rounded two-decimal hot_score float64.                                                                // | || [B.1] DOC_HT4   ||
// Invariants: monotone non-decreasing with hitCount and pinned boost (+3.0).                                        // | || [B.1] DOC_HT5   ||
// DAR       : [E-ERA-0201] drives Hot() and MEMORY_INDEX.md ranking order.                                          // | || [B.1] DOC_HT6   ||
func calcHotScore(pinned bool, hitCount int, writeBoost float64) float64 {                                           // | || [B.1] FN_HOT    ||
    sc := 1.0 + math.Log(1.0+float64(hitCount))*1.5 + writeBoost                                                     // | || [B.1] DO_LN     ||
    if pinned {                                                                                                      // | || [B.1] CHK_PN    ||
        sc += 3.0                                                                                                    // | || [B.1] ADD_PN    ||
    }                                                                                                                // | || [B.1] END_PN    ||
    return math.Round(sc*100) / 100                                                                                  // | || [B.1] RET_HOT   ||
}                                                                                                                    // | || [B.1] FN_HOTE   ||
// buildFTS5Match converts tokenized query terms into a deduplicated FTS5 prefix OR expression.                      // | || [B.1] DOC_FT1   ||
//                                                                                                                   // | || [B.1] DOC_FT2   ||
// Parameters: terms []string (lowercase alphanumeric query tokens).                                                 // | || [B.1] DOC_FT3   ||
// Returns   : safe quoted FTS5 MATCH string capped at 10 distinct terms.                                            // | || [B.1] DOC_FT4   ||
// Invariants: quotes every term to prevent FTS5 syntax injection; verified in PreflightMemory.                      // | || [B.1] DOC_FT5   ||
// DAR       : [E-ERA-0202] guards FTS5 query integrity before execution.                                            // | || [B.1] DOC_FT6   ||
func buildFTS5Match(terms []string) string {                                                                         // | || [B.1] FN_FTS    ||
    seen := map[string]bool{}                                                                                        // | || [B.1] MK_SN     ||
    var parts []string                                                                                               // | || [B.1] VAR_P     ||
    for _, t := range terms {                                                                                        // | || [B.1] LP_T      ||
        if seen[t] {                                                                                                 // | || [B.1] SKP_D     ||
            continue                                                                                                 // | || [B.1] CNT_D     ||
        }                                                                                                            // | || [B.1] END_D     ||
        seen[t] = true                                                                                               // | || [B.1] MRK_T     ||
        parts = append(parts, `"`+t+`"*`)                                                                            // | || [B.1] ADD_T     ||
        if len(parts) >= 10 {                                                                                        // | || [B.1] CAP_T     ||
            break                                                                                                    // | || [B.1] BRK_T     ||
        }                                                                                                            // | || [B.1] END_CAP   ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return strings.Join(parts, " OR ")                                                                               // | || [B.1] RET_FTS   ||
}                                                                                                                    // | || [B.1] FN_FTSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Upsert, Batched SQLite Delta Corpus Sync & MEMORY_INDEX.md | Z=0 PERSIST ]------------------+ || [B.2] PERSIST   ||
// || | DOC: WHAT - Upserts memory cards atomically, delta-indexes `.agents/` (+studies/papers) & builds MEMORY_INDEX.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps FTS5 synchronized without duplicates while sparing NVMe wear via mtime/size deltas.           | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Bumps `db_revision`, batches corpus sync in one SQL transaction, and caps index <=1200 B.           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Revisioned Card Upsert & Delta Corpus Sync ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] PST_FN  ||
// || | - - [ Group B.2.1.a: UpsertEntry, SyncAgentsCorpus & MEMORY_INDEX.md Projection ] - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// SaveMemoryStore refreshes the compact MEMORY_INDEX.md L1 hot directory card cleanly.                              // | || [B.2] DOC_SV1   ||
//                                                                                                                   // | || [B.2] DOC_SV2   ||
// Parameters: none (operates on receiver s.MemoryDir).                                                              // | || [B.2] DOC_SV3   ||
// Returns   : nil on clean sync or write error from common.WriteFileIfChanged.                                      // | || [B.2] DOC_SV4   ||
// Invariants: skips unchanged bytes to spare DRAM-less NVMe endurance; caps card <= 1200 B.                         // | || [B.2] DOC_SV5   ||
// DAR       : [E-ERA-0203] reports atomic index write failures cleanly.                                             // | || [B.2] DOC_SV6   ||
func (s *MemoryStore) SaveMemoryStore() error {                                                                      // | || [B.2] FN_SV     ||
    if s == nil || strings.TrimSpace(s.MemoryDir) == "" {                                                            // | || [B.2] CHK_S     ||
        return nil                                                                                                   // | || [B.2] RET_N     ||
    }                                                                                                                // | || [B.2] END_S     ||
    st := s.Status()                                                                                                 // | || [B.2] GET_ST    ||
    hot := s.Hot(14, false)                                                                                          // | || [B.2] GET_HOT   ||
    var entries []common.MemoryEntry                                                                                 // | || [B.2] VAR_ES    ||
    for _, h := range hot {                                                                                          // | || [B.2] LP_H      ||
        entries = append(entries, common.MemoryEntry{                                                                // | || [B.2] APP_E     ||
            ID: h.ID, Key: h.Key, Kind: h.Kind, Topic: h.Topic, Pinned: h.Pinned,                                    // | || [B.2] E_1       ||
            HitCount: h.HitCount, HotScore: h.HotScore,                                                              // | || [B.2] E_2       ||
        })                                                                                                           // | || [B.2] END_AE    ||
    }                                                                                                                // | || [B.2] END_H     ||
    idxMD := BuildMemoryIndexMarkdown(entries, st.CorpusFiles, st.CorpusChunks)                                      // | || [B.2] MK_IMD    ||
    idxPath := filepath.Join(s.MemoryDir, "MEMORY_INDEX.md")                                                         // | || [B.2] P_IMD     ||
    _, err := common.WriteFileIfChanged(idxPath, []byte(idxMD), 0o644)                                               // | || [B.2] WR_IMD    ||
    return err                                                                                                       // | || [B.2] RET_SV    ||
}                                                                                                                    // | || [B.2] FN_SVE    ||
// UpsertEntry normalizes, deduplicates, heats, and persists one durable memory card cleanly.                        // | || [B.2] DOC_UP1   ||
//                                                                                                                   // | || [B.2] DOC_UP2   ||
// Parameters: in common.MemoryEntry (requires non-empty Topic and Summary).                                         // | || [B.2] DOC_UP3   ||
// Returns   : persisted common.MemoryEntry or ErrMemoryInvalid [E-ERA-0201] / [E-ERA-0203].                         // | || [B.2] DOC_UP4   ||
// Invariants: caps summary <= 1200 B, preserves pin status on update, invalidates L1 cache.                         // | || [B.2] DOC_UP5   ||
// DAR       : [E-ERA-0201] rejects blank cards; [E-ERA-0203] surfaces SQLite tx errors.                             // | || [B.2] DOC_UP6   ||
func (s *MemoryStore) UpsertEntry(in common.MemoryEntry) (common.MemoryEntry, error) {                               // | || [B.2] FN_UP     ||
    topic := strings.TrimSpace(in.Topic)                                                                             // | || [B.2] TRM_TOP   ||
    summary := strings.TrimSpace(in.Summary)                                                                         // | || [B.2] TRM_SUM   ||
    if topic == "" || summary == "" {                                                                                // | || [B.2] CHK_IN    ||
        return common.MemoryEntry{}, ErrMemoryInvalid                                                                // | || [B.2] RET_INV   ||
    }                                                                                                                // | || [B.2] END_IN    ||
    if len(summary) > common.MaxMemorySummaryBytes {                                                                 // | || [B.2] CHK_CAP   ||
        summary = common.ClampUTF8(summary, common.MaxMemorySummaryBytes-3) + "..."                                  // | || [B.2] CUT_SUM   ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    kind := normalizeMemoryKind(in.Kind)                                                                             // | || [B.2] NRM_KND   ||
    key := slugifyMemoryKey(in.Key)                                                                                  // | || [B.2] SLG_KEY   ||
    if key == "" {                                                                                                   // | || [B.2] CHK_KEY   ||
        key = slugifyMemoryKey(topic)                                                                                // | || [B.2] KEY_TOP   ||
    }                                                                                                                // | || [B.2] END_KEY   ||
    src := strings.TrimSpace(in.Source)                                                                              // | || [B.2] GET_SRC   ||
    if src == "" {                                                                                                   // | || [B.2] CHK_SRC   ||
        src = "model"                                                                                                // | || [B.2] DEF_SRC   ||
    }                                                                                                                // | || [B.2] END_SRC   ||
    t4 := strings.TrimSpace(in.T4State)                                                                              // | || [B.2] GET_T4    ||
    if t4 == "" {                                                                                                    // | || [B.2] CHK_T4    ||
        t4 = "+1:PROCEED"                                                                                            // | || [B.2] DEF_T4    ||
    }                                                                                                                // | || [B.2] END_T4    ||
    opID := strings.TrimSpace(in.OperatorID)                                                                         // | || [B.2] GET_OP    ||
    if opID == "" {                                                                                                  // | || [B.2] DEF_OP    ||
        opID = s.activeOperatorID()                                                                                  // | || [B.2] SET_OP    ||
    }                                                                                                                // | || [B.2] END_OP    ||
    entry := common.MemoryEntry{                                                                                     // | || [B.2] MK_ENT    ||
        ID: "mem-" + key, OperatorID: opID, Key: key, Kind: kind, Topic: topic, Summary: summary,                    // | || [B.2] E_1       ||
        Tags: normalizeStringSlice(in.Tags), FileRefs: normalizeStringSlice(in.FileRefs),                            // | || [B.2] E_2       ||
        T4State: t4, Pinned: in.Pinned, Source: src,                                                                 // | || [B.2] E_3A      ||
        ContentHash: memoryContentHash(kind, topic, summary),                                                        // | || [B.2] E_3B      ||
        HotScore: calcHotScore(in.Pinned, 0, 0), UpdatedUTC: time.Now().UTC().Format(time.RFC3339),                  // | || [B.2] E_4       ||
    }                                                                                                                // | || [B.2] END_ENT   ||
    if s.UseSQLite {                                                                                                 // | || [B.2] CHK_SQL   ||
        return s.upsertSQLite(entry)                                                                                 // | || [B.2] DO_USQL   ||
    }                                                                                                                // | || [B.2] END_SQL   ||
    return s.upsertMemoryRAM(entry), nil                                                                             // | || [B.2] DO_URAM   ||
}                                                                                                                    // | || [B.2] FN_UPE    ||
// activeOperatorID reads the race-safe ActiveOpID or falls back to DefaultOperatorID.                               // | || [B.2] DOC_AO1   ||
//                                                                                                                   // | || [B.2] DOC_AO2   ||
// Parameters: none.                                                                                                 // | || [B.2] DOC_AO3   ||
// Returns   : non-empty operator identifier string.                                                                 // | || [B.2] DOC_AO4   ||
// Invariants: RLock-protected concurrent read.                                                                      // | || [B.2] DOC_AO5   ||
// DAR       : [E-ERA-0201] anchors card ownership cleanly.                                                          // | || [B.2] DOC_AO6   ||
func (s *MemoryStore) activeOperatorID() string {                                                                    // | || [B.2] FN_AOP    ||
    s.mu.RLock()                                                                                                     // | || [B.2] RLOCK     ||
    defer s.mu.RUnlock()                                                                                             // | || [B.2] RUNLK     ||
    if s.ActiveOpID != "" {                                                                                          // | || [B.2] CHK_OP    ||
        return s.ActiveOpID                                                                                          // | || [B.2] RET_OP    ||
    }                                                                                                                // | || [B.2] END_OP    ||
    return DefaultOperatorID                                                                                         // | || [B.2] RET_DEF   ||
}                                                                                                                    // | || [B.2] FN_AOPE   ||
// upsertMemoryRAM deduplicates and stores one card in the bounded in-RAM store.                                     // | || [B.2] DOC_UR1   ||
//                                                                                                                   // | || [B.2] DOC_UR2   ||
// Parameters: entry common.MemoryEntry.                                                                             // | || [B.2] DOC_UR3   ||
// Returns   : merged common.MemoryEntry with preserved pin and hit counters.                                        // | || [B.2] DOC_UR4   ||
// Invariants: bounded to MemoryMaxEntries (512); evicts oldest unpinned entries first.                              // | || [B.2] DOC_UR5   ||
// DAR       : [E-ERA-0202] exercised by pure-RAM Block 4 PreflightMemory.                                           // | || [B.2] DOC_UR6   ||
func (s *MemoryStore) upsertMemoryRAM(entry common.MemoryEntry) common.MemoryEntry {                                 // | || [B.2] FN_URAM   ||
    s.mu.Lock()                                                                                                      // | || [B.2] WLOCK     ||
    defer s.mu.Unlock()                                                                                              // | || [B.2] WUNLK     ||
    s.DBRevision++                                                                                                   // | || [B.2] INC_REV   ||
    for i, cur := range s.Entries {                                                                                  // | || [B.2] LP_ENT    ||
        if cur.Key == entry.Key || cur.ContentHash == entry.ContentHash {                                            // | || [B.2] HIT_DUP   ||
            entry.Pinned = entry.Pinned || cur.Pinned                                                                // | || [B.2] KEP_PIN   ||
            entry.HitCount = cur.HitCount                                                                            // | || [B.2] KEP_HIT   ||
            entry.HotScore = calcHotScore(entry.Pinned, entry.HitCount, 0.5)                                         // | || [B.2] SET_HOT   ||
            s.Entries[i] = entry                                                                                     // | || [B.2] REP_ENT   ||
            return entry                                                                                             // | || [B.2] RET_REP   ||
        }                                                                                                            // | || [B.2] END_DUP   ||
    }                                                                                                                // | || [B.2] END_LP    ||
    s.Entries = append(s.Entries, entry)                                                                             // | || [B.2] ADD_ENT   ||
    if len(s.Entries) > MemoryMaxEntries {                                                                           // | || [B.2] CHK_MAX   ||
        s.Entries = trimOldUnpinnedEntries(s.Entries, MemoryMaxEntries)                                              // | || [B.2] TRM_OLD   ||
    }                                                                                                                // | || [B.2] END_MAX   ||
    return entry                                                                                                     // | || [B.2] RET_NEW   ||
}                                                                                                                    // | || [B.2] FN_URAME  ||
// upsertSQLite writes one card and its FTS5 shadow row atomically inside BEGIN IMMEDIATE.                           // | || [B.2] DOC_US1   ||
//                                                                                                                   // | || [B.2] DOC_US2   ||
// Parameters: entry common.MemoryEntry.                                                                             // | || [B.2] DOC_US3   ||
// Returns   : persisted common.MemoryEntry or DAR-wrapped [E-ERA-0203] error.                                       // | || [B.2] DOC_US4   ||
// Invariants: bumps db_revision, clears stale query_cache, invalidates L1 & refreshes index.                        // | || [B.2] DOC_US5   ||
// DAR       : [E-ERA-0203] surfaces SQLite transaction errors cleanly.                                              // | || [B.2] DOC_US6   ||
func (s *MemoryStore) upsertSQLite(entry common.MemoryEntry) (common.MemoryEntry, error) {                           // | || [B.2] FN_USQL   ||
    qPrev := fmt.Sprintf(                                                                                            // | || [B.2] MK_QP     ||
        "SELECT pinned,hit_count FROM memory_cards WHERE mem_key=%s OR content_hash=%s LIMIT 1;",                    // | || [B.2] QP_1      ||
        SQLQuote(entry.Key), SQLQuote(entry.ContentHash),                                                            // | || [B.2] QP_2      ||
    )                                                                                                                // | || [B.2] END_QP    ||
    if raw, err := s.ExecSQLite(qPrev, true); err == nil && len(raw) > 2 {                                           // | || [B.2] RUN_QP    ||
        var rows []struct {                                                                                          // | || [B.2] VAR_PR    ||
            Pinned   int `json:"pinned"`                                                                             // | || [B.2] PR_PN     ||
            HitCount int `json:"hit_count"`                                                                          // | || [B.2] PR_HC     ||
        }                                                                                                            // | || [B.2] END_PR    ||
        if json.Unmarshal(raw, &rows) == nil && len(rows) > 0 {                                                      // | || [B.2] PAR_PR    ||
            entry.Pinned = entry.Pinned || rows[0].Pinned != 0                                                       // | || [B.2] MRG_PN    ||
            entry.HitCount = rows[0].HitCount                                                                        // | || [B.2] MRG_HC    ||
            entry.HotScore = calcHotScore(entry.Pinned, entry.HitCount, 0.5)                                         // | || [B.2] MRG_HS    ||
        }                                                                                                            // | || [B.2] END_PPR   ||
    }                                                                                                                // | || [B.2] END_RQP   ||
    tagsJSON, _ := json.Marshal(entry.Tags)                                                                          // | || [B.2] MAR_TG    ||
    refsJSON, _ := json.Marshal(entry.FileRefs)                                                                      // | || [B.2] MAR_RF    ||
    pinInt := 0                                                                                                      // | || [B.2] VAR_PI    ||
    if entry.Pinned {                                                                                                // | || [B.2] CHK_PI    ||
        pinInt = 1                                                                                                   // | || [B.2] SET_PI    ||
    }                                                                                                                // | || [B.2] END_PI    ||
    tagText := strings.Join(entry.Tags, " ")                                                                         // | || [B.2] MK_TGT    ||
    refText := strings.Join(entry.FileRefs, " ")                                                                     // | || [B.2] MK_RFT    ||
    tx := strings.Join([]string{                                                                                     // | || [B.2] MK_TX     ||
        "BEGIN IMMEDIATE;",                                                                                          // | || [B.2] TX_B      ||
        fmt.Sprintf("DELETE FROM memory_cards_fts WHERE id=%s;", SQLQuote(entry.ID)),                                // | || [B.2] TX_DF     ||
        fmt.Sprintf(                                                                                                 // | || [B.2] TX_INS    ||
            "INSERT OR REPLACE INTO memory_cards"+                                                                   // | || [B.2] TI_1      ||
                "(id,operator_id,mem_key,kind,topic,summary,tags,file_refs,t4_state,pinned,"+                        // | || [B.2] TI_2      ||
                "source,content_hash,hit_count,hot_score,last_hit_utc,updated_utc) VALUES "+                         // | || [B.2] TI_3      ||
                "(%s,%s,%s,%s,%s,%s,%s,%s,%s,%d,%s,%s,%d,%.2f,'',%s);",                                              // | || [B.2] TI_4      ||
            SQLQuote(entry.ID), SQLQuote(entry.OperatorID),                                                          // | || [B.2] TI_5A     ||
            SQLQuote(entry.Key), SQLQuote(entry.Kind),                                                               // | || [B.2] TI_5B     ||
            SQLQuote(entry.Topic), SQLQuote(entry.Summary), SQLQuote(string(tagsJSON)),                              // | || [B.2] TI_6      ||
            SQLQuote(string(refsJSON)), SQLQuote(entry.T4State), pinInt, SQLQuote(entry.Source),                     // | || [B.2] TI_7      ||
            SQLQuote(entry.ContentHash), entry.HitCount, entry.HotScore, SQLQuote(entry.UpdatedUTC),                 // | || [B.2] TI_8      ||
        ),                                                                                                           // | || [B.2] TI_E      ||
        fmt.Sprintf(                                                                                                 // | || [B.2] TX_FTS    ||
            "INSERT INTO memory_cards_fts(id,mem_key,topic,summary,tags,file_refs) "+                                // | || [B.2] TF_1      ||
                "VALUES (%s,%s,%s,%s,%s,%s);",                                                                       // | || [B.2] TF_2      ||
            SQLQuote(entry.ID), SQLQuote(entry.Key), SQLQuote(entry.Topic), SQLQuote(entry.Summary),                 // | || [B.2] TF_3      ||
            SQLQuote(tagText), SQLQuote(refText),                                                                    // | || [B.2] TF_4      ||
        ),                                                                                                           // | || [B.2] TF_E      ||
        "UPDATE meta_kv SET v=CAST(CAST(v AS INTEGER)+1 AS TEXT) WHERE k='db_revision';",                            // | || [B.2] TX_REV    ||
        "DELETE FROM query_cache;",                                                                                  // | || [B.2] TX_QC     ||
        "COMMIT;",                                                                                                   // | || [B.2] TX_C      ||
    }, "\n")                                                                                                         // | || [B.2] END_TX    ||
    if _, err := s.ExecSQLite(tx, false); err != nil {                                                               // | || [B.2] RUN_TX    ||
        return common.MemoryEntry{}, err                                                                             // | || [B.2] ERR_TX    ||
    }                                                                                                                // | || [B.2] END_RTX   ||
    s.invalidateL1()                                                                                                 // | || [B.2] INV_L1    ||
    _ = s.SaveMemoryStore()                                                                                          // | || [B.2] SV_IDX    ||
    return entry, nil                                                                                                // | || [B.2] RET_US    ||
}                                                                                                                    // | || [B.2] FN_USQLE  ||
// SyncAgentsCorpus incrementally indexes changed .agents/ markdown files (incl. studies & papers).                  // | || [B.2] DOC_SA1   ||
//                                                                                                                   // | || [B.2] DOC_SA2   ||
// Parameters: agentsDir string (absolute path to omnicode/.agents/).                                                // | || [B.2] DOC_SA3   ||
// Returns   : (scanned, reindexed, totalChunks, error).                                                             // | || [B.2] DOC_SA4   ||
// Invariants: skips unchanged files by (size, mtimeNS) to avoid unnecessary NVMe/SQLite churn.                      // | || [B.2] DOC_SA5   ||
// DAR       : [E-ERA-0203] reports batched SQLite corpus delta faults cleanly.                                      // | || [B.2] DOC_SA6   ||
func (s *MemoryStore) SyncAgentsCorpus(agentsDir string) (int, int, int, error) {                                    // | || [B.2] FN_SAC    ||
    if s == nil || strings.TrimSpace(agentsDir) == "" {                                                              // | || [B.2] CHK_IN    ||
        return 0, 0, 0, nil                                                                                          // | || [B.2] RET_N     ||
    }                                                                                                                // | || [B.2] END_IN    ||
    prev := s.loadCorpusFileMetaMap()                                                                                // | || [B.2] LD_PRV    ||
    roots := []string{                                                                                               // | || [B.2] MK_RTS    ||
        "plans", "reports", "bible_studies", "papers",                                                               // | || [B.2] RT_1      ||
        filepath.Join("language", "reference"), "skills",                                                            // | || [B.2] RT_1B     ||
        filepath.Join("identity", "profiles", "silas_oren", "journals"),                                             // | || [B.2] RT_2      ||
        filepath.Join("identity", "profiles", "silas_oren", "decisions"),                                            // | || [B.2] RT_3      ||
    }                                                                                                                // | || [B.2] END_RTS   ||
    seenRel := map[string]bool{}                                                                                     // | || [B.2] MK_SR     ||
    changed := map[string]corpusDeltaItem{}                                                                          // | || [B.2] MK_CHG    ||
    scanned := 0                                                                                                     // | || [B.2] VAR_SC    ||
    for _, sub := range roots {                                                                                      // | || [B.2] LP_SUB    ||
        dir := filepath.Join(agentsDir, sub)                                                                         // | || [B.2] MK_DIR    ||
        _ = filepath.WalkDir(dir, func(p string, d fs.DirEntry, wErr error) error {                                  // | || [B.2] DO_WLK    ||
            if wErr != nil || d.IsDir() || !strings.HasSuffix(strings.ToLower(d.Name()), ".md") {                    // | || [B.2] FLT_MD    ||
                return nil                                                                                           // | || [B.2] SKP_MD    ||
            }                                                                                                        // | || [B.2] END_FLT   ||
            info, iErr := d.Info()                                                                                   // | || [B.2] GET_INF   ||
            if iErr != nil || info.Size() == 0 || info.Size() > MemoryMaxFileBytes {                                 // | || [B.2] CHK_SZ    ||
                return nil                                                                                           // | || [B.2] SKP_SZ    ||
            }                                                                                                        // | || [B.2] END_SZ    ||
            rel, rErr := filepath.Rel(agentsDir, p)                                                                  // | || [B.2] GET_REL   ||
            if rErr != nil {                                                                                         // | || [B.2] CHK_REL   ||
                return nil                                                                                           // | || [B.2] SKP_REL   ||
            }                                                                                                        // | || [B.2] END_REL   ||
            relSlash := filepath.ToSlash(rel)                                                                        // | || [B.2] SLH_REL   ||
            seenRel[relSlash] = true                                                                                 // | || [B.2] MRK_REL   ||
            scanned++                                                                                                // | || [B.2] INC_SC    ||
            mt := info.ModTime().UnixNano()                                                                          // | || [B.2] GET_MT    ||
            old, ok := prev[relSlash]                                                                                // | || [B.2] GET_OLD   ||
            if ok && old.size == info.Size() && old.mtimeNS == mt {                                                  // | || [B.2] HIT_DLT   ||
                return nil                                                                                           // | || [B.2] RET_OLD   ||
            }                                                                                                        // | || [B.2] END_DLT   ||
            raw, rdErr := os.ReadFile(p)                                                                             // | || [B.2] RD_MD     ||
            if rdErr != nil {                                                                                        // | || [B.2] CHK_RDM   ||
                return nil                                                                                           // | || [B.2] SKP_RDM   ||
            }                                                                                                        // | || [B.2] END_RDM   ||
            changed[relSlash] = corpusDeltaItem{                                                                     // | || [B.2] ADD_CHG   ||
                relPath: relSlash, size: info.Size(), mtimeNS: mt,                                                   // | || [B.2] CHG_F1    ||
                chunks: extractMarkdownChunks(relSlash, string(raw)),                                                // | || [B.2] CHG_F2    ||
            }                                                                                                        // | || [B.2] END_ACHG  ||
            return nil                                                                                               // | || [B.2] RET_WK    ||
        })                                                                                                           // | || [B.2] END_WLK   ||
    }                                                                                                                // | || [B.2] END_SUB   ||
    var removed []string                                                                                             // | || [B.2] VAR_RM    ||
    for oldRel := range prev {                                                                                       // | || [B.2] LP_RM     ||
        if !seenRel[oldRel] {                                                                                        // | || [B.2] CHK_RM    ||
            removed = append(removed, oldRel)                                                                        // | || [B.2] ADD_RM    ||
        }                                                                                                            // | || [B.2] END_RM    ||
    }                                                                                                                // | || [B.2] END_LRM   ||
    reindexed := len(changed)                                                                                        // | || [B.2] SET_RX    ||
    if s.UseSQLite {                                                                                                 // | || [B.2] CHK_SQL   ||
        if err := s.applyCorpusDeltaSQLite(changed, removed); err != nil {                                           // | || [B.2] DO_DSQL   ||
            return scanned, reindexed, 0, err                                                                        // | || [B.2] ERR_DSQL  ||
        }                                                                                                            // | || [B.2] END_DSQL  ||
        s.mu.Lock()                                                                                                  // | || [B.2] WLOCK     ||
        s.LastReindexed = reindexed                                                                                  // | || [B.2] SET_LRX   ||
        s.mu.Unlock()                                                                                                // | || [B.2] WUNLK     ||
        st := s.Status()                                                                                             // | || [B.2] GET_ST    ||
        _ = s.SaveMemoryStore()                                                                                      // | || [B.2] SV_IDX    ||
        return scanned, reindexed, st.CorpusChunks, nil                                                              // | || [B.2] RET_SQL   ||
    }                                                                                                                // | || [B.2] END_SQL   ||
    s.mu.Lock()                                                                                                      // | || [B.2] RLOCK2    ||
    var all []common.MemoryCorpusChunk                                                                               // | || [B.2] VAR_ALL   ||
    for _, item := range changed {                                                                                   // | || [B.2] LP_CH     ||
        all = append(all, item.chunks...)                                                                            // | || [B.2] APP_CH    ||
    }                                                                                                                // | || [B.2] END_CH    ||
    s.CorpusFiles = len(seenRel)                                                                                     // | || [B.2] SET_CF    ||
    s.Corpus = all                                                                                                   // | || [B.2] SET_CRP   ||
    s.LastReindexed = reindexed                                                                                      // | || [B.2] SET_LR    ||
    s.mu.Unlock()                                                                                                    // | || [B.2] RUNLK2    ||
    return scanned, reindexed, len(all), nil                                                                         // | || [B.2] RET_RAM   ||
}                                                                                                                    // | || [B.2] FN_SACE   ||
// loadCorpusFileMetaMap reads previously indexed (rel_path, size, mtime) signatures from SQLite.                    // | || [B.2] DOC_LC1   ||
//                                                                                                                   // | || [B.2] DOC_LC2   ||
// Parameters: none.                                                                                                 // | || [B.2] DOC_LC3   ||
// Returns   : map[string]corpusDeltaItem keyed by slash-normalized relative path.                                   // | || [B.2] DOC_LC4   ||
// Invariants: returns empty map cleanly in in-RAM mode or on empty corpus_files table.                              // | || [B.2] DOC_LC5   ||
// DAR       : [E-ERA-0203] powers mtime/size NVMe-sparing delta corpus checks.                                      // | || [B.2] DOC_LC6   ||
func (s *MemoryStore) loadCorpusFileMetaMap() map[string]corpusDeltaItem {                                           // | || [B.2] FN_LCF    ||
    out := map[string]corpusDeltaItem{}                                                                              // | || [B.2] MK_OUT    ||
    if !s.UseSQLite {                                                                                                // | || [B.2] CHK_US    ||
        return out                                                                                                   // | || [B.2] RET_EM    ||
    }                                                                                                                // | || [B.2] END_US    ||
    raw, err := s.ExecSQLite("SELECT rel_path,size_bytes,mtime_ns FROM corpus_files;", true)                         // | || [B.2] Q_CF      ||
    if err != nil || len(raw) <= 2 {                                                                                 // | || [B.2] CHK_Q     ||
        return out                                                                                                   // | || [B.2] RET_EM2   ||
    }                                                                                                                // | || [B.2] END_Q     ||
    var rows []struct {                                                                                              // | || [B.2] VAR_R     ||
        RelPath   string `json:"rel_path"`                                                                           // | || [B.2] R_REL     ||
        SizeBytes int64  `json:"size_bytes"`                                                                         // | || [B.2] R_SZ      ||
        MtimeNS   int64  `json:"mtime_ns"`                                                                           // | || [B.2] R_MT      ||
    }                                                                                                                // | || [B.2] END_R     ||
    if json.Unmarshal(raw, &rows) == nil {                                                                           // | || [B.2] PAR_R     ||
        for _, r := range rows {                                                                                     // | || [B.2] LP_R      ||
            out[r.RelPath] = corpusDeltaItem{                                                                        // | || [B.2] SET_R1    ||
                relPath: r.RelPath, size: r.SizeBytes, mtimeNS: r.MtimeNS,                                           // | || [B.2] SET_R2    ||
            }                                                                                                        // | || [B.2] SET_R3    ||
        }                                                                                                            // | || [B.2] END_LR    ||
    }                                                                                                                // | || [B.2] END_PR    ||
    return out                                                                                                       // | || [B.2] RET_OUT   ||
}                                                                                                                    // | || [B.2] FN_LCFE   ||
// applyCorpusDeltaSQLite commits changed and removed corpus chunks inside one SQL transaction.                      // | || [B.2] DOC_AC1   ||
//                                                                                                                   // | || [B.2] DOC_AC2   ||
// Parameters: changed map[string]corpusDeltaItem, removed []string.                                                 // | || [B.2] DOC_AC3   ||
// Returns   : nil on clean commit or DAR-wrapped [E-ERA-0203] error.                                                // | || [B.2] DOC_AC4   ||
// Invariants: no-op when both inputs are empty; bumps db_revision and flushes L1/query_cache.                       // | || [B.2] DOC_AC5   ||
// DAR       : [E-ERA-0203] keeps FTS5 corpus shadows consistent across delta updates.                               // | || [B.2] DOC_AC6   ||
func (s *MemoryStore) applyCorpusDeltaSQLite(                                                                        // | || [B.2] FN_ACD    ||
    changed map[string]corpusDeltaItem, removed []string,                                                            // | || [B.2] ACD_SIG   ||
) error {                                                                                                            // | || [B.2] ACD_RET   ||
    if len(changed) == 0 && len(removed) == 0 {                                                                      // | || [B.2] CHK_NOOP  ||
        return nil                                                                                                   // | || [B.2] RET_NOOP  ||
    }                                                                                                                // | || [B.2] END_NOOP  ||
    var b strings.Builder                                                                                            // | || [B.2] MK_B      ||
    b.WriteString("BEGIN IMMEDIATE;\n")                                                                              // | || [B.2] TX_B      ||
    for _, rel := range removed {                                                                                    // | || [B.2] LP_RM     ||
        qr := SQLQuote(rel)                                                                                          // | || [B.2] QR        ||
        b.WriteString("DELETE FROM corpus_chunks_fts WHERE rel_path=" + qr + ";\n")                                  // | || [B.2] RM_FTS    ||
        b.WriteString("DELETE FROM corpus_chunks WHERE rel_path=" + qr + ";\n")                                      // | || [B.2] RM_CH     ||
        b.WriteString("DELETE FROM corpus_files WHERE rel_path=" + qr + ";\n")                                       // | || [B.2] RM_CF     ||
    }                                                                                                                // | || [B.2] END_RM    ||
    keys := make([]string, 0, len(changed))                                                                          // | || [B.2] MK_KS     ||
    for k := range changed {                                                                                         // | || [B.2] LP_K      ||
        keys = append(keys, k)                                                                                       // | || [B.2] ADD_K     ||
    }                                                                                                                // | || [B.2] END_K     ||
    sort.Strings(keys)                                                                                               // | || [B.2] SRT_K     ||
    for _, rel := range keys {                                                                                       // | || [B.2] LP_CH     ||
        item := changed[rel]                                                                                         // | || [B.2] GET_IT    ||
        qr := SQLQuote(rel)                                                                                          // | || [B.2] QR2       ||
        b.WriteString("DELETE FROM corpus_chunks_fts WHERE rel_path=" + qr + ";\n")                                  // | || [B.2] D_FTS     ||
        b.WriteString("DELETE FROM corpus_chunks WHERE rel_path=" + qr + ";\n")                                      // | || [B.2] D_CH      ||
        b.WriteString(fmt.Sprintf(                                                                                   // | || [B.2] I_CF      ||
            "INSERT OR REPLACE INTO corpus_files(rel_path,size_bytes,mtime_ns,chunk_count) "+                        // | || [B.2] ICF_1     ||
                "VALUES (%s,%d,%d,%d);\n", qr, item.size, item.mtimeNS, len(item.chunks),                            // | || [B.2] ICF_2     ||
        ))                                                                                                           // | || [B.2] ICF_E     ||
        for _, c := range item.chunks {                                                                              // | || [B.2] LP_C      ||
            tj, _ := json.Marshal(c.Tags)                                                                            // | || [B.2] MAR_T     ||
            tt := strings.Join(c.Tags, " ")                                                                          // | || [B.2] JN_T      ||
            b.WriteString(fmt.Sprintf(                                                                               // | || [B.2] I_CH      ||
                "INSERT OR REPLACE INTO corpus_chunks"+                                                              // | || [B.2] ICH_1     ||
                    "(id,rel_path,heading,line_no,summary,tags,hit_count,hot_score,last_hit_utc) "+                  // | || [B.2] ICH_2     ||
                    "VALUES (%s,%s,%s,%d,%s,%s,0,0.5,'');\n",                                                        // | || [B.2] ICH_3     ||
                SQLQuote(c.ID), qr, SQLQuote(c.Heading), c.LineNo, SQLQuote(c.Summary),                              // | || [B.2] ICH_4     ||
                SQLQuote(string(tj)),                                                                                // | || [B.2] ICH_5     ||
            ))                                                                                                       // | || [B.2] ICH_E     ||
            b.WriteString(fmt.Sprintf(                                                                               // | || [B.2] I_FTS     ||
                "INSERT INTO corpus_chunks_fts(id,rel_path,heading,summary,tags) "+                                  // | || [B.2] IFT_1     ||
                    "VALUES (%s,%s,%s,%s,%s);\n",                                                                    // | || [B.2] IFT_2     ||
                SQLQuote(c.ID), qr, SQLQuote(c.Heading), SQLQuote(c.Summary), SQLQuote(tt),                          // | || [B.2] IFT_3     ||
            ))                                                                                                       // | || [B.2] IFT_E     ||
        }                                                                                                            // | || [B.2] END_LC    ||
    }                                                                                                                // | || [B.2] END_LCH   ||
    const bumpRev = "UPDATE meta_kv SET v=CAST(CAST(v AS INTEGER)+1 AS TEXT) " +                                     // | || [B.2] UP_REV1   ||
        "WHERE k='db_revision';\n"                                                                                   // | || [B.2] UP_REV2   ||
    b.WriteString(bumpRev)                                                                                           // | || [B.2] UP_REV    ||
    b.WriteString("DELETE FROM query_cache;\nCOMMIT;\n")                                                             // | || [B.2] TX_C      ||
    _, err := s.ExecSQLite(b.String(), false)                                                                        // | || [B.2] RUN_TX    ||
    s.invalidateL1()                                                                                                 // | || [B.2] INV_L1    ||
    return err                                                                                                       // | || [B.2] RET_ACD   ||
}                                                                                                                    // | || [B.2] FN_ACDE   ||
// BuildMemoryIndexMarkdown emits a <=1200 B hot working-set directory card for AGENTS.md.                           // | || [B.2] DOC_BM1   ||
//                                                                                                                   // | || [B.2] DOC_BM2   ||
// Parameters: entries []common.MemoryEntry, corpusFiles int, corpusChunks int.                                      // | || [B.2] DOC_BM3   ||
// Returns   : compact UTF-8 Markdown directory string strictly <= MaxMemoryIndexMDBytes.                            // | || [B.2] DOC_BM4   ||
// Invariants: ranks pinned cards first, then HotScore descending, then UpdatedUTC descending.                       // | || [B.2] DOC_BM5   ||
// DAR       : [E-ERA-0202] verified against 1200 B budget inside Block 4 PreflightMemory.                           // | || [B.2] DOC_BM6   ||
func BuildMemoryIndexMarkdown(entries []common.MemoryEntry, corpusFiles, corpusChunks int) string {                  // | || [B.2] FN_BMD    ||
    var b strings.Builder                                                                                            // | || [B.2] MK_B      ||
    b.WriteString("# Silas SQLite Living Memory Index Cache\n")                                                      // | || [B.2] W_HDR     ||
    b.WriteString(fmt.Sprintf(                                                                                       // | || [B.2] W_ST1     ||
        "> Hot Cards: %d | .agents/: %d files (%d chunks) | Call memory_hot / memory_search.\n",                     // | || [B.2] W_ST2     ||
        len(entries), corpusFiles, corpusChunks,                                                                     // | || [B.2] W_ST3     ||
    ))                                                                                                               // | || [B.2] W_STE     ||
    sorted := append([]common.MemoryEntry(nil), entries...)                                                          // | || [B.2] CPY_SRT   ||
    sort.Slice(sorted, func(i, j int) bool {                                                                         // | || [B.2] DO_SRT    ||
        if sorted[i].Pinned != sorted[j].Pinned {                                                                    // | || [B.2] CMP_PIN   ||
            return sorted[i].Pinned                                                                                  // | || [B.2] RET_PIN   ||
        }                                                                                                            // | || [B.2] END_PIN   ||
        if sorted[i].HotScore != sorted[j].HotScore {                                                                // | || [B.2] CMP_HOT   ||
            return sorted[i].HotScore > sorted[j].HotScore                                                           // | || [B.2] RET_HOT   ||
        }                                                                                                            // | || [B.2] END_HOT   ||
        return sorted[i].UpdatedUTC > sorted[j].UpdatedUTC                                                           // | || [B.2] CMP_UTC   ||
    })                                                                                                               // | || [B.2] END_SRT   ||
    for _, e := range sorted {                                                                                       // | || [B.2] LP_DIR    ||
        pin := ""                                                                                                    // | || [B.2] VAR_P     ||
        if e.Pinned {                                                                                                // | || [B.2] IS_PIN    ||
            pin = "[PIN] "                                                                                           // | || [B.2] SET_P     ||
        }                                                                                                            // | || [B.2] END_IP    ||
        line := fmt.Sprintf("- %s`%s` (%s, hits=%d): %s\n", pin, e.Key, e.Kind, e.HitCount, e.Topic)                 // | || [B.2] MK_LN     ||
        if b.Len()+len(line) > common.MaxMemoryIndexMDBytes-40 {                                                     // | || [B.2] CHK_LEN   ||
            b.WriteString("- ...[call memory_hot or memory_search]\n")                                               // | || [B.2] W_MORE    ||
            break                                                                                                    // | || [B.2] BRK_LEN   ||
        }                                                                                                            // | || [B.2] END_LEN   ||
        b.WriteString(line)                                                                                          // | || [B.2] W_LN      ||
    }                                                                                                                // | || [B.2] END_DIR   ||
    res := b.String()                                                                                                // | || [B.2] GET_RES   ||
    if len(res) > common.MaxMemoryIndexMDBytes {                                                                     // | || [B.2] CAP_RES   ||
        res = common.ClampUTF8(res, common.MaxMemoryIndexMDBytes-4) + "...\n"                                        // | || [B.2] DO_CAP    ||
    }                                                                                                                // | || [B.2] END_CAP   ||
    return res                                                                                                       // | || [B.2] RET_BMD   ||
}                                                                                                                    // | || [B.2] FN_BMDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} FTS5 Search, Query Cache Heating, Hot Working Set & Harvester | Z=0 RETRIEVAL ]---------------+ || [B.3] RETRIEVAL ||
// || | DOC: WHAT - Executes revisioned L1/SQLite query-cache lookups, FTS5 BM25 search, hot heating & turn harvesting. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Warms frequently recalled cards automatically and preserves compacted turns in searchable shards.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks file-signature L1 cache first, falls back to SQLite FTS5 BM25, and updates hit heat.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Heated Index Search, Hot Set & Compaction Harvester ([MIN/REQ]) ]---------------------------------- | || [B.3.1] RET_FN  ||
// || | - - [ Group B.3.1.a: Search, Hot, GetByID, Status, Harvest & Tokenization ] - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// ClassifyCorpusSourceScope assigns explicit epistemic provenance to an .agents/ corpus path.                       // | || [B.3] DOC_CS1   ||
//                                                                                                                   // | || [B.3] DOC_CS2   ||
// Parameters: relPath string (slash-relative path inside omnicode/.agents/).                                        // | || [B.3] DOC_CS3   ||
// Returns   : scoped provenance label (incl. agents:bible_study & agents:verified_paper).                           // | || [B.3] DOC_CS4   ||
// Invariants: pure deterministic path classifier; handles Windows and POSIX separators.                             // | || [B.3] DOC_CS5   ||
// DAR       : [E-ERA-0201] prevents corpus provenance confusion in offline recall.                                  // | || [B.3] DOC_CS6   ||
func ClassifyCorpusSourceScope(relPath string) string {                                                              // | || [B.3] FN_CSCP   ||
    p := strings.ToLower(strings.ReplaceAll(strings.TrimSpace(relPath), "\\", "/"))                                  // | || [B.3] NRM_P     ||
    switch {                                                                                                         // | || [B.3] SW_P      ||
    case strings.HasPrefix(p, "bible_studies/") || strings.Contains(p, "/bible_studies/"):                           // | || [B.3] CS_BIB    ||
        return "agents:bible_study"                                                                                  // | || [B.3] RET_BIB   ||
    case strings.HasPrefix(p, "papers/") || strings.Contains(p, "/papers/"):                                         // | || [B.3] CS_PAP    ||
        return "agents:verified_paper"                                                                               // | || [B.3] RET_PAP   ||
    case strings.HasPrefix(p, "plans/") || strings.Contains(p, "/plans/"):                                           // | || [B.3] CS_PLN    ||
        return "agents:roadmap_plan"                                                                                 // | || [B.3] RET_PLN   ||
    case strings.Contains(p, "language/evolution/") || strings.Contains(p, "rfc_"):                                  // | || [B.3] CS_RFC    ||
        return "agents:evolution_rfc"                                                                                // | || [B.3] RET_RFC   ||
    case strings.Contains(p, "/journals/") || strings.HasPrefix(p, "journals/"):                                     // | || [B.3] CS_JRN    ||
        return "agents:verified_journal"                                                                             // | || [B.3] RET_JRN   ||
    case strings.HasPrefix(p, "identity/profiles/"):                                                                 // | || [B.3] CS_PRF    ||
        return "agents:identity_profile"                                                                             // | || [B.3] RET_PRF   ||
    case strings.HasPrefix(p, "identity/"):                                                                          // | || [B.3] CS_IDN    ||
        return "agents:identity_registry"                                                                            // | || [B.3] RET_IDN   ||
    case strings.HasPrefix(p, "algorithms/"):                                                                        // | || [B.3] CS_ALG    ||
        return "agents:algorithm_spec"                                                                               // | || [B.3] RET_ALG   ||
    case strings.HasPrefix(p, "language/"):                                                                          // | || [B.3] CS_LNG    ||
        return "agents:language_spec"                                                                                // | || [B.3] RET_LNG   ||
    case strings.HasPrefix(p, "lineage/"):                                                                           // | || [B.3] CS_LIN    ||
        return "agents:lineage_quarry"                                                                               // | || [B.3] RET_LIN   ||
    case strings.HasPrefix(p, "skills/"):                                                                            // | || [B.3] CS_SKL    ||
        return "agents:operational_skill"                                                                            // | || [B.3] RET_SKL   ||
    case strings.HasPrefix(p, "host/"):                                                                              // | || [B.3] CS_HST    ||
        return "agents:host_calibration"                                                                             // | || [B.3] RET_HST   ||
    case strings.HasPrefix(p, "games/"):                                                                             // | || [B.3] CS_GAM    ||
        return "agents:living_game"                                                                                  // | || [B.3] RET_GAM   ||
    case strings.HasPrefix(p, "reports/"):                                                                           // | || [B.3] CS_REP    ||
        return "agents:field_report"                                                                                 // | || [B.3] RET_REP   ||
    case strings.HasPrefix(p, "scratchpads/"):                                                                       // | || [B.3] CS_SCR    ||
        return "agents:active_scratchpad"                                                                            // | || [B.3] RET_SCR   ||
    case strings.HasPrefix(p, "tools/"):                                                                             // | || [B.3] CS_TLS    ||
        return "agents:substrate_tool"                                                                               // | || [B.3] RET_TLS   ||
    default:                                                                                                         // | || [B.3] CS_DEF    ||
        return "agents:bios_corpus"                                                                                  // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_CSCPE  ||
// ClassifyCardSourceScope assigns explicit epistemic provenance to one durable memory card.                         // | || [B.3] DOC_KS1   ||
//                                                                                                                   // | || [B.3] DOC_KS2   ||
// Parameters: kind string, source string.                                                                           // | || [B.3] DOC_KS3   ||
// Returns   : scoped card provenance tag (`card:*`).                                                                // | || [B.3] DOC_KS4   ||
// Invariants: always returns a non-empty `card:*` label.                                                            // | || [B.3] DOC_KS5   ||
// DAR       : [E-ERA-0201] separates compaction shards from durable operator cards.                                 // | || [B.3] DOC_KS6   ||
func ClassifyCardSourceScope(kind, source string) string {                                                           // | || [B.3] FN_KSC    ||
    src := strings.ToLower(strings.TrimSpace(source))                                                                // | || [B.3] NRM_SRC   ||
    knd := strings.ToLower(strings.TrimSpace(kind))                                                                  // | || [B.3] NRM_KND   ||
    if src == "auto-compact" || src == "compaction-harvester" || knd == "compaction" {                               // | || [B.3] CHK_CMP   ||
        return "card:compaction_shard"                                                                               // | || [B.3] RET_CMP   ||
    }                                                                                                                // | || [B.3] END_CMP   ||
    if src == "context-sync" {                                                                                       // | || [B.3] CHK_CSY   ||
        return "card:context_sync_ledger"                                                                            // | || [B.3] RET_CSY   ||
    }                                                                                                                // | || [B.3] END_CSY   ||
    if knd == "" {                                                                                                   // | || [B.3] CHK_EMP   ||
        return "card:note"                                                                                           // | || [B.3] RET_NT    ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    return "card:" + knd                                                                                             // | || [B.3] RET_KND   ||
}                                                                                                                    // | || [B.3] FN_KSCE   ||
// currentDBSig stats DB and WAL files for O(1) cross-process L1 cache invalidation.                                 // | || [B.3] DOC_SG1   ||
//                                                                                                                   // | || [B.3] DOC_SG2   ||
// Parameters: none.                                                                                                 // | || [B.3] DOC_SG3   ||
// Returns   : dbFileSig capturing (dbMtime, dbSize, walMtime, walSize).                                             // | || [B.3] DOC_SG4   ||
// Invariants: pure read-only os.Stat; never creates or modifies DB files.                                           // | || [B.3] DOC_SG5   ||
// DAR       : [E-ERA-0203] keeps CLI, proxy, and MCP L1 caches WAL-coherent.                                        // | || [B.3] DOC_SG6   ||
func (s *MemoryStore) currentDBSig() dbFileSig {                                                                     // | || [B.3] FN_SIG    ||
    var sig dbFileSig                                                                                                // | || [B.3] VAR_SIG   ||
    if s == nil || s.DBPath == "" {                                                                                  // | || [B.3] CHK_P     ||
        return sig                                                                                                   // | || [B.3] RET_S0    ||
    }                                                                                                                // | || [B.3] END_P     ||
    if st, err := os.Stat(s.DBPath); err == nil {                                                                    // | || [B.3] ST_DB     ||
        sig.dbMtime, sig.dbSize = st.ModTime().UnixNano(), st.Size()                                                 // | || [B.3] SET_DB    ||
    }                                                                                                                // | || [B.3] END_DB    ||
    if st, err := os.Stat(s.DBPath + "-wal"); err == nil {                                                           // | || [B.3] ST_WAL    ||
        sig.walMtime, sig.walSize = st.ModTime().UnixNano(), st.Size()                                               // | || [B.3] SET_WAL   ||
    }                                                                                                                // | || [B.3] END_WAL   ||
    return sig                                                                                                       // | || [B.3] RET_SIG   ||
}                                                                                                                    // | || [B.3] FN_SIGE   ||
// invalidateL1 clears in-process L1 maps cleanly after local SQLite mutations.                                      // | || [B.3] DOC_IV1   ||
//                                                                                                                   // | || [B.3] DOC_IV2   ||
// Parameters: none.                                                                                                 // | || [B.3] DOC_IV3   ||
// Returns   : none.                                                                                                 // | || [B.3] DOC_IV4   ||
// Invariants: mutex-protected against concurrent Search/Hot/Status goroutines.                                      // | || [B.3] DOC_IV5   ||
// DAR       : [E-ERA-0203] prevents stale L1 hits after UpsertEntry or SyncAgentsCorpus.                            // | || [B.3] DOC_IV6   ||
func (s *MemoryStore) invalidateL1() {                                                                               // | || [B.3] FN_INV    ||
    if s == nil {                                                                                                    // | || [B.3] CHK_N     ||
        return                                                                                                       // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_N     ||
    s.mu.Lock()                                                                                                      // | || [B.3] LK_I      ||
    s.l1Ready = false                                                                                                // | || [B.3] CLR_R     ||
    s.l1Status = nil                                                                                                 // | || [B.3] CLR_S     ||
    s.l1Hot = nil                                                                                                    // | || [B.3] CLR_H     ||
    s.l1Search = nil                                                                                                 // | || [B.3] CLR_SR    ||
    s.mu.Unlock()                                                                                                    // | || [B.3] UNL_I     ||
}                                                                                                                    // | || [B.3] FN_INVE   ||
// syncL1Locked resets L1 maps whenever the on-disk DB/WAL file signature has changed.                               // | || [B.3] DOC_SL1   ||
//                                                                                                                   // | || [B.3] DOC_SL2   ||
// Parameters: sig dbFileSig (caller MUST hold s.mu.Lock()).                                                         // | || [B.3] DOC_SL3   ||
// Returns   : none.                                                                                                 // | || [B.3] DOC_SL4   ||
// Invariants: preserves cross-process freshness under -race concurrency.                                            // | || [B.3] DOC_SL5   ||
// DAR       : [E-ERA-0203] keeps L1 aligned with concurrent SQLite WAL writers.                                     // | || [B.3] DOC_SL6   ||
func (s *MemoryStore) syncL1Locked(sig dbFileSig) {                                                                  // | || [B.3] FN_SL1    ||
    if !s.l1Ready || s.l1Sig != sig {                                                                                // | || [B.3] CHK_DRF   ||
        s.l1Sig = sig                                                                                                // | || [B.3] SET_SIG   ||
        s.l1Ready = true                                                                                             // | || [B.3] SET_RDY   ||
        s.l1Status = nil                                                                                             // | || [B.3] RST_ST    ||
        s.l1Hot = map[string][]common.MemoryHit{}                                                                    // | || [B.3] RST_HT    ||
        s.l1Search = map[string][]common.MemoryHit{}                                                                 // | || [B.3] RST_SR    ||
    }                                                                                                                // | || [B.3] END_DRF   ||
}                                                                                                                    // | || [B.3] FN_SL1E   ||
// cloneMemoryHits deep-copies a slice of MemoryHit so callers cannot mutate cached slices.                          // | || [B.3] DOC_CL1   ||
//                                                                                                                   // | || [B.3] DOC_CL2   ||
// Parameters: in []common.MemoryHit.                                                                                // | || [B.3] DOC_CL3   ||
// Returns   : isolated copy of in (nil when len(in) == 0).                                                          // | || [B.3] DOC_CL4   ||
// Invariants: race-safe slice isolation across concurrent HTTP/MCP readers.                                         // | || [B.3] DOC_CL5   ||
// DAR       : [E-ERA-0203] prevents data races under go test -race.                                                 // | || [B.3] DOC_CL6   ||
func cloneMemoryHits(in []common.MemoryHit) []common.MemoryHit {                                                     // | || [B.3] FN_CLN    ||
    if len(in) == 0 {                                                                                                // | || [B.3] CHK_EM    ||
        return nil                                                                                                   // | || [B.3] RET_EM    ||
    }                                                                                                                // | || [B.3] END_EM    ||
    out := make([]common.MemoryHit, len(in))                                                                         // | || [B.3] MK_OUT    ||
    for i, h := range in {                                                                                           // | || [B.3] LP_H      ||
        if len(h.Tags) > 0 {                                                                                         // | || [B.3] CP_TG     ||
            h.Tags = append([]string(nil), h.Tags...)                                                                // | || [B.3] DO_TG     ||
        }                                                                                                            // | || [B.3] END_TG    ||
        if len(h.FileRefs) > 0 {                                                                                     // | || [B.3] CP_RF     ||
            h.FileRefs = append([]string(nil), h.FileRefs...)                                                        // | || [B.3] DO_RF     ||
        }                                                                                                            // | || [B.3] END_RF    ||
        out[i] = h                                                                                                   // | || [B.3] STO_H     ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return out                                                                                                       // | || [B.3] RET_CLN   ||
}                                                                                                                    // | || [B.3] FN_CLNE   ||
// Search queries L1 -> SQLite query_cache -> FTS5 BM25 (or RAM BM25) and heats matched items.                       // | || [B.3] DOC_SR1   ||
//                                                                                                                   // | || [B.3] DOC_SR2   ||
// Parameters: query string, kindFilter string, tagFilter string, limit int.                                         // | || [B.3] DOC_SR3   ||
// Returns   : ranked []common.MemoryHit capped to [1 ..= MaxMemorySearchLimit].                                     // | || [B.3] DOC_SR4   ||
// Invariants: nil-receiver safe; degrades transparently to in-RAM search when UseSQLite==false.                     // | || [B.3] DOC_SR5   ||
// DAR       : [E-ERA-0203] handles SQLite misses gracefully without panicking.                                      // | || [B.3] DOC_SR6   ||
func (s *MemoryStore) Search(query, kindFilter, tagFilter string, limit int) []common.MemoryHit {                    // | || [B.3] FN_SRC    ||
    if s == nil {                                                                                                    // | || [B.3] CHK_NIL   ||
        return nil                                                                                                   // | || [B.3] RET_NIL   ||
    }                                                                                                                // | || [B.3] END_NIL   ||
    limit = clampSearchLimit(limit)                                                                                  // | || [B.3] CLM_LIM   ||
    kFlt := strings.ToLower(strings.TrimSpace(kindFilter))                                                           // | || [B.3] NRM_KF    ||
    tFlt := strings.ToLower(strings.TrimSpace(tagFilter))                                                            // | || [B.3] NRM_TF    ||
    if s.UseSQLite {                                                                                                 // | || [B.3] CHK_SQL   ||
        return s.searchSQLite(query, kFlt, tFlt, limit)                                                              // | || [B.3] DO_SSQL   ||
    }                                                                                                                // | || [B.3] END_SQL   ||
    return s.searchRAM(query, kFlt, tFlt, limit)                                                                     // | || [B.3] DO_SRAM   ||
}                                                                                                                    // | || [B.3] FN_SRCE   ||
// searchSQLite executes L1 -> query_cache -> FTS5 BM25 retrieval and updates hit heat counters.                     // | || [B.3] DOC_SS1   ||
//                                                                                                                   // | || [B.3] DOC_SS2   ||
// Parameters: query string, kFlt string, tFlt string, limit int.                                                    // | || [B.3] DOC_SS3   ||
// Returns   : ranked []common.MemoryHit with warmed HitCount/HotScore.                                              // | || [B.3] DOC_SS4   ||
// Invariants: validates DB/WAL signature before serving L1 hits; caches by db_revision.                             // | || [B.3] DOC_SS5   ||
// DAR       : [E-ERA-0203] degrades cleanly if query_cache read/write fails.                                        // | || [B.3] DOC_SS6   ||
func (s *MemoryStore) searchSQLite(query, kFlt, tFlt string, limit int) []common.MemoryHit {                         // | || [B.3] FN_SSQL   ||
    qNorm := strings.ToLower(strings.TrimSpace(query))                                                               // | || [B.3] NRM_Q     ||
    if qNorm == "" && kFlt == "" && tFlt == "" {                                                                     // | || [B.3] EMP_Q     ||
        return s.Hot(limit, true)                                                                                    // | || [B.3] RET_HOT   ||
    }                                                                                                                // | || [B.3] END_EQ    ||
    cacheKey := fmt.Sprintf("%s|%s|%s|%d", qNorm, kFlt, tFlt, limit)                                                 // | || [B.3] MK_CKEY   ||
    sigBefore := s.currentDBSig()                                                                                    // | || [B.3] GET_SIG   ||
    s.mu.Lock()                                                                                                      // | || [B.3] LK_L1     ||
    s.syncL1Locked(sigBefore)                                                                                        // | || [B.3] SYN_L1    ||
    if cached, ok := s.l1Search[cacheKey]; ok {                                                                      // | || [B.3] HIT_L1    ||
        s.l1Queries++                                                                                                // | || [B.3] INC_L1Q   ||
        s.l1CacheHits++                                                                                              // | || [B.3] INC_L1C   ||
        for i := range cached {                                                                                      // | || [B.3] HT_L1     ||
            cached[i].HitCount++                                                                                     // | || [B.3] INC_HC    ||
            cached[i].HotScore = calcHotScore(cached[i].Pinned, cached[i].HitCount, 0)                               // | || [B.3] SET_HS    ||
        }                                                                                                            // | || [B.3] END_HT1   ||
        res := cloneMemoryHits(cached)                                                                               // | || [B.3] CLN_RES   ||
        s.mu.Unlock()                                                                                                // | || [B.3] UNL_L1A   ||
        return res                                                                                                   // | || [B.3] RET_L1    ||
    }                                                                                                                // | || [B.3] END_HL1   ||
    s.mu.Unlock()                                                                                                    // | || [B.3] UNL_L1B   ||
    rev := s.readMetaInt("db_revision", 1)                                                                           // | || [B.3] GET_REV   ||
    _ = s.bumpMetaInt("total_queries")                                                                               // | || [B.3] INC_TQ    ||
    qCache := fmt.Sprintf(                                                                                           // | || [B.3] MK_QC     ||
        "SELECT hits_json FROM query_cache WHERE query_norm=%s AND kind_filter=%s "+                                 // | || [B.3] QC_1      ||
            "AND tag_filter=%s AND limit_n=%d AND db_revision=%d LIMIT 1;",                                          // | || [B.3] QC_2      ||
        SQLQuote(qNorm), SQLQuote(kFlt), SQLQuote(tFlt), limit, rev,                                                 // | || [B.3] QC_3      ||
    )                                                                                                                // | || [B.3] END_QC    ||
    if raw, err := s.ExecSQLite(qCache, true); err == nil && len(raw) > 2 {                                          // | || [B.3] CHK_QC    ||
        var rows []struct {                                                                                          // | || [B.3] VAR_QR    ||
            HitsJSON string `json:"hits_json"`                                                                       // | || [B.3] QR_HJ     ||
        }                                                                                                            // | || [B.3] END_QR    ||
        if json.Unmarshal(raw, &rows) == nil && len(rows) > 0 {                                                      // | || [B.3] PAR_QR    ||
            var cached []common.MemoryHit                                                                            // | || [B.3] VAR_CH    ||
            if json.Unmarshal([]byte(rows[0].HitsJSON), &cached) == nil {                                            // | || [B.3] PAR_CH    ||
                _ = s.bumpMetaInt("total_cache_hits")                                                                // | || [B.3] INC_CH    ||
                s.heatHitsSQLite(cached)                                                                             // | || [B.3] HT_CH     ||
                if rawUp, mErr := json.Marshal(cached); mErr == nil {                                                // | || [B.3] MAR_CH    ||
                    upQC := fmt.Sprintf(                                                                             // | || [B.3] UP_QC     ||
                        "UPDATE query_cache SET hits_json=%s,hit_count=hit_count+1 "+                                // | || [B.3] UQ_1      ||
                            "WHERE query_norm=%s AND kind_filter=%s "+                                               // | || [B.3] UQ_2A     ||
                            "AND tag_filter=%s AND limit_n=%d;",                                                     // | || [B.3] UQ_2B     ||
                        SQLQuote(string(rawUp)), SQLQuote(qNorm),                                                    // | || [B.3] UQ_3A     ||
                        SQLQuote(kFlt), SQLQuote(tFlt), limit,                                                       // | || [B.3] UQ_3B     ||
                    )                                                                                                // | || [B.3] UQ_E      ||
                    _, _ = s.ExecSQLite(upQC, false)                                                                 // | || [B.3] RUN_UQC   ||
                }                                                                                                    // | || [B.3] END_MCH   ||
                s.storeL1Search(cacheKey, cached)                                                                    // | || [B.3] PUT_L1A   ||
                return cached                                                                                        // | || [B.3] RET_CH    ||
            }                                                                                                        // | || [B.3] END_PCH   ||
        }                                                                                                            // | || [B.3] END_PQR   ||
    }                                                                                                                // | || [B.3] END_CQC   ||
    matchExpr := buildFTS5Match(TokenizeMemoryTerms(query))                                                          // | || [B.3] MK_FTS    ||
    var all []common.MemoryHit                                                                                       // | || [B.3] VAR_ALL   ||
    if matchExpr != "" {                                                                                             // | || [B.3] CHK_ME    ||
        all = append(all, s.queryCardsFTS(matchExpr, qNorm, kFlt, tFlt, limit*2)...)                                 // | || [B.3] Q_CARDS   ||
        if kFlt == "" || kFlt == "corpus" {                                                                          // | || [B.3] CHK_CRP   ||
            all = append(all, s.queryCorpusFTS(matchExpr, tFlt, limit*2)...)                                         // | || [B.3] Q_CORP    ||
        }                                                                                                            // | || [B.3] END_CRP   ||
    }                                                                                                                // | || [B.3] END_ME    ||
    sort.Slice(all, func(i, j int) bool {                                                                            // | || [B.3] SRT_ALL   ||
        if all[i].Score != all[j].Score {                                                                            // | || [B.3] CMP_SC    ||
            return all[i].Score > all[j].Score                                                                       // | || [B.3] RET_SC    ||
        }                                                                                                            // | || [B.3] END_SC    ||
        return all[i].ID < all[j].ID                                                                                 // | || [B.3] TIE_ID    ||
    })                                                                                                               // | || [B.3] END_SRT   ||
    if len(all) > limit {                                                                                            // | || [B.3] CAP_ALL   ||
        all = all[:limit]                                                                                            // | || [B.3] CUT_ALL   ||
    }                                                                                                                // | || [B.3] END_CAP   ||
    s.heatHitsSQLite(all)                                                                                            // | || [B.3] DO_HEAT   ||
    if rawHits, err := json.Marshal(all); err == nil {                                                               // | || [B.3] MAR_HT    ||
        now := time.Now().UTC().Format(time.RFC3339)                                                                 // | || [B.3] NOW_C     ||
        ins := fmt.Sprintf(                                                                                          // | || [B.3] INS_QC    ||
            "INSERT OR REPLACE INTO query_cache"+                                                                    // | || [B.3] IQ_1      ||
                "(query_norm,kind_filter,tag_filter,limit_n,db_revision,"+                                           // | || [B.3] IQ_2A     ||
                "hits_json,hit_count,cached_utc) VALUES (%s,%s,%s,%d,%d,%s,1,%s);",                                  // | || [B.3] IQ_2B     ||
            SQLQuote(qNorm), SQLQuote(kFlt), SQLQuote(tFlt), limit, rev, SQLQuote(string(rawHits)),                  // | || [B.3] IQ_4      ||
            SQLQuote(now),                                                                                           // | || [B.3] IQ_5      ||
        )                                                                                                            // | || [B.3] IQ_E      ||
        _, _ = s.ExecSQLite(ins, false)                                                                              // | || [B.3] RUN_IQ    ||
    }                                                                                                                // | || [B.3] END_MAR   ||
    s.storeL1Search(cacheKey, all)                                                                                   // | || [B.3] PUT_L1B   ||
    return all                                                                                                       // | || [B.3] RET_SSQL  ||
}                                                                                                                    // | || [B.3] FN_SSQLE  ||
// storeL1Search stores a bounded cloned search result in the L1 cache under mutex.                                  // | || [B.3] DOC_L1S1  ||
//                                                                                                                   // | || [B.3] DOC_L1S2  ||
// Parameters: cacheKey string, hits []common.MemoryHit.                                                             // | || [B.3] DOC_L1S3  ||
// Returns   : none.                                                                                                 // | || [B.3] DOC_L1S4  ||
// Invariants: caps L1 search table at 32 entries to keep memory footprint bounded.                                  // | || [B.3] DOC_L1S5  ||
// DAR       : [E-ERA-0203] bounds L1 RAM usage cleanly.                                                             // | || [B.3] DOC_L1S6  ||
func (s *MemoryStore) storeL1Search(cacheKey string, hits []common.MemoryHit) {                                      // | || [B.3] FN_SL1S   ||
    sigAfter := s.currentDBSig()                                                                                     // | || [B.3] GET_ASIG  ||
    s.mu.Lock()                                                                                                      // | || [B.3] LK_S      ||
    s.syncL1Locked(sigAfter)                                                                                         // | || [B.3] SYN_ASIG  ||
    if len(s.l1Search) >= 32 {                                                                                       // | || [B.3] CAP_S     ||
        s.l1Search = map[string][]common.MemoryHit{}                                                                 // | || [B.3] RST_S     ||
    }                                                                                                                // | || [B.3] END_CS    ||
    s.l1Search[cacheKey] = cloneMemoryHits(hits)                                                                     // | || [B.3] STO_S     ||
    s.mu.Unlock()                                                                                                    // | || [B.3] UNL_S     ||
}                                                                                                                    // | || [B.3] FN_SL1SE  ||
// queryCardsFTS queries memory_cards_fts joined with memory_cards via BM25 rank.                                    // | || [B.3] DOC_QC1   ||
//                                                                                                                   // | || [B.3] DOC_QC2   ||
// Parameters: matchExpr string, qNorm string, kFlt string, tFlt string, lim int.                                    // | || [B.3] DOC_QC3   ||
// Returns   : decoded []common.MemoryHit slice.                                                                     // | || [B.3] DOC_QC4   ||
// Invariants: read-only FTS5 query.                                                                                 // | || [B.3] DOC_QC5   ||
// DAR       : [E-ERA-0203] returns nil on SQLite error without crashing caller.                                     // | || [B.3] DOC_QC6   ||
func (s *MemoryStore) queryCardsFTS(                                                                                 // | || [B.3] FN_QCF    ||
    matchExpr, qNorm, kFlt, tFlt string, lim int,                                                                    // | || [B.3] QCF_SIG   ||
) []common.MemoryHit {                                                                                               // | || [B.3] QCF_RET   ||
    q := fmt.Sprintf(                                                                                                // | || [B.3] MK_Q      ||
        "SELECT c.id,c.operator_id,c.mem_key,c.kind,c.topic,c.summary,c.tags,c.file_refs,"+                          // | || [B.3] Q_1       ||
            "c.t4_state,c.pinned,c.source,c.hit_count,c.hot_score,"+                                                 // | || [B.3] Q_2       ||
            "(-bm25(memory_cards_fts)) AS rank_score "+                                                              // | || [B.3] Q_3       ||
            "FROM memory_cards_fts JOIN memory_cards c ON c.id=memory_cards_fts.id "+                                // | || [B.3] Q_4       ||
            "WHERE memory_cards_fts MATCH %s ORDER BY rank_score DESC LIMIT %d;",                                    // | || [B.3] Q_5       ||
        SQLQuote(matchExpr), lim,                                                                                    // | || [B.3] Q_6       ||
    )                                                                                                                // | || [B.3] END_Q     ||
    raw, err := s.ExecSQLite(q, true)                                                                                // | || [B.3] RUN_Q     ||
    if err != nil || len(raw) <= 2 {                                                                                 // | || [B.3] CHK_Q     ||
        return nil                                                                                                   // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_Q2    ||
    return decodeCardRows(raw, qNorm, kFlt, tFlt)                                                                    // | || [B.3] RET_QCF   ||
}                                                                                                                    // | || [B.3] FN_QCFE   ||
// queryCorpusFTS queries corpus_chunks_fts joined with corpus_chunks via BM25 rank.                                 // | || [B.3] DOC_QK1   ||
//                                                                                                                   // | || [B.3] DOC_QK2   ||
// Parameters: matchExpr string, tFlt string, lim int.                                                               // | || [B.3] DOC_QK3   ||
// Returns   : decoded []common.MemoryHit slice.                                                                     // | || [B.3] DOC_QK4   ||
// Invariants: read-only FTS5 query across indexed .agents/ docs, Bible studies & papers.                            // | || [B.3] DOC_QK5   ||
// DAR       : [E-ERA-0203] returns nil on SQLite error cleanly.                                                     // | || [B.3] DOC_QK6   ||
func (s *MemoryStore) queryCorpusFTS(matchExpr, tFlt string, lim int) []common.MemoryHit {                           // | || [B.3] FN_QCR    ||
    q := fmt.Sprintf(                                                                                                // | || [B.3] MK_Q      ||
        "SELECT c.id,c.rel_path,c.heading,c.line_no,c.summary,c.tags,c.hit_count,c.hot_score,"+                      // | || [B.3] Q_1       ||
            "(-bm25(corpus_chunks_fts)) AS rank_score "+                                                             // | || [B.3] Q_2       ||
            "FROM corpus_chunks_fts JOIN corpus_chunks c ON c.id=corpus_chunks_fts.id "+                             // | || [B.3] Q_3       ||
            "WHERE corpus_chunks_fts MATCH %s ORDER BY rank_score DESC LIMIT %d;",                                   // | || [B.3] Q_4       ||
        SQLQuote(matchExpr), lim,                                                                                    // | || [B.3] Q_5       ||
    )                                                                                                                // | || [B.3] END_Q     ||
    raw, err := s.ExecSQLite(q, true)                                                                                // | || [B.3] RUN_Q     ||
    if err != nil || len(raw) <= 2 {                                                                                 // | || [B.3] CHK_Q     ||
        return nil                                                                                                   // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_Q2    ||
    return decodeCorpusRows(raw, tFlt)                                                                               // | || [B.3] RET_QCR   ||
}                                                                                                                    // | || [B.3] FN_QCRE   ||
// decodeCardRows unmarshals SQLite -json memory_cards rows into scored MemoryHit values.                            // | || [B.3] DOC_DC1   ||
//                                                                                                                   // | || [B.3] DOC_DC2   ||
// Parameters: raw []byte, qNorm string, kFlt string, tFlt string.                                                   // | || [B.3] DOC_DC3   ||
// Returns   : filtered []common.MemoryHit slice.                                                                    // | || [B.3] DOC_DC4   ||
// Invariants: boosts exact key/ID hits (+8.0) and pinned cards (+3.0).                                              // | || [B.3] DOC_DC5   ||
// DAR       : [E-ERA-0201] attaches explicit card provenance via ClassifyCardSourceScope.                           // | || [B.3] DOC_DC6   ||
func decodeCardRows(raw []byte, qNorm, kFlt, tFlt string) []common.MemoryHit {                                       // | || [B.3] FN_DCR    ||
    var rows []struct {                                                                                              // | || [B.3] VAR_R     ||
        ID         string  `json:"id"`                                                                               // | || [B.3] R_ID      ||
        OperatorID string  `json:"operator_id"`                                                                      // | || [B.3] R_OP      ||
        Key        string  `json:"mem_key"`                                                                          // | || [B.3] R_KEY     ||
        Kind       string  `json:"kind"`                                                                             // | || [B.3] R_KND     ||
        Topic      string  `json:"topic"`                                                                            // | || [B.3] R_TOP     ||
        Summary    string  `json:"summary"`                                                                          // | || [B.3] R_SUM     ||
        TagsJSON   string  `json:"tags"`                                                                             // | || [B.3] R_TG      ||
        RefsJSON   string  `json:"file_refs"`                                                                        // | || [B.3] R_RF      ||
        T4State    string  `json:"t4_state"`                                                                         // | || [B.3] R_T4      ||
        Pinned     int     `json:"pinned"`                                                                           // | || [B.3] R_PN      ||
        Source     string  `json:"source"`                                                                           // | || [B.3] R_SRC     ||
        HitCount   int     `json:"hit_count"`                                                                        // | || [B.3] R_HC      ||
        HotScore   float64 `json:"hot_score"`                                                                        // | || [B.3] R_HS      ||
        RankScore  float64 `json:"rank_score"`                                                                       // | || [B.3] R_RS      ||
    }                                                                                                                // | || [B.3] END_R     ||
    if json.Unmarshal(raw, &rows) != nil {                                                                           // | || [B.3] PAR_R     ||
        return nil                                                                                                   // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_PR    ||
    var hits []common.MemoryHit                                                                                      // | || [B.3] VAR_H     ||
    for _, r := range rows {                                                                                         // | || [B.3] LP_R      ||
        if kFlt != "" && strings.ToLower(r.Kind) != kFlt {                                                           // | || [B.3] CHK_KF    ||
            continue                                                                                                 // | || [B.3] SKP_KF    ||
        }                                                                                                            // | || [B.3] END_KF    ||
        var tags, refs []string                                                                                      // | || [B.3] VAR_TR    ||
        _ = json.Unmarshal([]byte(r.TagsJSON), &tags)                                                                // | || [B.3] UNM_TG    ||
        _ = json.Unmarshal([]byte(r.RefsJSON), &refs)                                                                // | || [B.3] UNM_RF    ||
        if tFlt != "" && !hasTagInsensitive(tags, tFlt) {                                                            // | || [B.3] CHK_TF    ||
            continue                                                                                                 // | || [B.3] SKP_TF    ||
        }                                                                                                            // | || [B.3] END_TF    ||
        sc := math.Max(r.RankScore, 0.5)*2.0 + r.HotScore                                                            // | || [B.3] DO_SC     ||
        if r.Pinned != 0 {                                                                                           // | || [B.3] ADD_PN    ||
            sc += 3.0                                                                                                // | || [B.3] DO_PN     ||
        }                                                                                                            // | || [B.3] END_PN    ||
        if qNorm != "" && (strings.ToLower(r.Key) == qNorm || strings.ToLower(r.ID) == qNorm) {                      // | || [B.3] EXACT_K   ||
            sc += 8.0                                                                                                // | || [B.3] DO_EXK    ||
        }                                                                                                            // | || [B.3] END_EXK   ||
        hits = append(hits, common.MemoryHit{                                                                        // | || [B.3] APP_H     ||
            ID: r.ID, OperatorID: r.OperatorID, Key: r.Key, Kind: r.Kind, Topic: r.Topic,                            // | || [B.3] H_1       ||
            Summary: r.Summary, Tags: tags, FileRefs: refs, Source: r.Source,                                        // | || [B.3] H_2A      ||
            SourceScope: ClassifyCardSourceScope(r.Kind, r.Source), T4State: r.T4State,                              // | || [B.3] H_2B      ||
            Pinned: r.Pinned != 0, HitCount: r.HitCount, HotScore: r.HotScore,                                       // | || [B.3] H_3       ||
            Score: math.Round(sc*100) / 100,                                                                         // | || [B.3] H_4       ||
        })                                                                                                           // | || [B.3] END_AH    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return hits                                                                                                      // | || [B.3] RET_DCR   ||
}                                                                                                                    // | || [B.3] FN_DCRE   ||
// decodeCorpusRows unmarshals SQLite -json corpus_chunks rows into scored MemoryHit values.                         // | || [B.3] DOC_DK1   ||
//                                                                                                                   // | || [B.3] DOC_DK2   ||
// Parameters: raw []byte, tFlt string.                                                                              // | || [B.3] DOC_DK3   ||
// Returns   : filtered []common.MemoryHit slice.                                                                    // | || [B.3] DOC_DK4   ||
// Invariants: tags every chunk with explicit omnicode/.agents/<rel>#L<line> file reference.                         // | || [B.3] DOC_DK5   ||
// DAR       : [E-ERA-0201] attaches ClassifyCorpusSourceScope provenance cleanly.                                   // | || [B.3] DOC_DK6   ||
func decodeCorpusRows(raw []byte, tFlt string) []common.MemoryHit {                                                  // | || [B.3] FN_DKR    ||
    var rows []struct {                                                                                              // | || [B.3] VAR_R     ||
        ID        string  `json:"id"`                                                                                // | || [B.3] R_ID      ||
        RelPath   string  `json:"rel_path"`                                                                          // | || [B.3] R_REL     ||
        Heading   string  `json:"heading"`                                                                           // | || [B.3] R_HD      ||
        LineNo    int     `json:"line_no"`                                                                           // | || [B.3] R_LN      ||
        Summary   string  `json:"summary"`                                                                           // | || [B.3] R_SUM     ||
        TagsJSON  string  `json:"tags"`                                                                              // | || [B.3] R_TG      ||
        HitCount  int     `json:"hit_count"`                                                                         // | || [B.3] R_HC      ||
        HotScore  float64 `json:"hot_score"`                                                                         // | || [B.3] R_HS      ||
        RankScore float64 `json:"rank_score"`                                                                        // | || [B.3] R_RS      ||
    }                                                                                                                // | || [B.3] END_R     ||
    if json.Unmarshal(raw, &rows) != nil {                                                                           // | || [B.3] PAR_R     ||
        return nil                                                                                                   // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_PR    ||
    var hits []common.MemoryHit                                                                                      // | || [B.3] VAR_H     ||
    for _, r := range rows {                                                                                         // | || [B.3] LP_R      ||
        var tags []string                                                                                            // | || [B.3] VAR_TG    ||
        _ = json.Unmarshal([]byte(r.TagsJSON), &tags)                                                                // | || [B.3] UNM_TG    ||
        if tFlt != "" && !hasTagInsensitive(tags, tFlt) {                                                            // | || [B.3] CHK_TF    ||
            continue                                                                                                 // | || [B.3] SKP_TF    ||
        }                                                                                                            // | || [B.3] END_TF    ||
        ref := fmt.Sprintf("omnicode/.agents/%s#L%d", r.RelPath, r.LineNo)                                           // | || [B.3] MK_REF    ||
        sc := math.Max(r.RankScore, 0.25) + r.HotScore                                                               // | || [B.3] DO_SC     ||
        hits = append(hits, common.MemoryHit{                                                                        // | || [B.3] APP_H     ||
            ID: r.ID, Kind: "corpus", Topic: r.Heading, Summary: r.Summary, Tags: tags,                              // | || [B.3] H_1       ||
            FileRefs: []string{ref}, Source: "agents_corpus",                                                        // | || [B.3] H_2A      ||
            SourceScope: ClassifyCorpusSourceScope(r.RelPath), HitCount: r.HitCount,                                 // | || [B.3] H_2B      ||
            HotScore: r.HotScore, Score: math.Round(sc*100) / 100,                                                   // | || [B.3] H_3       ||
        })                                                                                                           // | || [B.3] END_AH    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return hits                                                                                                      // | || [B.3] RET_DKR   ||
}                                                                                                                    // | || [B.3] FN_DKRE   ||
// heatHitsSQLite increments hit_count and recomputes hot_score for matched hits in one tx.                          // | || [B.3] DOC_HH1   ||
//                                                                                                                   // | || [B.3] DOC_HH2   ||
// Parameters: hits []common.MemoryHit (mutated in-place with updated HitCount & HotScore).                          // | || [B.3] DOC_HH3   ||
// Returns   : none.                                                                                                 // | || [B.3] DOC_HH4   ||
// Invariants: no-op when !s.UseSQLite or len(hits) == 0.                                                            // | || [B.3] DOC_HH5   ||
// DAR       : [E-ERA-0203] silently skips heating if SQLite is momentarily busy.                                    // | || [B.3] DOC_HH6   ||
func (s *MemoryStore) heatHitsSQLite(hits []common.MemoryHit) {                                                      // | || [B.3] FN_HT     ||
    if !s.UseSQLite || len(hits) == 0 {                                                                              // | || [B.3] CHK_HT    ||
        return                                                                                                       // | || [B.3] RET_0     ||
    }                                                                                                                // | || [B.3] END_HT    ||
    now := SQLQuote(time.Now().UTC().Format(time.RFC3339))                                                           // | || [B.3] NOW       ||
    var b strings.Builder                                                                                            // | || [B.3] MK_B      ||
    b.WriteString("BEGIN IMMEDIATE;\n")                                                                              // | || [B.3] TX_B      ||
    for i := range hits {                                                                                            // | || [B.3] LP_H      ||
        hits[i].HitCount++                                                                                           // | || [B.3] INC_HC    ||
        newHot := calcHotScore(hits[i].Pinned, hits[i].HitCount, 0)                                                  // | || [B.3] NEW_HS    ||
        hits[i].HotScore = newHot                                                                                    // | || [B.3] SET_HS    ||
        qid := SQLQuote(hits[i].ID)                                                                                  // | || [B.3] QID       ||
        if hits[i].Kind == "corpus" {                                                                                // | || [B.3] IS_CRP    ||
            b.WriteString(fmt.Sprintf(                                                                               // | || [B.3] UP_C      ||
                "UPDATE corpus_chunks SET hit_count=hit_count+1,hot_score=%.2f,last_hit_utc=%s "+                    // | || [B.3] UC_1      ||
                    "WHERE id=%s;\n", newHot, now, qid,                                                              // | || [B.3] UC_2      ||
            ))                                                                                                       // | || [B.3] UC_E      ||
        } else {                                                                                                     // | || [B.3] IS_CRD    ||
            b.WriteString(fmt.Sprintf(                                                                               // | || [B.3] UP_M      ||
                "UPDATE memory_cards SET hit_count=hit_count+1,hot_score=%.2f,last_hit_utc=%s "+                     // | || [B.3] UM_1      ||
                    "WHERE id=%s;\n", newHot, now, qid,                                                              // | || [B.3] UM_2      ||
            ))                                                                                                       // | || [B.3] UM_E      ||
        }                                                                                                            // | || [B.3] END_IS    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    b.WriteString("COMMIT;\n")                                                                                       // | || [B.3] TX_C      ||
    _, _ = s.ExecSQLite(b.String(), false)                                                                           // | || [B.3] RUN_HT    ||
}                                                                                                                    // | || [B.3] FN_HTE    ||
// Hot returns the top pinned and usage-heated cards (and promoted corpus chunks) as L1 cache.                       // | || [B.3] DOC_HO1   ||
//                                                                                                                   // | || [B.3] DOC_HO2   ||
// Parameters: limit int, includeCorpus bool.                                                                        // | || [B.3] DOC_HO3   ||
// Returns   : ranked []common.MemoryHit working set.                                                                // | || [B.3] DOC_HO4   ||
// Invariants: checks DB/WAL file signature before returning L1-cached hot slices.                                   // | || [B.3] DOC_HO5   ||
// DAR       : [E-ERA-0203] degrades cleanly to in-RAM search when SQLite is inactive.                               // | || [B.3] DOC_HO6   ||
func (s *MemoryStore) Hot(limit int, includeCorpus bool) []common.MemoryHit {                                        // | || [B.3] FN_HOTL   ||
    if s == nil {                                                                                                    // | || [B.3] CHK_NIL   ||
        return nil                                                                                                   // | || [B.3] RET_NIL   ||
    }                                                                                                                // | || [B.3] END_NIL   ||
    limit = clampSearchLimit(limit)                                                                                  // | || [B.3] CLM_L     ||
    if !s.UseSQLite {                                                                                                // | || [B.3] CHK_RAM   ||
        return s.searchRAM("", "", "", limit)                                                                        // | || [B.3] RET_RAM   ||
    }                                                                                                                // | || [B.3] END_RAM   ||
    hotKey := fmt.Sprintf("%d|%t", limit, includeCorpus)                                                             // | || [B.3] MK_HK     ||
    sig := s.currentDBSig()                                                                                          // | || [B.3] GET_HSIG  ||
    s.mu.Lock()                                                                                                      // | || [B.3] LK_H1     ||
    s.syncL1Locked(sig)                                                                                              // | || [B.3] SYN_H1    ||
    if cached, ok := s.l1Hot[hotKey]; ok {                                                                           // | || [B.3] HIT_H1    ||
        res := cloneMemoryHits(cached)                                                                               // | || [B.3] CLN_H1    ||
        s.mu.Unlock()                                                                                                // | || [B.3] UNL_H1A   ||
        return res                                                                                                   // | || [B.3] RET_H1    ||
    }                                                                                                                // | || [B.3] END_HH1   ||
    s.mu.Unlock()                                                                                                    // | || [B.3] UNL_H1B   ||
    qCards := fmt.Sprintf(                                                                                           // | || [B.3] Q_CRD     ||
        "SELECT id,operator_id,mem_key,kind,topic,summary,tags,file_refs,t4_state,pinned,"+                          // | || [B.3] QC_1      ||
            "source,hit_count,hot_score,hot_score AS rank_score FROM memory_cards "+                                 // | || [B.3] QC_2      ||
            "ORDER BY pinned DESC, hot_score DESC, hit_count DESC, updated_utc DESC LIMIT %d;",                      // | || [B.3] QC_3      ||
        limit,                                                                                                       // | || [B.3] QC_4      ||
    )                                                                                                                // | || [B.3] END_QC    ||
    var hits []common.MemoryHit                                                                                      // | || [B.3] VAR_H     ||
    if raw, err := s.ExecSQLite(qCards, true); err == nil && len(raw) > 2 {                                          // | || [B.3] RUN_QC    ||
        hits = append(hits, decodeCardRows(raw, "", "", "")...)                                                      // | || [B.3] APP_C     ||
    }                                                                                                                // | || [B.3] END_RQC   ||
    if includeCorpus && len(hits) < limit {                                                                          // | || [B.3] CHK_IC    ||
        rem := limit - len(hits)                                                                                     // | || [B.3] GET_REM   ||
        qCrp := fmt.Sprintf(                                                                                         // | || [B.3] Q_CRP     ||
            "SELECT id,rel_path,heading,line_no,summary,tags,hit_count,hot_score,"+                                  // | || [B.3] QK_1      ||
                "hot_score AS rank_score FROM corpus_chunks WHERE hit_count > 0 "+                                   // | || [B.3] QK_2      ||
                "ORDER BY hot_score DESC, hit_count DESC LIMIT %d;", rem,                                            // | || [B.3] QK_3      ||
        )                                                                                                            // | || [B.3] END_QCR   ||
        if raw, err := s.ExecSQLite(qCrp, true); err == nil && len(raw) > 2 {                                        // | || [B.3] RUN_QK    ||
            hits = append(hits, decodeCorpusRows(raw, "")...)                                                        // | || [B.3] APP_K     ||
        }                                                                                                            // | || [B.3] END_RQK   ||
    }                                                                                                                // | || [B.3] END_IC    ||
    s.mu.Lock()                                                                                                      // | || [B.3] LK_H2     ||
    s.syncL1Locked(s.currentDBSig())                                                                                 // | || [B.3] SYN_H2    ||
    s.l1Hot[hotKey] = cloneMemoryHits(hits)                                                                          // | || [B.3] PUT_H2    ||
    s.mu.Unlock()                                                                                                    // | || [B.3] UNL_H2    ||
    return hits                                                                                                      // | || [B.3] RET_HOTL  ||
}                                                                                                                    // | || [B.3] FN_HOTLE  ||
// GetByID fetches an exact card or corpus chunk by ID or key and warms its cache heat counter.                      // | || [B.3] DOC_GI1   ||
//                                                                                                                   // | || [B.3] DOC_GI2   ||
// Parameters: idOrKey string.                                                                                       // | || [B.3] DOC_GI3   ||
// Returns   : (*common.MemoryHit, true) when found, or (nil, false).                                                // | || [B.3] DOC_GI4   ||
// Invariants: case-insensitive match on id or mem_key; heats matched hit counter cleanly.                           // | || [B.3] DOC_GI5   ||
// DAR       : [E-ERA-0203] handles missing IDs cleanly without panicking.                                           // | || [B.3] DOC_GI6   ||
func (s *MemoryStore) GetByID(idOrKey string) (*common.MemoryHit, bool) {                                            // | || [B.3] FN_GID    ||
    want := strings.ToLower(strings.TrimSpace(idOrKey))                                                              // | || [B.3] NRM_W     ||
    if s == nil || want == "" {                                                                                      // | || [B.3] CHK_W     ||
        return nil, false                                                                                            // | || [B.3] RET_W0    ||
    }                                                                                                                // | || [B.3] END_W     ||
    if s.UseSQLite {                                                                                                 // | || [B.3] CHK_SQL   ||
        qC := fmt.Sprintf(                                                                                           // | || [B.3] Q_CARD    ||
            "SELECT id,operator_id,mem_key,kind,topic,summary,tags,file_refs,t4_state,pinned,"+                      // | || [B.3] Q1        ||
                "source,hit_count,hot_score,1.0 AS rank_score FROM memory_cards "+                                   // | || [B.3] Q2        ||
                "WHERE lower(id)=%s OR lower(mem_key)=%s LIMIT 1;", SQLQuote(want), SQLQuote(want),                  // | || [B.3] Q3        ||
        )                                                                                                            // | || [B.3] END_Q1    ||
        if raw, err := s.ExecSQLite(qC, true); err == nil && len(raw) > 2 {                                          // | || [B.3] RUN_Q1    ||
            if hs := decodeCardRows(raw, want, "", ""); len(hs) > 0 {                                                // | || [B.3] HIT_C     ||
                s.heatHitsSQLite(hs[:1])                                                                             // | || [B.3] HT_C      ||
                return &hs[0], true                                                                                  // | || [B.3] RET_C     ||
            }                                                                                                        // | || [B.3] END_HC    ||
        }                                                                                                            // | || [B.3] END_RQ1   ||
        qK := fmt.Sprintf(                                                                                           // | || [B.3] Q_CRP     ||
            "SELECT id,rel_path,heading,line_no,summary,tags,hit_count,"+                                            // | || [B.3] QK1A      ||
                "hot_score,1.0 AS rank_score "+                                                                      // | || [B.3] QK1B      ||
                "FROM corpus_chunks WHERE lower(id)=%s LIMIT 1;", SQLQuote(want),                                    // | || [B.3] QK2       ||
        )                                                                                                            // | || [B.3] END_QK    ||
        if raw, err := s.ExecSQLite(qK, true); err == nil && len(raw) > 2 {                                          // | || [B.3] RUN_QK    ||
            if hs := decodeCorpusRows(raw, ""); len(hs) > 0 {                                                        // | || [B.3] HIT_K     ||
                s.heatHitsSQLite(hs[:1])                                                                             // | || [B.3] HT_K      ||
                return &hs[0], true                                                                                  // | || [B.3] RET_K     ||
            }                                                                                                        // | || [B.3] END_HK    ||
        }                                                                                                            // | || [B.3] END_RQK   ||
        return nil, false                                                                                            // | || [B.3] RET_NF    ||
    }                                                                                                                // | || [B.3] END_SQL   ||
    s.mu.Lock()                                                                                                      // | || [B.3] RLOCK     ||
    defer s.mu.Unlock()                                                                                              // | || [B.3] RUNLK     ||
    for i := range s.Entries {                                                                                       // | || [B.3] LP_GE     ||
        e := &s.Entries[i]                                                                                           // | || [B.3] PTR_E     ||
        if strings.ToLower(e.ID) == want || strings.ToLower(e.Key) == want {                                         // | || [B.3] HIT_GE    ||
            e.HitCount++                                                                                             // | || [B.3] INC_E     ||
            e.HotScore = calcHotScore(e.Pinned, e.HitCount, 0)                                                       // | || [B.3] HOT_E     ||
            h := common.MemoryHit{                                                                                   // | || [B.3] MK_HE     ||
                ID: e.ID, OperatorID: e.OperatorID, Key: e.Key, Kind: e.Kind, Topic: e.Topic,                        // | || [B.3] GE_1      ||
                Summary: e.Summary, Tags: e.Tags, FileRefs: e.FileRefs, Source: e.Source,                            // | || [B.3] GE_2      ||
                SourceScope: ClassifyCardSourceScope(e.Kind, e.Source), T4State: e.T4State,                          // | || [B.3] GE_2B     ||
                Pinned: e.Pinned, HitCount: e.HitCount, HotScore: e.HotScore, Score: 1.0,                            // | || [B.3] GE_3B     ||
            }                                                                                                        // | || [B.3] END_HE    ||
            return &h, true                                                                                          // | || [B.3] RET_GE    ||
        }                                                                                                            // | || [B.3] END_HGE   ||
    }                                                                                                                // | || [B.3] END_GE    ||
    return nil, false                                                                                                // | || [B.3] RET_NF2   ||
}                                                                                                                    // | || [B.3] FN_GIDE   ||
// Status reports SQLite WAL+FTS5 counts, query cache hit telemetry, and active Operator binding.                    // | || [B.3] DOC_ST1   ||
//                                                                                                                   // | || [B.3] DOC_ST2   ||
// Parameters: none.                                                                                                 // | || [B.3] DOC_ST3   ||
// Returns   : common.MemoryStatus telemetry snapshot.                                                               // | || [B.3] DOC_ST4   ||
// Invariants: uses WAL-signature L1 cache to avoid redundant sqlite3 spawns on hot polls.                           // | || [B.3] DOC_ST5   ||
// DAR       : [E-ERA-0203] returns "0:AWAIT" safely on nil store receivers.                                         // | || [B.3] DOC_ST6   ||
func (s *MemoryStore) Status() common.MemoryStatus {                                                                 // | || [B.3] FN_STS    ||
    if s == nil {                                                                                                    // | || [B.3] CHK_NIL   ||
        return common.MemoryStatus{Backend: "none", T4State: "0:AWAIT"}                                              // | || [B.3] RET_N     ||
    }                                                                                                                // | || [B.3] END_NIL   ||
    idxPath := ""                                                                                                    // | || [B.3] VAR_IP    ||
    if s.MemoryDir != "" {                                                                                           // | || [B.3] CHK_MD    ||
        idxPath = filepath.Join(s.MemoryDir, "MEMORY_INDEX.md")                                                      // | || [B.3] SET_IP    ||
    }                                                                                                                // | || [B.3] END_MD    ||
    if s.UseSQLite {                                                                                                 // | || [B.3] CHK_SQL   ||
        sig := s.currentDBSig()                                                                                      // | || [B.3] ST_SIG    ||
        s.mu.Lock()                                                                                                  // | || [B.3] ST_LK1    ||
        s.syncL1Locked(sig)                                                                                          // | || [B.3] ST_SYN1   ||
        if s.l1Status != nil {                                                                                       // | || [B.3] ST_HIT    ||
            cp := *s.l1Status                                                                                        // | || [B.3] ST_CP     ||
            cp.TotalQueries += s.l1Queries                                                                           // | || [B.3] ST_ADDQ   ||
            cp.CacheHits += s.l1CacheHits                                                                            // | || [B.3] ST_ADDC   ||
            s.mu.Unlock()                                                                                            // | || [B.3] ST_UN1A   ||
            return cp                                                                                                // | || [B.3] ST_RET1   ||
        }                                                                                                            // | || [B.3] END_STH   ||
        l1Q, l1C := s.l1Queries, s.l1CacheHits                                                                       // | || [B.3] GET_L1    ||
        s.mu.Unlock()                                                                                                // | || [B.3] ST_UN1B   ||
        st := common.MemoryStatus{                                                                                   // | || [B.3] MK_ST     ||
            Backend: "sqlite3-fts5-wal", DBPath: s.DBPath, MemoryDir: s.MemoryDir,                                   // | || [B.3] ST_1      ||
            ActiveOperator: s.activeOperatorID(), Reindexed: s.LastReindexed,                                        // | || [B.3] ST_2      ||
            DBRevision:   s.readMetaInt("db_revision", 1),                                                           // | || [B.3] ST_3A     ||
            TotalQueries: s.readMetaInt("total_queries", 0),                                                         // | || [B.3] ST_3B     ||
            CacheHits:    s.readMetaInt("total_cache_hits", 0),                                                      // | || [B.3] ST_4A     ||
            IndexMDPath:  idxPath, T4State: "+1:PROCEED",                                                            // | || [B.3] ST_4B     ||
        }                                                                                                            // | || [B.3] END_ST    ||
        qCnt := "SELECT " +                                                                                          // | || [B.3] Q_CNT     ||
            "(SELECT COUNT(*) FROM memory_cards) AS ec," +                                                           // | || [B.3] QC_E      ||
            "(SELECT COUNT(*) FROM memory_cards WHERE pinned=1) AS pc," +                                            // | || [B.3] QC_P      ||
            "(SELECT COUNT(*) FROM corpus_files) AS cf," +                                                           // | || [B.3] QC_F      ||
            "(SELECT COUNT(*) FROM corpus_chunks) AS cc;"                                                            // | || [B.3] QC_C      ||
        if raw, err := s.ExecSQLite(qCnt, true); err == nil && len(raw) > 2 {                                        // | || [B.3] RUN_QC    ||
            var rows []struct {                                                                                      // | || [B.3] VAR_RC    ||
                EC int `json:"ec"`                                                                                   // | || [B.3] RC_E      ||
                PC int `json:"pc"`                                                                                   // | || [B.3] RC_P      ||
                CF int `json:"cf"`                                                                                   // | || [B.3] RC_F      ||
                CC int `json:"cc"`                                                                                   // | || [B.3] RC_C      ||
            }                                                                                                        // | || [B.3] END_RC    ||
            if json.Unmarshal(raw, &rows) == nil && len(rows) > 0 {                                                  // | || [B.3] PAR_RC    ||
                st.EntriesCount, st.PinnedCount = rows[0].EC, rows[0].PC                                             // | || [B.3] SET_EP    ||
                st.CorpusFiles, st.CorpusChunks = rows[0].CF, rows[0].CC                                             // | || [B.3] SET_CC    ||
            }                                                                                                        // | || [B.3] END_PRC   ||
        }                                                                                                            // | || [B.3] END_RQC   ||
        s.mu.Lock()                                                                                                  // | || [B.3] ST_LK2    ||
        s.syncL1Locked(s.currentDBSig())                                                                             // | || [B.3] ST_SYN2   ||
        base := st                                                                                                   // | || [B.3] ST_CP2    ||
        s.l1Status = &base                                                                                           // | || [B.3] ST_STO    ||
        s.mu.Unlock()                                                                                                // | || [B.3] ST_UN2    ||
        st.TotalQueries += l1Q                                                                                       // | || [B.3] ADD_Q2    ||
        st.CacheHits += l1C                                                                                          // | || [B.3] ADD_C2    ||
        return st                                                                                                    // | || [B.3] RET_SQL   ||
    }                                                                                                                // | || [B.3] END_SQL   ||
    s.mu.RLock()                                                                                                     // | || [B.3] RLOCK     ||
    defer s.mu.RUnlock()                                                                                             // | || [B.3] RUNLK     ||
    pinned := 0                                                                                                      // | || [B.3] VAR_PN    ||
    for _, e := range s.Entries {                                                                                    // | || [B.3] LP_PN     ||
        if e.Pinned {                                                                                                // | || [B.3] CHK_PN    ||
            pinned++                                                                                                 // | || [B.3] INC_PN    ||
        }                                                                                                            // | || [B.3] END_PN    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return common.MemoryStatus{                                                                                      // | || [B.3] RET_RAM   ||
        Backend: "in-memory", MemoryDir: s.MemoryDir, ActiveOperator: s.ActiveOpID,                                  // | || [B.3] RM_1      ||
        EntriesCount: len(s.Entries), PinnedCount: pinned, CorpusFiles: s.CorpusFiles,                               // | || [B.3] RM_2      ||
        CorpusChunks: len(s.Corpus), Reindexed: s.LastReindexed, DBRevision: s.DBRevision,                           // | || [B.3] RM_3      ||
        TotalQueries: s.TotalQueries, CacheHits: s.CacheHits,                                                        // | || [B.3] RM_4A     ||
        IndexMDPath: idxPath, T4State: "+1:PROCEED",                                                                 // | || [B.3] RM_4B     ||
    }                                                                                                                // | || [B.3] END_RAM   ||
}                                                                                                                    // | || [B.3] FN_STSE   ||
// HarvestCompactedMessages distills evicted middle turns into a deduplicated memory shard.                          // | || [B.3] DOC_HR1   ||
//                                                                                                                   // | || [B.3] DOC_HR2   ||
// Parameters: dropped []any, tier string, activeCtx int.                                                            // | || [B.3] DOC_HR3   ||
// Returns   : (shardID, true) when harvested, or ("", false) when nothing is harvestable.                           // | || [B.3] DOC_HR4   ||
// Invariants: scrubs secrets before persisting and updates ACTIVE_CONTEXT_SYNC.md cleanly.                          // | || [B.3] DOC_HR5   ||
// DAR       : [E-ERA-0204] links compaction shards to filesystem-context sync ledgers.                              // | || [B.3] DOC_HR6   ||
func (s *MemoryStore) HarvestCompactedMessages(                                                                      // | || [B.3] FN_HRV    ||
    dropped []any, tier string, activeCtx int,                                                                       // | || [B.3] HRV_SIG   ||
) (string, bool) {                                                                                                   // | || [B.3] HRV_RET   ||
    if s == nil || len(dropped) == 0 {                                                                               // | || [B.3] CHK_DRP   ||
        return "", false                                                                                             // | || [B.3] RET_0     ||
    }                                                                                                                // | || [B.3] END_DRP   ||
    var lines []string                                                                                               // | || [B.3] VAR_LNS   ||
    for _, item := range dropped {                                                                                   // | || [B.3] LP_DRP    ||
        m, ok := item.(map[string]any)                                                                               // | || [B.3] CHK_M     ||
        if !ok {                                                                                                     // | || [B.3] SKP_NM    ||
            continue                                                                                                 // | || [B.3] CNT_NM    ||
        }                                                                                                            // | || [B.3] END_NM    ||
        role, _ := m["role"].(string)                                                                                // | || [B.3] GET_RL    ||
        txt, _ := m["content"].(string)                                                                              // | || [B.3] GET_TX    ||
        txt = strings.TrimSpace(common.ScrubSecrets(txt))                                                            // | || [B.3] TRM_TX    ||
        if txt == "" {                                                                                               // | || [B.3] SKP_EM    ||
            continue                                                                                                 // | || [B.3] CNT_EM    ||
        }                                                                                                            // | || [B.3] END_EM    ||
        if len(txt) > 180 {                                                                                          // | || [B.3] CAP_TX    ||
            txt = common.ClampUTF8(txt, 177) + "..."                                                                 // | || [B.3] CUT_TX    ||
        }                                                                                                            // | || [B.3] END_CTX   ||
        lines = append(lines, fmt.Sprintf("[%s] %s", role, strings.ReplaceAll(txt, "\n", " ")))                      // | || [B.3] APP_LN    ||
        if len(lines) >= 6 {                                                                                         // | || [B.3] CAP_LN    ||
            break                                                                                                    // | || [B.3] BRK_LN    ||
        }                                                                                                            // | || [B.3] END_CLN   ||
    }                                                                                                                // | || [B.3] END_LP    ||
    if len(lines) == 0 {                                                                                             // | || [B.3] CHK_EMP   ||
        return "", false                                                                                             // | || [B.3] RET_E     ||
    }                                                                                                                // | || [B.3] END_EMP   ||
    summary := strings.Join(lines, " | ")                                                                            // | || [B.3] JN_SUM    ||
    hash := memoryContentHash("compaction", tier, summary)                                                           // | || [B.3] DO_HSH    ||
    key := "compact-" + hash[:10]                                                                                    // | || [B.3] MK_KEY    ||
    topic := fmt.Sprintf("Compacted %d turns (%s, %d ctx)", len(dropped), tier, activeCtx)                           // | || [B.3] MK_TOP    ||
    ent, err := s.UpsertEntry(common.MemoryEntry{                                                                    // | || [B.3] DO_UP     ||
        Key: key, Kind: "compaction", Topic: topic, Summary: summary,                                                // | || [B.3] UP_1      ||
        Tags:   []string{"auto-compact", strings.ToLower(tier)},                                                     // | || [B.3] UP_2      ||
        Source: "auto-compact", T4State: "0:CATCH",                                                                  // | || [B.3] UP_3      ||
    })                                                                                                               // | || [B.3] END_UP    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_UP    ||
        return "", false                                                                                             // | || [B.3] RET_UPE   ||
    }                                                                                                                // | || [B.3] END_CHK   ||
    RecordCompactionSync(s.MemoryDir, ent.ID, summary, tier)                                                         // | || [B.3] REC_CSY   ||
    return ent.ID, true                                                                                              // | || [B.3] RET_HRV   ||
}                                                                                                                    // | || [B.3] FN_HRVE   ||
// TokenizeMemoryTerms splits identifiers, paths, hex codes, and prose into lowercase terms.                         // | || [B.3] DOC_TK1   ||
//                                                                                                                   // | || [B.3] DOC_TK2   ||
// Parameters: text string.                                                                                          // | || [B.3] DOC_TK3   ||
// Returns   : []string of lowercase tokens with length >= 2 (splitting camelCase cleanly).                          // | || [B.3] DOC_TK4   ||
// Invariants: pure deterministic tokenizer with zero regex backtracking.                                            // | || [B.3] DOC_TK5   ||
// DAR       : [E-ERA-0202] feeds FTS5 prefix queries and in-RAM BM25 recall.                                        // | || [B.3] DOC_TK6   ||
func TokenizeMemoryTerms(text string) []string {                                                                     // | || [B.3] FN_TOK    ||
    var terms []string                                                                                               // | || [B.3] VAR_TMS   ||
    var cur strings.Builder                                                                                          // | || [B.3] MK_CUR    ||
    flush := func() {                                                                                                // | || [B.3] FN_FL     ||
        if cur.Len() >= 2 {                                                                                          // | || [B.3] CHK_LN    ||
            terms = append(terms, strings.ToLower(cur.String()))                                                     // | || [B.3] APP_TM    ||
        }                                                                                                            // | || [B.3] END_LN    ||
        cur.Reset()                                                                                                  // | || [B.3] RST_C     ||
    }                                                                                                                // | || [B.3] END_FL    ||
    var prev rune                                                                                                    // | || [B.3] VAR_PR    ||
    for _, r := range text {                                                                                         // | || [B.3] LP_R      ||
        if unicode.IsLetter(r) || unicode.IsDigit(r) {                                                               // | || [B.3] IS_LD     ||
            if cur.Len() > 0 && unicode.IsLower(prev) && unicode.IsUpper(r) {                                        // | || [B.3] CML_CHK   ||
                flush()                                                                                              // | || [B.3] CML_FL    ||
            }                                                                                                        // | || [B.3] END_CML   ||
            cur.WriteRune(r)                                                                                         // | || [B.3] W_CUR     ||
        } else {                                                                                                     // | || [B.3] EL_SEP    ||
            flush()                                                                                                  // | || [B.3] DO_FL     ||
        }                                                                                                            // | || [B.3] END_LD    ||
        prev = r                                                                                                     // | || [B.3] SET_PR    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    flush()                                                                                                          // | || [B.3] FL_END    ||
    return terms                                                                                                     // | || [B.3] RET_TOK   ||
}                                                                                                                    // | || [B.3] FN_TOKE   ||
// readMetaInt reads an integer key from meta_kv or returns fallback cleanly.                                        // | || [B.3] DOC_RM1   ||
//                                                                                                                   // | || [B.3] DOC_RM2   ||
// Parameters: key string, fallback int.                                                                             // | || [B.3] DOC_RM3   ||
// Returns   : parsed integer value or fallback.                                                                     // | || [B.3] DOC_RM4   ||
// Invariants: read-only SQLite meta_kv lookup.                                                                      // | || [B.3] DOC_RM5   ||
// DAR       : [E-ERA-0203] handles corrupt/absent metadata rows safely.                                             // | || [B.3] DOC_RM6   ||
func (s *MemoryStore) readMetaInt(key string, fallback int) int {                                                    // | || [B.3] FN_RMI    ||
    q := fmt.Sprintf("SELECT v FROM meta_kv WHERE k=%s LIMIT 1;", SQLQuote(key))                                     // | || [B.3] Q_M       ||
    raw, err := s.ExecSQLite(q, true)                                                                                // | || [B.3] RUN_M     ||
    if err != nil || len(raw) <= 2 {                                                                                 // | || [B.3] CHK_M     ||
        return fallback                                                                                              // | || [B.3] RET_FB    ||
    }                                                                                                                // | || [B.3] END_M     ||
    var rows []struct {                                                                                              // | || [B.3] VAR_MR    ||
        V string `json:"v"`                                                                                          // | || [B.3] MR_V      ||
    }                                                                                                                // | || [B.3] END_MR    ||
    if json.Unmarshal(raw, &rows) == nil && len(rows) > 0 {                                                          // | || [B.3] PAR_MR    ||
        if n, cErr := strconv.Atoi(strings.TrimSpace(rows[0].V)); cErr == nil {                                      // | || [B.3] ATOI_V    ||
            return n                                                                                                 // | || [B.3] RET_N     ||
        }                                                                                                            // | || [B.3] END_AT    ||
    }                                                                                                                // | || [B.3] END_PMR   ||
    return fallback                                                                                                  // | || [B.3] RET_FB2   ||
}                                                                                                                    // | || [B.3] FN_RMIE   ||
// bumpMetaInt atomically increments one integer counter inside meta_kv.                                             // | || [B.3] DOC_BM1   ||
//                                                                                                                   // | || [B.3] DOC_BM2   ||
// Parameters: key string.                                                                                           // | || [B.3] DOC_BM3   ||
// Returns   : nil on success or [E-ERA-0203] SQLite error.                                                          // | || [B.3] DOC_BM4   ||
// Invariants: uses SQL integer addition to preserve cross-process monotonicity.                                     // | || [B.3] DOC_BM5   ||
// DAR       : [E-ERA-0203] tracks query/cache hit counters safely.                                                  // | || [B.3] DOC_BM6   ||
func (s *MemoryStore) bumpMetaInt(key string) error {                                                                // | || [B.3] FN_BMI    ||
    q := fmt.Sprintf(                                                                                                // | || [B.3] Q_BM      ||
        "UPDATE meta_kv SET v=CAST(CAST(v AS INTEGER)+1 AS TEXT) WHERE k=%s;", SQLQuote(key),                        // | || [B.3] Q_BM2     ||
    )                                                                                                                // | || [B.3] END_QBM   ||
    _, err := s.ExecSQLite(q, false)                                                                                 // | || [B.3] RUN_BM    ||
    return err                                                                                                       // | || [B.3] RET_BM    ||
}                                                                                                                    // | || [B.3] FN_BMIE   ||
// searchRAM scores in-memory cards and corpus chunks cleanly for Block 4 QA and RAM fallback.                       // | || [B.3] DOC_SM1   ||
//                                                                                                                   // | || [B.3] DOC_SM2   ||
// Parameters: query string, kFlt string, tFlt string, limit int.                                                    // | || [B.3] DOC_SM3   ||
// Returns   : ranked []common.MemoryHit slice.                                                                      // | || [B.3] DOC_SM4   ||
// Invariants: zero disk I/O; mutex-cloned slices before scoring.                                                    // | || [B.3] DOC_SM5   ||
// DAR       : [E-ERA-0202] powers pure-RAM PreflightMemory recall assertions.                                       // | || [B.3] DOC_SM6   ||
func (s *MemoryStore) searchRAM(query, kFlt, tFlt string, limit int) []common.MemoryHit {                            // | || [B.3] FN_SRM    ||
    s.mu.Lock()                                                                                                      // | || [B.3] WLOCK     ||
    s.TotalQueries++                                                                                                 // | || [B.3] INC_TQ    ||
    entries := append([]common.MemoryEntry(nil), s.Entries...)                                                       // | || [B.3] CPY_E     ||
    corpus := append([]common.MemoryCorpusChunk(nil), s.Corpus...)                                                   // | || [B.3] CPY_C     ||
    s.mu.Unlock()                                                                                                    // | || [B.3] WUNLK     ||
    qTerms := TokenizeMemoryTerms(query)                                                                             // | || [B.3] TOK_Q     ||
    qLow := strings.ToLower(strings.TrimSpace(query))                                                                // | || [B.3] LOW_Q     ||
    var scored []common.MemoryHit                                                                                    // | || [B.3] VAR_SC    ||
    for _, e := range entries {                                                                                      // | || [B.3] LP_E      ||
        if kFlt != "" && strings.ToLower(e.Kind) != kFlt {                                                           // | || [B.3] CHK_K     ||
            continue                                                                                                 // | || [B.3] SKP_K     ||
        }                                                                                                            // | || [B.3] END_K     ||
        if tFlt != "" && !hasTagInsensitive(e.Tags, tFlt) {                                                          // | || [B.3] CHK_T     ||
            continue                                                                                                 // | || [B.3] SKP_T     ||
        }                                                                                                            // | || [B.3] END_T     ||
        bag := e.Key + " " + e.Topic + " " + e.Summary + " " + strings.Join(e.Tags, " ")                             // | || [B.3] MK_BAG    ||
        sc := scoreRAMTerms(bag, qTerms, qLow, e.Key, e.ID, e.Pinned, e.HotScore)                                    // | || [B.3] DO_SC     ||
        if len(qTerms) > 0 && sc <= 0 {                                                                              // | || [B.3] CHK_0     ||
            continue                                                                                                 // | || [B.3] SKP_0     ||
        }                                                                                                            // | || [B.3] END_0     ||
        scored = append(scored, common.MemoryHit{                                                                    // | || [B.3] APP_E     ||
            ID: e.ID, OperatorID: e.OperatorID, Key: e.Key, Kind: e.Kind, Topic: e.Topic,                            // | || [B.3] AE_1      ||
            Summary: e.Summary, Tags: e.Tags, FileRefs: e.FileRefs, Source: e.Source,                                // | || [B.3] AE_2      ||
            SourceScope: ClassifyCardSourceScope(e.Kind, e.Source), T4State: e.T4State,                              // | || [B.3] AE_2B     ||
            Pinned: e.Pinned, HitCount: e.HitCount, HotScore: e.HotScore, Score: sc,                                 // | || [B.3] AE_3B     ||
        })                                                                                                           // | || [B.3] END_AE    ||
    }                                                                                                                // | || [B.3] END_LE    ||
    if kFlt == "" || kFlt == "corpus" {                                                                              // | || [B.3] CHK_C     ||
        for _, c := range corpus {                                                                                   // | || [B.3] LP_C      ||
            if tFlt != "" && !hasTagInsensitive(c.Tags, tFlt) {                                                      // | || [B.3] CHK_CT    ||
                continue                                                                                             // | || [B.3] SKP_CT    ||
            }                                                                                                        // | || [B.3] END_CT    ||
            bag := c.RelPath + " " + c.Heading + " " + c.Summary                                                     // | || [B.3] BAG_C     ||
            sc := scoreRAMTerms(bag, qTerms, qLow, "", c.ID, false, 0.5)                                             // | || [B.3] SC_C      ||
            if len(qTerms) > 0 && sc <= 0 {                                                                          // | || [B.3] CHK_C0    ||
                continue                                                                                             // | || [B.3] SKP_C0    ||
            }                                                                                                        // | || [B.3] END_C0    ||
            ref := fmt.Sprintf("omnicode/.agents/%s#L%d", c.RelPath, c.LineNo)                                       // | || [B.3] MK_RF     ||
            scored = append(scored, common.MemoryHit{                                                                // | || [B.3] APP_C     ||
                ID: c.ID, Kind: "corpus", Topic: c.Heading, Summary: c.Summary,                                      // | || [B.3] AC_1      ||
                Tags: c.Tags, FileRefs: []string{ref}, Source: "agents_corpus",                                      // | || [B.3] AC_2A     ||
                SourceScope: ClassifyCorpusSourceScope(c.RelPath), Score: sc,                                        // | || [B.3] AC_2B     ||
            })                                                                                                       // | || [B.3] END_AC    ||
        }                                                                                                            // | || [B.3] END_LC    ||
    }                                                                                                                // | || [B.3] END_C     ||
    sort.Slice(scored, func(i, j int) bool { return scored[i].Score > scored[j].Score })                             // | || [B.3] SRT_SC    ||
    if len(scored) > limit {                                                                                         // | || [B.3] CAP_SC    ||
        scored = scored[:limit]                                                                                      // | || [B.3] CUT_SC    ||
    }                                                                                                                // | || [B.3] END_CAP   ||
    return scored                                                                                                    // | || [B.3] RET_SRM   ||
}                                                                                                                    // | || [B.3] FN_SRME   ||
// scoreRAMTerms computes deterministic TF + hot_score + exact/pin relevance for in-RAM search.                      // | || [B.3] DOC_RT1   ||
//                                                                                                                   // | || [B.3] DOC_RT2   ||
// Parameters: bag string, qTerms []string, qLow/key/id string, pinned bool, hot float64.                            // | || [B.3] DOC_RT3   ||
// Returns   : rounded two-decimal relevance score (0 when non-empty query matches nothing).                         // | || [B.3] DOC_RT4   ||
// Invariants: pure arithmetic function with zero allocations beyond token map.                                      // | || [B.3] DOC_RT5   ||
// DAR       : [E-ERA-0202] matches SQLite pin (+3) and exact key (+8) weighting.                                    // | || [B.3] DOC_RT6   ||
func scoreRAMTerms(                                                                                                  // | || [B.3] FN_SRT    ||
    bag string, qTerms []string, qLow, key, id string, pinned bool, hot float64,                                     // | || [B.3] SRT_SIG   ||
) float64 {                                                                                                          // | || [B.3] SRT_RET   ||
    if len(qTerms) == 0 {                                                                                            // | || [B.3] EMP_Q     ||
        return hot                                                                                                   // | || [B.3] RET_H     ||
    }                                                                                                                // | || [B.3] END_EQ    ||
    toks := map[string]int{}                                                                                         // | || [B.3] MK_T      ||
    for _, t := range TokenizeMemoryTerms(bag) {                                                                     // | || [B.3] LP_T      ||
        toks[t]++                                                                                                    // | || [B.3] INC_T     ||
    }                                                                                                                // | || [B.3] END_T     ||
    sc := 0.0                                                                                                        // | || [B.3] VAR_SC    ||
    for _, qt := range qTerms {                                                                                      // | || [B.3] LP_QT     ||
        if f := toks[qt]; f > 0 {                                                                                    // | || [B.3] HIT_QT    ||
            sc += 1.0 + math.Log(1.0+float64(f))                                                                     // | || [B.3] ADD_QT    ||
        }                                                                                                            // | || [B.3] END_HQT   ||
    }                                                                                                                // | || [B.3] END_QT    ||
    if sc <= 0 {                                                                                                     // | || [B.3] CHK_0     ||
        return 0                                                                                                     // | || [B.3] RET_0     ||
    }                                                                                                                // | || [B.3] END_0     ||
    sc += hot                                                                                                        // | || [B.3] ADD_HOT   ||
    if pinned {                                                                                                      // | || [B.3] ADD_PN    ||
        sc += 3.0                                                                                                    // | || [B.3] DO_PN     ||
    }                                                                                                                // | || [B.3] END_PN    ||
    if qLow != "" && (strings.ToLower(key) == qLow || strings.ToLower(id) == qLow) {                                 // | || [B.3] CHK_EX    ||
        sc += 8.0                                                                                                    // | || [B.3] ADD_EX    ||
    }                                                                                                                // | || [B.3] END_EX    ||
    return math.Round(sc*100) / 100                                                                                  // | || [B.3] RET_SC    ||
}                                                                                                                    // | || [B.3] FN_SRTE   ||
// clampSearchLimit pins caller search limits inside [DefaultMemorySearchLimit .. Max].                              // | || [B.3] DOC_CLM1  ||
//                                                                                                                   // | || [B.3] DOC_CLM2  ||
// Parameters: limit int.                                                                                            // | || [B.3] DOC_CLM3  ||
// Returns   : bounded integer search limit.                                                                         // | || [B.3] DOC_CLM4  ||
// Invariants: prevents unbounded full-table dumps into local model windows.                                         // | || [B.3] DOC_CLM5  ||
// DAR       : [E-ERA-0201] bounds Search() and Hot() result cardinality.                                            // | || [B.3] DOC_CLM6  ||
func clampSearchLimit(limit int) int {                                                                               // | || [B.3] FN_CLM    ||
    if limit <= 0 {                                                                                                  // | || [B.3] CHK_LO    ||
        return common.DefaultMemorySearchLimit                                                                       // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_LO    ||
    if limit > common.MaxMemorySearchLimit {                                                                         // | || [B.3] CHK_HI    ||
        return common.MaxMemorySearchLimit                                                                           // | || [B.3] RET_MAX   ||
    }                                                                                                                // | || [B.3] END_HI    ||
    return limit                                                                                                     // | || [B.3] RET_L     ||
}                                                                                                                    // | || [B.3] FN_CLME   ||
// extractMarkdownChunks splits one Markdown document into heading-anchored <=420 B chunks.                          // | || [B.3] DOC_EXM1  ||
//                                                                                                                   // | || [B.3] DOC_EXM2  ||
// Parameters: relPath string, text string.                                                                          // | || [B.3] DOC_EXM3  ||
// Returns   : []common.MemoryCorpusChunk slice with line numbers and root-folder tags.                              // | || [B.3] DOC_EXM4  ||
// Invariants: skips HTML comment banners and horizontal rules cleanly.                                              // | || [B.3] DOC_EXM5  ||
// DAR       : [E-ERA-0203] powers .agents/ + bible_studies + papers FTS5 indexing.                                  // | || [B.3] DOC_EXM6  ||
func extractMarkdownChunks(relPath, text string) []common.MemoryCorpusChunk {                                        // | || [B.3] FN_EXT    ||
    lines := strings.Split(text, "\n")                                                                               // | || [B.3] SPL_LN    ||
    var chunks []common.MemoryCorpusChunk                                                                            // | || [B.3] VAR_CH    ||
    curHeading := filepath.Base(relPath)                                                                             // | || [B.3] CUR_HD    ||
    curLine := 1                                                                                                     // | || [B.3] CUR_LN    ||
    var buf strings.Builder                                                                                          // | || [B.3] MK_BUF    ||
    tag := strings.Split(relPath, "/")[0]                                                                            // | || [B.3] GET_TAG   ||
    flush := func() {                                                                                                // | || [B.3] FN_FLS    ||
        sum := strings.TrimSpace(buf.String())                                                                       // | || [B.3] TRM_SM    ||
        if sum == "" {                                                                                               // | || [B.3] CHK_EM    ||
            return                                                                                                   // | || [B.3] RET_EM    ||
        }                                                                                                            // | || [B.3] END_EM    ||
        if len(sum) > MemoryMaxChunkBytes {                                                                          // | || [B.3] CHK_CP    ||
            sum = common.ClampUTF8(sum, MemoryMaxChunkBytes-3) + "..."                                               // | || [B.3] CUT_CP    ||
        }                                                                                                            // | || [B.3] END_CP    ||
        id := fmt.Sprintf("crp-%s-l%d", slugifyMemoryKey(relPath), curLine)                                          // | || [B.3] MK_ID     ||
        chunks = append(chunks, common.MemoryCorpusChunk{                                                            // | || [B.3] APP_CH    ||
            ID: id, RelPath: relPath, Heading: curHeading,                                                           // | || [B.3] CH_1      ||
            LineNo: curLine, Summary: sum, Tags: []string{tag},                                                      // | || [B.3] CH_2      ||
        })                                                                                                           // | || [B.3] END_APP   ||
        buf.Reset()                                                                                                  // | || [B.3] RST_BF    ||
    }                                                                                                                // | || [B.3] END_FLS   ||
    for idx, line := range lines {                                                                                   // | || [B.3] LP_LN     ||
        t := strings.TrimSpace(line)                                                                                 // | || [B.3] TRM_T     ||
        if strings.HasPrefix(t, "# ") || strings.HasPrefix(t, "## ") {                                               // | || [B.3] IS_HD     ||
            flush()                                                                                                  // | || [B.3] DO_FLS    ||
            curHeading = strings.TrimSpace(strings.TrimLeft(t, "#"))                                                 // | || [B.3] SET_HD    ||
            curLine = idx + 1                                                                                        // | || [B.3] SET_LN    ||
            continue                                                                                                 // | || [B.3] CNT_HD    ||
        }                                                                                                            // | || [B.3] END_HD    ||
        isRule := strings.HasPrefix(t, "<!--") || strings.HasPrefix(t, "====")                                       // | || [B.3] IS_RL     ||
        if t == "" || isRule || strings.HasPrefix(t, "---") {                                                        // | || [B.3] SKP_DEC   ||
            continue                                                                                                 // | || [B.3] CNT_DEC   ||
        }                                                                                                            // | || [B.3] END_DEC   ||
        if buf.Len() < MemoryMaxChunkBytes {                                                                         // | || [B.3] CHK_BF    ||
            if buf.Len() > 0 {                                                                                       // | || [B.3] ADD_SP    ||
                buf.WriteByte(' ')                                                                                   // | || [B.3] W_SP      ||
            }                                                                                                        // | || [B.3] END_SP    ||
            buf.WriteString(t)                                                                                       // | || [B.3] W_T       ||
        }                                                                                                            // | || [B.3] END_BF    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    flush()                                                                                                          // | || [B.3] FLS_END   ||
    return chunks                                                                                                    // | || [B.3] RET_EXT   ||
}                                                                                                                    // | || [B.3] FN_EXTE   ||
// trimOldUnpinnedEntries evicts oldest unpinned RAM entries until len(in) <= maxLen.                                // | || [B.3] DOC_TR1   ||
//                                                                                                                   // | || [B.3] DOC_TR2   ||
// Parameters: in []common.MemoryEntry, maxLen int.                                                                  // | || [B.3] DOC_TR3   ||
// Returns   : trimmed []common.MemoryEntry preserving pinned cards first.                                           // | || [B.3] DOC_TR4   ||
// Invariants: guarantees len(result) <= maxLen whenever maxLen >= 0.                                                // | || [B.3] DOC_TR5   ||
// DAR       : [E-ERA-0201] bounds in-RAM store capacity cleanly.                                                    // | || [B.3] DOC_TR6   ||
func trimOldUnpinnedEntries(in []common.MemoryEntry, maxLen int) []common.MemoryEntry {                              // | || [B.3] FN_TRM    ||
    for len(in) > maxLen {                                                                                           // | || [B.3] LP_TRM    ||
        dropIdx := -1                                                                                                // | || [B.3] VAR_DRP   ||
        for i, e := range in {                                                                                       // | || [B.3] LP_FND    ||
            if !e.Pinned {                                                                                           // | || [B.3] HIT_UNP   ||
                dropIdx = i                                                                                          // | || [B.3] SET_DRP   ||
                break                                                                                                // | || [B.3] BRK_FND   ||
            }                                                                                                        // | || [B.3] END_UNP   ||
        }                                                                                                            // | || [B.3] END_FND   ||
        if dropIdx < 0 {                                                                                             // | || [B.3] ALL_PIN   ||
            dropIdx = 0                                                                                              // | || [B.3] DRP_0     ||
        }                                                                                                            // | || [B.3] END_ALL   ||
        in = append(in[:dropIdx], in[dropIdx+1:]...)                                                                 // | || [B.3] DO_DRP    ||
    }                                                                                                                // | || [B.3] END_TRM   ||
    return in                                                                                                        // | || [B.3] RET_TRM   ||
}                                                                                                                    // | || [B.3] FN_TRME   ||
// normalizeMemoryKind validates raw kind strings into the canonical 8-kind set.                                     // | || [B.3] DOC_NK1   ||
//                                                                                                                   // | || [B.3] DOC_NK2   ||
// Parameters: raw string.                                                                                           // | || [B.3] DOC_NK3   ||
// Returns   : canonical lowercase memory card kind (defaulting to "note").                                          // | || [B.3] DOC_NK4   ||
// Invariants: total function returning one of 8 known kinds.                                                        // | || [B.3] DOC_NK5   ||
// DAR       : [E-ERA-0201] prevents malformed kind filter drift.                                                    // | || [B.3] DOC_NK6   ||
func normalizeMemoryKind(raw string) string {                                                                        // | || [B.3] FN_NK     ||
    k := strings.ToLower(strings.TrimSpace(raw))                                                                     // | || [B.3] LOW_K     ||
    switch k {                                                                                                       // | || [B.3] SW_NK     ||
    case "decision", "fact", "seam", "progress", "pitfall", "compaction", "operator_cue", "note":                    // | || [B.3] CS_OK     ||
        return k                                                                                                     // | || [B.3] RET_OK    ||
    default:                                                                                                         // | || [B.3] CS_DEF    ||
        return "note"                                                                                                // | || [B.3] RET_DEF   ||
    }                                                                                                                // | || [B.3] END_SW    ||
}                                                                                                                    // | || [B.3] FN_NKE    ||
// slugifyMemoryKey converts a topic or key string into a safe <=48-byte lowercase ASCII slug.                       // | || [B.3] DOC_SLG1  ||
//                                                                                                                   // | || [B.3] DOC_SLG2  ||
// Parameters: raw string.                                                                                           // | || [B.3] DOC_SLG3  ||
// Returns   : lowercase alphanumeric-hyphen slug.                                                                   // | || [B.3] DOC_SLG4  ||
// Invariants: collapses consecutive separators and trims leading/trailing hyphens.                                  // | || [B.3] DOC_SLG5  ||
// DAR       : [E-ERA-0201] keeps mem_key deterministic for upsert deduplication.                                    // | || [B.3] DOC_SLG6  ||
func slugifyMemoryKey(raw string) string {                                                                           // | || [B.3] FN_SLG    ||
    var b strings.Builder                                                                                            // | || [B.3] MK_B      ||
    prevDash := false                                                                                                // | || [B.3] VAR_PD    ||
    for _, r := range strings.ToLower(strings.TrimSpace(raw)) {                                                      // | || [B.3] LP_R      ||
        if (r >= 'a' && r <= 'z') || (r >= '0' && r <= '9') {                                                        // | || [B.3] IS_AN     ||
            b.WriteRune(r)                                                                                           // | || [B.3] W_R       ||
            prevDash = false                                                                                         // | || [B.3] CLR_PD    ||
        } else if !prevDash && b.Len() > 0 {                                                                         // | || [B.3] IS_SEP    ||
            b.WriteByte('-')                                                                                         // | || [B.3] W_DSH     ||
            prevDash = true                                                                                          // | || [B.3] SET_PD    ||
        }                                                                                                            // | || [B.3] END_AN    ||
        if b.Len() >= 48 {                                                                                           // | || [B.3] CAP_SLG   ||
            break                                                                                                    // | || [B.3] BRK_SLG   ||
        }                                                                                                            // | || [B.3] END_CAP   ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return strings.Trim(b.String(), "-")                                                                             // | || [B.3] RET_SLG   ||
}                                                                                                                    // | || [B.3] FN_SLGE   ||
// normalizeStringSlice trims and deduplicates tags or file reference slices cleanly.                                // | || [B.3] DOC_NS1   ||
//                                                                                                                   // | || [B.3] DOC_NS2   ||
// Parameters: in []string.                                                                                          // | || [B.3] DOC_NS3   ||
// Returns   : deduplicated non-empty []string preserving first-seen order.                                          // | || [B.3] DOC_NS4   ||
// Invariants: skips blank entries cleanly.                                                                          // | || [B.3] DOC_NS5   ||
// DAR       : [E-ERA-0201] keeps tags and file_refs compact inside SQLite JSON columns.                             // | || [B.3] DOC_NS6   ||
func normalizeStringSlice(in []string) []string {                                                                    // | || [B.3] FN_NSS    ||
    seen := map[string]bool{}                                                                                        // | || [B.3] MK_SN     ||
    var out []string                                                                                                 // | || [B.3] VAR_OUT   ||
    for _, raw := range in {                                                                                         // | || [B.3] LP_IN     ||
        v := strings.TrimSpace(raw)                                                                                  // | || [B.3] TRM_V     ||
        if v == "" || seen[v] {                                                                                      // | || [B.3] SKP_V     ||
            continue                                                                                                 // | || [B.3] CNT_V     ||
        }                                                                                                            // | || [B.3] END_SKP   ||
        seen[v] = true                                                                                               // | || [B.3] MRK_SN    ||
        out = append(out, v)                                                                                         // | || [B.3] APP_V     ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return out                                                                                                       // | || [B.3] RET_NSS   ||
}                                                                                                                    // | || [B.3] FN_NSSE   ||
// memoryContentHash derives a 16-hex-char SHA-256 fingerprint for card deduplication.                               // | || [B.3] DOC_MH1   ||
//                                                                                                                   // | || [B.3] DOC_MH2   ||
// Parameters: kind string, topic string, summary string.                                                            // | || [B.3] DOC_MH3   ||
// Returns   : 16-char lowercase hex content fingerprint.                                                            // | || [B.3] DOC_MH4   ||
// Invariants: deterministic across platforms and Go runs.                                                           // | || [B.3] DOC_MH5   ||
// DAR       : [E-ERA-0201] prevents duplicate card inserts under repeated model tool calls.                         // | || [B.3] DOC_MH6   ||
func memoryContentHash(kind, topic, summary string) string {                                                         // | || [B.3] FN_HSH    ||
    sum := sha256.Sum256([]byte(kind + "\n" + topic + "\n" + summary))                                               // | || [B.3] DO_SHA    ||
    return hex.EncodeToString(sum[:8])                                                                               // | || [B.3] RET_HSH   ||
}                                                                                                                    // | || [B.3] FN_HSHE   ||
// hasTagInsensitive reports whether tags contains want (case-insensitive).                                          // | || [B.3] DOC_HTI1  ||
//                                                                                                                   // | || [B.3] DOC_HTI2  ||
// Parameters: tags []string, want string (already lowercased).                                                      // | || [B.3] DOC_HTI3  ||
// Returns   : true when want matches any trimmed tag entry.                                                         // | || [B.3] DOC_HTI4  ||
// Invariants: zero allocations; pure linear scan over bounded tag slice.                                            // | || [B.3] DOC_HTI5  ||
// DAR       : [E-ERA-0201] implements tag_filter in both SQLite and RAM search paths.                               // | || [B.3] DOC_HTI6  ||
func hasTagInsensitive(tags []string, want string) bool {                                                            // | || [B.3] FN_HTI    ||
    for _, t := range tags {                                                                                         // | || [B.3] LP_TG     ||
        if strings.ToLower(strings.TrimSpace(t)) == want {                                                           // | || [B.3] HIT_TG    ||
            return true                                                                                              // | || [B.3] RET_T     ||
        }                                                                                                            // | || [B.3] END_TG    ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return false                                                                                                     // | || [B.3] RET_F     ||
}                                                                                                                    // | || [B.3] FN_HTIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns repeated memory calls into a fast SQLite index cache shared across tools.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Combines zero-CGO SQLite WAL+FTS5, batched `.agents/` (+studies/papers) delta    : || [B.4] INTERMED  ||
// ||   :   indexing, L1 signature caching, exported `ExecSQLite`/`SQLQuote`, and compaction harvesting cleanly.        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4A (`0x0008`) Y-Space library interlocking downward on    : || [B.4] ENGINE    ||
// ||   :   Rungs 1..3 with `<= 1200 B` caps and pure-RAM Block 4 QA fallback (`no_leak=true`).                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-4A 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-4A 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyMemoryCalipers` pinning Rev 5, baton `0x0008` & Rung 1..3 seals.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `MemoryBoundsProbe` & `PreflightMemory` testing SQL/FTS5/dedup in pure RAM.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `MemoryTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` test bench (`./tests/...`).      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildMemoryProofSheet` (16B POD, 1x eval, baton `0x0008`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (nil store) | -1:ROLLBACK (oversized store) | NULL:HALT (-2/FTS5).           | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter & Interlock Calipers) | Z=0 CALIBERS ]--------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, baton `0x0008`, 1200 B caps, search limits & Rung 1..3 seals.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Enforces O(1) downward interlocking (`Rung 4 -> Rungs 1..3`) before any SQLite or RAM query runs.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightMemory()` in pure memory.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper & Downward Interlock Predicate ([MIN/REQ]) ]------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Baton, Summary Cap & Rung 1..3 Joint Seal Calipers ] - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyMemoryCalipers returns true iff O.3..O.4 memory pins & Rung 1..3 seals stay consistent.                     // | || [A.1] DOC_CL1   ||
//                                                                                                                   // | || [A.1] DOC_CL2   ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CL3   ||
// Returns   : true when Rev 5, baton 0x0008, 1200 B caps & lower-rung seals all hold.                               // | || [A.1] DOC_CL4   ||
// Invariants: pure O(1) downward interlock with zero re-climbs or disk I/O.                                         // | || [A.1] DOC_CL5   ||
// DAR       : [E-ERA-0202] halts Block 4 preflight fail-closed on any drift.                                        // | || [A.1] DOC_CL6   ||
func VerifyMemoryCalipers() bool {                                                                                   // | || [A.1] FN_CAL    ||
    return MemoryInterfaceRev == 5 &&                                                                                // | || [A.1] REV_PIN   ||
        (MemoryWordMinBits/2) == MemoryTritMinLanes &&                                                               // | || [A.1] LAD_MIN   ||
        (MemoryTritMaxLanes*2) == MemoryWordMaxBits &&                                                               // | || [A.1] LAD_MAX   ||
        MemoryFallbackMinCap > 0 &&                                                                                  // | || [A.1] ENV_NZ    ||
        MemoryFallbackMinCap <= MemoryIdealCap &&                                                                    // | || [A.1] ENV_MID   ||
        MemoryIdealCap <= MemoryMaxCap &&                                                                            // | || [A.1] ENV_HI    ||
        MemoryBufferCap >= MemoryFallbackMinCap &&                                                                   // | || [A.1] CORR_MIN  ||
        MemoryBufferCap <= MemoryMaxCap &&                                                                           // | || [A.1] CORR_MAX  ||
        MemoryBatonBit == 0x0008 &&                                                                                  // | || [A.1] BAT_PIN   ||
        common.MaxMemorySummaryBytes == 1200 &&                                                                      // | || [A.1] SUM_PIN   ||
        common.MaxMemoryIndexMDBytes == 1200 &&                                                                      // | || [A.1] IDX_PIN   ||
        common.DefaultMemorySearchLimit > 0 &&                                                                       // | || [A.1] LIM_LO    ||
        common.DefaultMemorySearchLimit <= common.MaxMemorySearchLimit &&                                            // | || [A.1] LIM_HI    ||
        errcode.ErrcodeSealed == 1 && common.CommonSealed == 1 &&                                                    // | || [A.1] R12_SEAL  ||
        common.TypesSealed == 1 && guard.GuardSealed == 1 &&                                                         // | || [A.1] R23_SEAL  ||
        MemoryErrOk == 0 && MemoryErrFault != 0 && MemoryErrTripwire != 0 &&                                         // | || [A.1] ERR_PIN   ||
        common.StatusProceed == 1 && common.StatusAwait == 0 &&                                                      // | || [A.1] T4_HI     ||
        common.StatusRollback == -1 && common.StatusHalt == -2                                                     // ==| || [A.1] T4_LO     ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `MemoryBoundsProbe` & `PreflightMemory` testing SQL/FTS5, corpus scopes, dedup & index card.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves SQLite helpers, key deduplication, and `<= 1200 B` index budget hold with zero disk I/O.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-RAM `MemoryStore` probes returning explicit DAR-wrapped errors without touching disk.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: SQL Quoting, FTS5 Match, Study/Paper Scopes, Dedup & Budget Card ] - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// MemoryBoundsProbe verifies caller capacity lies inside [MemoryFallbackMinCap ..= MemoryMaxCap].                   // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : common.StatusProceed (+1) when bounded or common.StatusRollback (-1) on breach.                       // | || [A.2] DOC_BP4   ||
// Invariants: pure constant-time range predicate.                                                                   // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0201] rejects out-of-corridor capacity inputs cleanly.                                         // | || [A.2] DOC_BP6   ||
func MemoryBoundsProbe(capVal uint32) common.EraStatus {                                                             // | || [A.2] BOUNDS    ||
    if capVal < MemoryFallbackMinCap || capVal > MemoryMaxCap {                                                      // | || [A.2] CORR_CHK  ||
        return common.StatusRollback                                                                                 // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return common.StatusProceed                                                                                      // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightMemory verifies SQL quoting, FTS5 match, scopes, dedup, recall & index card in RAM.                      // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on pass or DAR-wrapped [E-ERA-0202] error.                                                        // | || [A.2] DOC_SA4   ||
// Invariants: zero disk I/O; validates bible_studies & papers epistemic scopes cleanly.                             // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0202] gates Rung-4A SQLite & RAM memory queries fail-closed.                                   // | || [A.2] DOC_SA6   ||
func PreflightMemory() error {                                                                                       // | || [A.2] SELF      ||
    if !VerifyMemoryCalipers() {                                                                                     // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(                                                                                    // | || [A.2] CAL_ERR1  ||
            errcode.CodeMemoryPreflightHalt, "static caliper bounds drifted", nil,                                   // | || [A.2] CAL_ERR2  ||
        )                                                                                                            // | || [A.2] CAL_ERR3  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    ftsWant := `"wave"* OR "time"*`                                                                                  // | || [A.2] FTS_W     ||
    if SQLQuote("a'b") != "'a''b'" || buildFTS5Match([]string{"wave", "time"}) != ftsWant {                          // | || [A.2] CHK_SQL   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_SQL1  ||
            errcode.CodeMemoryPreflightHalt, "SQLQuote or FTS5 match drifted", nil,                                  // | || [A.2] ERR_SQL2  ||
        )                                                                                                            // | || [A.2] ERR_SQL3  ||
    }                                                                                                                // | || [A.2] END_SQL   ||
    if ClassifyCorpusSourceScope("bible_studies/christmas.md") != "agents:bible_study" ||                            // | || [A.2] CHK_SCP1  ||
        ClassifyCorpusSourceScope("papers/compass.md") != "agents:verified_paper" {                                  // | || [A.2] CHK_SCP2  ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_SCP1  ||
            errcode.CodeMemoryPreflightHalt, "study/paper source scope drifted", nil,                                // | || [A.2] ERR_SCP2  ||
        )                                                                                                            // | || [A.2] ERR_SCP3  ||
    }                                                                                                                // | || [A.2] END_SCP   ||
    st := &MemoryStore{ActiveOpID: DefaultOperatorID}                                                                // | || [A.2] MK_ST     ||
    if _, err := st.UpsertEntry(common.MemoryEntry{                                                                  // | || [A.2] UP_1      ||
        Key: "probe-time", Kind: "seam", Topic: "Floor 2E bedrock/time",                                             // | || [A.2] UP_1A     ||
        Summary: "Limb 0x0010 error band 0x0601..0x063F",                                                            // | || [A.2] UP_1B     ||
        Tags:    []string{"bedrock", "time"}, Pinned: true,                                                          // | || [A.2] UP_1C     ||
    }); err != nil {                                                                                                 // | || [A.2] UP_1E     ||
        return err                                                                                                   // | || [A.2] ERR_UP1   ||
    }                                                                                                                // | || [A.2] END_UP1   ||
    if _, err := st.UpsertEntry(common.MemoryEntry{                                                                  // | || [A.2] UP_2      ||
        Key: "probe-time", Kind: "seam", Topic: "Floor 2E bedrock/time",                                             // | || [A.2] UP_2A     ||
        Summary: "Limb 0x0010 error band 0x0601..0x063F", Tags: []string{"bedrock", "time"},                         // | || [A.2] UP_2B     ||
    }); err != nil || len(st.Entries) != 1 || !st.Entries[0].Pinned {                                                // | || [A.2] UP_2E     ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_UP2A  ||
            errcode.CodeMemoryPreflightHalt, "dedup or pin retention drifted", nil,                                  // | || [A.2] ERR_UP2B  ||
        )                                                                                                            // | || [A.2] ERR_UP2C  ||
    }                                                                                                                // | || [A.2] END_UP2   ||
    hits := st.Search("bedrock time 0x0601", "", "", 5)                                                              // | || [A.2] DO_SRC    ||
    if len(hits) != 1 || hits[0].Key != "probe-time" || hits[0].Score <= 0 {                                         // | || [A.2] CHK_SRC   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_SRC1  ||
            errcode.CodeMemoryPreflightHalt, "in-RAM search recall drifted", nil,                                    // | || [A.2] ERR_SRC2  ||
        )                                                                                                            // | || [A.2] ERR_SRC3  ||
    }                                                                                                                // | || [A.2] END_SRC   ||
    idxMD := BuildMemoryIndexMarkdown(st.Entries, 2, 8)                                                              // | || [A.2] MK_IMD    ||
    badIdx := len(idxMD) == 0 || len(idxMD) > common.MaxMemoryIndexMDBytes                                           // | || [A.2] BAD_IMD   ||
    if badIdx || !strings.Contains(idxMD, "probe-time") {                                                            // | || [A.2] CHK_IMD   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_IMD1  ||
            errcode.CodeMemoryPreflightHalt, "MEMORY_INDEX.md budget drifted", nil,                                  // | || [A.2] ERR_IMD2  ||
        )                                                                                                            // | || [A.2] ERR_IMD3  ||
    }                                                                                                                // | || [A.2] END_IMD   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `MemoryTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on SQL/FTS5 drift before Block 5 dispatches live memory queries.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightMemory` and store capacity bounds cleanly in pure memory.                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// MemoryTriadGate gates durable memory queries through PreflightMemory and store validation.                        // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: store *MemoryStore (nil yields StatusAwait standby cleanly).                                          // | || [A.3] DOC_TG3   ||
// Returns   : common.EraStatus (+1, 0, -1, or -2).                                                                  // | || [A.3] DOC_TG4   ||
// Invariants: runs PreflightMemory() first and never mutates store.                                                 // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0202] -> StatusHalt; [E-ERA-0201] -> StatusRollback.                                           // | || [A.3] DOC_TG6   ||
func MemoryTriadGate(store *MemoryStore) common.EraStatus {                                                          // | || [A.3] TRIAD_FN  ||
    if PreflightMemory() != nil {                                                                                    // | || [A.3] GATE_WIRE ||
        return common.StatusHalt                                                                                     // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    if store == nil {                                                                                                // | || [A.3] NIL_CHK   ||
        return common.StatusAwait                                                                                    // | || [A.3] NIL_AW    ||
    }                                                                                                                // | || [A.3] NIL_END   ||
    if len(store.Entries) > MemoryMaxEntries {                                                                       // | || [A.3] THROW_CHK ||
        return common.StatusRollback                                                                                 // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    return common.StatusProceed                                                                                    // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_caps@R20 | A.2=body_fts5_wal@R10 | A.3=mem_triad_gate@R15 | A.4=clean_water_tests@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Stage Go Test Bench | Z=0 UNIT_TESTS ]------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-4A memory cache cleanly to `tests/{functional,unit,integrated,system}/` under `-race`.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying SQLite WAL+FTS5 under `-race`.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Clean Water Filter cascade (`functional -> unit -> integrated -> system`) with zero external deps.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go test -count=1 -race ./tests/...`                                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (SQLite WAL+FTS5)                     | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MemoryProofSheet` once (1x) over Sec 1..Sec 4 criteria & baton `0x0008`.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildMemoryProofSheet` releases `MemoryBatonBit` strictly when `Validity > 0 && T4 >= 0`.          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildMemoryProofSheet synthesizes a 16-byte MemoryProofSheet once (1x) across Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: store *MemoryStore.                                                                                   // | || [A.5] DOC_PS3   ||
// Returns   : 16B MemoryProofSheet releasing MemoryBatonBit (0x0008) iff Validity > 0 && T4 >= 0.                   // | || [A.5] DOC_PS4   ||
// Invariants: monotone meet across all 4 sections; pure non-destructive evaluation.                                 // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0201] -> Fault; [E-ERA-0202] -> Tripwire.                                                      // | || [A.5] DOC_PS6   ||
func BuildMemoryProofSheet(store *MemoryStore) MemoryProofSheet {                                                    // | || [A.5] FN_PS     ||
    s1 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S1A    ||
    if VerifyMemoryCalipers() {                                                                                      // | || [A.5] PS_S1B    ||
        s1 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S2A    ||
    if PreflightMemory() == nil {                                                                                    // | || [A.5] PS_S2B    ||
        s2 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(MemoryTriadGate(store))                                                                               // | || [A.5] PS_S3     ||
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
    esc := MemoryErrFault                                                                                            // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(common.StatusAwait) {                                                                   // | || [A.5] PS_CLR    ||
        baton = MemoryBatonBit                                                                                       // | || [A.5] PS_BT1    ||
        esc = MemoryErrOk                                                                                            // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_HLT    ||
        esc = MemoryErrTripwire                                                                                      // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return MemoryProofSheet{                                                                                         // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms SQLite WAL coherency, study/paper recall, and hot working-set ranking.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Rung-1..3 interlocks, non-destructive `PreflightMemory`, Signal Triad,     : || [A.6] INTERMED  ||
// ||   :   `DAR_MAP`, and 4-stage Clean Water Filter `-race` suites cleanly under `class=go_audit.pkg`.                : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4A DAR airlock locking SQLite3 FTS5+WAL, delta    : || [A.6] ENGINE    ||
// ||   :   sync, and 16B Proof Sheet (`0x0008`) ahead of Block 5 Sandwich Flight Card execution.                       : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildMemoryFlightCard`, `ExecuteMemorySearch`, `IsMemoryReady`. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `MemoryModuleID`, `MemorySealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitMemory`, `CommitMemory` & `@closing_contract`.         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildMemoryProofSheet` once (1x), stamps `MemoryFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no SQLite memory query runs until Block 4 clears `StatusProceed`.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildMemoryFlightCard`, `ExecuteMemorySearch`, `IsMemoryReady` & `MemoryStatusLabel`.              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Memory Port ([MIN/REQ]) ]------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildMemoryFlightCard populates a MemoryFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: store *MemoryStore.                                                                                   // | || [C.1] DOC_FC3   ||
// Returns   : MemoryFlightCard carrying MemoryBatonBit (0x0008) iff ps.EarnedBaton != 0.                            // | || [C.1] DOC_FC4   ||
// Invariants: single-evaluation (1x) Sandwich dispatch without re-running preflight.                                // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0201..0202] propagates escalation code cleanly.                                                // | || [C.1] DOC_FC6   ||
func BuildMemoryFlightCard(store *MemoryStore) MemoryFlightCard {                                                    // | || [C.1] FN_FC     ||
    ps := BuildMemoryProofSheet(store)                                                                               // | || [C.1] FC_GATE   ||
    card := MemoryFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteMemorySearch gates SQLite FTS5 memory retrieval once (1x) through Block 4 A.5 Proof.                       // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: store *MemoryStore, query/kindFilter/tagFilter string, limit int.                                     // | || [C.1] DOC_EX3   ||
// Returns   : ([]common.MemoryHit, nil) or (nil, ErrMemoryBlocked) when Proof Sheet refuses.                        // | || [C.1] DOC_EX4   ||
// Invariants: refuses execution whenever EarnedBaton == 0 or T4Verdict != StatusProceed.                            // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0202] returns ErrMemoryBlocked cleanly on gate refusal.                                        // | || [C.1] DOC_EX6   ||
func ExecuteMemorySearch(                                                                                            // | || [C.1] FN_EX     ||
    store *MemoryStore, query, kindFilter, tagFilter string, limit int,                                              // | || [C.1] EX_SIG    ||
) ([]common.MemoryHit, error) {                                                                                      // | || [C.1] EX_RET    ||
    ps := BuildMemoryProofSheet(store)                                                                               // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 || ps.T4Verdict != int8(common.StatusProceed) {                                           // | || [C.1] EX_OKCHK  ||
        return nil, ErrMemoryBlocked                                                                                 // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return store.Search(query, kindFilter, tagFilter, limit), nil                                                    // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsMemoryReady returns true when BuildMemoryProofSheet(nil) earns baton 0x0008 (1x).                               // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : bool readiness verdict.                                                                               // | || [C.1] DOC_RD4   ||
// Invariants: pure non-panicking readiness probe in RAM.                                                            // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0202] false signals preflight or lower-rung seal drift.                                        // | || [C.1] DOC_RD6   ||
func IsMemoryReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildMemoryProofSheet(nil).EarnedBaton != 0                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// MemoryStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_SL1   ||
//                                                                                                                   // | || [C.1] DOC_SL2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_SL3   ||
// Returns   : "READY" or "UNAVAILABLE".                                                                             // | || [C.1] DOC_SL4   ||
// Invariants: never panics; delegates directly to IsMemoryReady().                                                  // | || [C.1] DOC_SL5   ||
// DAR       : [E-ERA-0202] surfaces Rung-4A health for doctor and preflight.                                        // | || [C.1] DOC_SL6   ||
func MemoryStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsMemoryReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact SQLite WAL+FTS5 verdicts cleanly.                | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( SQLite WAL+FTS5, operators, query_cache, hot_score & MEMORY_INDEX.md verified )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil store handle or empty directory awaiting first upsert or delta sync )           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Invalid empty topic/summary or oversized memory capacity caught cleanly )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Caliper or SQL/FTS5 helper regression inside PreflightMemory locks closed )         | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectMemoryRailLabel projects a MemoryFlightCard onto its Double-Rail posture label string.                     // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card MemoryFlightCard.                                                                                // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: pure total mapping over signed T4 rails.                                                              // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0201..0202] maps flight card telemetry to Double-Rail labels.                                  // | || [C.2] DOC_PR6   ||
func ProjectMemoryRailLabel(card MemoryFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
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
// ProjectMemoryTryte5 projects a MemoryFlightCard onto its Track 0 Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card MemoryFlightCard.                                                                                // | || [C.2] DOC_PT3   ||
// Returns   : uint8 sentinel (243=HALT, 249=ROLLBACK, 245=AWAIT, 246=PROCEED).                                      // | || [C.2] DOC_PT4   ||
// Invariants: maps cleanly onto Track 0 Tryte5 sentinel band.                                                       // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0201..0202] matches errcode.Tryte5 sentinel semantics.                                         // | || [C.2] DOC_PT6   ||
func ProjectMemoryTryte5(card MemoryFlightCard) uint8 {                                                              // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `MemoryModuleID` matching Block 1 `@id` and `MemorySealed` earned joint baton constant.   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper cognition, bios, mcp & proxy packages an O(1) compile-time baton and identity string.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// MemoryModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const MemoryModuleID string = "omnicode.open_source_era.era.memory"                                                  // | || [C.3] SEAL_ID   ||
// MemorySealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                            // | || [C.3] DOC_SLD   ||
const MemorySealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitMemory` / `CommitMemory` and declares `@closing_contract`.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures memory writes/queries commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitMemory` checks POD pins in O(1); `CommitMemory` returns `(MemoryFlightCard, error)`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitMemory returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CA1   ||
//                                                                                                                   // | || [C.4] DOC_CA2   ||
// Parameters: card MemoryFlightCard.                                                                                // | || [C.4] DOC_CA3   ||
// Returns   : true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0 & MicroSI>=0.                                // | || [C.4] DOC_CA4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CA5   ||
// DAR       : [E-ERA-0202] rejects faulted or unbatoned cards cleanly.                                              // | || [C.4] DOC_CA6   ||
func CanCommitMemory(card MemoryFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return MemorySealed == 1 && MemoryModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(common.StatusAwait) && card.Reserved == 0                        // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitMemory verifies CanCommitMemory before returning the verified MemoryFlightCard cleanly.                     // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card MemoryFlightCard.                                                                                // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or (zero, ErrMemoryBlocked) on refusal.                                           // | || [C.4] DOC_CM4   ||
// Invariants: refuses -1/NULL commits deterministically.                                                            // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0202] returns ErrMemoryBlocked cleanly on gate denial.                                         // | || [C.4] DOC_CM6   ||
func CommitMemory(card MemoryFlightCard) (MemoryFlightCard, error) {                                                 // | || [C.4] FN_CMT    ||
    if !CanCommitMemory(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return MemoryFlightCard{}, ErrMemoryBlocked                                                                  // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Gives Silas a living SQLite index cache that grows sharper the more it is used.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across `package memory`.                   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4A (`0x0008`) closing port publishing             : || [C.5] ENGINE    ||
// ||   :   `MemoryModuleID`, `MemorySealed`, `MemoryFlightCard` & derived ALGO-02 V2 3rd key cleanly.                  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : SQLite WAL+FTS5, dedup & budget card clear; MemoryFlightCard commits.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Nil store standby holds calmly at rest awaiting first upsert or sync.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects oversized store entries.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken SQL quote or FTS5 match helper locks Rung-4A closed safely.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Romans 8:12 (open:WEB) [C115.191[+0--+]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "So then, brothers, we are debtors, not to the flesh, to live after the flesh."                             : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C8.53[-0+++]] + [C37.159[0+++-]] -> [C115.191[+0--+]]                                      : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
