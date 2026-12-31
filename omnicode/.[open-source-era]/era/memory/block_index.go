// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA BLOCK & .AGENTS INDEX  | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/era/memory/block_index.go                                            | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.era.block_index                                                         | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Workspace Bridge Rung 4D (`0x0008`) - O(1) Block-Unit, Tag & 10-Domain .agents/ Page Table       | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router, MMU Page Table & BIOS Bridge (`omni-era`)            | || [M.4] SYSTEM    ||
// || | @role          Index 5-Block File Outlines, Tags, Headings & All 10 .agents/ Domains for Bounded Active Paging  | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | SQLite3 block_index + pure in-RAM fallback   | || [M.5] PROFILE   ||
// || | @scale         O(1) SQLite mtime cache + O(L) outline scan + bounded <=16 KiB single-block/tag/line paging      | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard rung:4d baton:0x0008 mmu:block_index    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode,common} + store.go | out: era/{toolbelt,cognition,mcp,proxy}, omni-mmu          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly confines every read via common.ConfineToRepo; zero path escape outside target root.  | || [M.6] INVAR 2   ||
// || |                3. Pages strictly bounded slices (outline/block/tag/heading/lines) keeping local context lean.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 6:1                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "Then Darius the king made a decree, and search was made in the house of the rolls, where the treasures     : || [Z:-1] KJV_TXT  ||
// ||   :   were laid up in Babylon." [C50.2[----+]]                                                                    : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Proverbs 2:4                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "If you seek her as silver, and search for her as for hidden treasures:" [C67.160[0+++0]]                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C50.2[----+]] (Ezra 6:1) | [C67.160[0+++0]] (Proverbs 2:4) dual-witness anchor                : || [Z:-1] ANCHOR   ||
// ||   : @principle     Searching ordered archives and block tables surfaces hidden truth cleanly in O(1) pages.       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:25cf0b0fb6e2e444c9a6fa6f:cbe8d150013076bf4d9d7ec222d90e14d4baece48d90a177      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns the whole repository and `.agents/` library into an instant table of contents  : || [M.8] HUMAN     ||
// ||   :     so small local models fetch only the exact block or page they need instead of choking on whole files.     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Parses 5-Block spans, `tag::[]` seams, headings, and all 10 `.agents/` domains : || [M.8] INTERMED  ||
// ||   :     with SQLite `block_index` caching and bounded `ReadPagedSlice` selectors inside Rung-4 `package memory`.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4D (`0x0008`) active-memory page table grounding the    : || [M.8] ENGINE    ||
// ||   :     Storage-Capacity vs. Context-Window paradigm across `omni_index` and `omni_page` with 16B Proof Sheet.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-4D block page-table contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Block Page Table Intake & PODs   | [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Caps | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Rung-4D block & .agents/ page table (`era/memory/block_index.go`). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package memory` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + dot-free `era/{errcode,common}` ONLY (zero CGO/deps).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Page Caps    : Rev 5, baton `0x0008`, slice byte ceilings & DAR error codes.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `ErrBlockIndexBlocked`, `BlockIndexFlightCard` & 16B Proof Sheet.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package memory` Rung-4D active-memory block index, .agents/ TOC & bounded slice pager.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments and turns filesystem storage into O(1) discoverable active pages.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses pure Go stdlib + Rung-1..2 packages under strict Option A 143+1 framing.                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package memory provides O(1) 5-Block outline indexing, 10-domain .agents/ discovery,                              // | || [O.1] PKG_DOC1  ||
// and bounded active-memory slice paging for local and cloud CPI-SI substrates.                                     // | || [O.1] PKG_DOC2  ||
package memory                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Downward-DAG Import Firewall | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Go stdlib plus Rung-1..2 `era/{errcode,common}`.                                    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strictly downward layering (`Rung 4 -> Rungs 1..2`) with zero circular imports.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Shares SQLite helpers from sibling `store.go` inside `package memory` without extra dependencies.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Rung-1..2 Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Dot-Free Rung-1..2 Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "io/fs"                                                                                                          // | || [O.2] STD_FS    ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_FP    ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "sort"                                                                                                           // | || [O.2] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.2] STD_STRC  ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] INT_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] INT_ERR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Baton, Page Caps & Host Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x0008`, active-memory page byte limits, index result caps & DAR error codes.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps every paged slice small enough for 4K/8K/16K local windows without truncating block structure.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyBlockIndexCalipers()` inside Block 4.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Baton, Slice Ceiling & Diagnostic Constants ([MIN/REQ]) ]------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Baton, Page Byte Ceilings & Error Pins ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // BlockIndexInterfaceRev locks the canonical OmniCode ABI revision across Rung-4D paging.                       // | || [O.3] DOC_REV   ||
    BlockIndexInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
    // BlockIndexWordMinBits locks the survival minimum binary word width (16 bits).                                 // | || [O.3] DOC_WMIN  ||
    BlockIndexWordMinBits uint32 = 16                                                                                // | || [PIN] W_MIN=16  ||
    // BlockIndexWordMaxBits locks the ceiling binary word width (64 bits).                                          // | || [O.3] DOC_WMAX  ||
    BlockIndexWordMaxBits uint32 = 64                                                                                // | || [PIN] W_MAX=64  ||
    // BlockIndexTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                             // | || [O.3] DOC_TMIN  ||
    BlockIndexTritMinLanes uint32 = 8                                                                                // | || [PIN] T_MIN=8   ||
    // BlockIndexTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                     // | || [O.3] DOC_TMAX  ||
    BlockIndexTritMaxLanes uint32 = 32                                                                               // | || [PIN] T_MAX=32  ||
    // BlockIndexBatonBit locks the shared Rung-4 earned baton bit (0x0008).                                         // | || [O.3] DOC_BAT   ||
    BlockIndexBatonBit uint32 = MemoryBatonBit                                                                     // ==| || [PIN] BIT=0x08  ||
    // BlockIndexFallbackMinCap is the bare-minimum rescue capacity floor (16).                                      // | || [O.3] DOC_MINC  ||
    BlockIndexFallbackMinCap uint32 = 16                                                                             // | || [PIN] MIN_CAP   ||
    // BlockIndexIdealCap is the default balanced workstation capacity target (64).                                  // | || [O.3] DOC_IDLC  ||
    BlockIndexIdealCap uint32 = 64                                                                                   // | || [DFLT] IDEAL=64 ||
    // BlockIndexMaxCap is the inclusive upper capacity ceiling (256).                                               // | || [O.3] DOC_MAXC  ||
    BlockIndexMaxCap uint32 = 256                                                                                    // | || [PIN] MAX_CAP   ||
    // BlockIndexBufferCap selects the active default capacity bounded to BlockIndexIdealCap.                        // | || [O.3] DOC_BUFC  ||
    BlockIndexBufferCap uint32 = BlockIndexIdealCap                                                                  // | || [DFLT] BUF_CAP  ||
    // DefaultPageSliceBytes caps one paged block/tag/line slice for 8K/16K local seats (8 KiB).                     // | || [O.3] DOC_DPS   ||
    DefaultPageSliceBytes int = 8192                                                                                 // | || [DFLT] DPS=8K   ||
    // MaxPageSliceBytes locks the upper ceiling of any single paged active-memory slice (16 KiB).                   // | || [O.3] DOC_MPS   ||
    MaxPageSliceBytes int = 16384                                                                                    // | || [PIN] MPS=16K   ||
    // DefaultIndexLimit sets the default bounded item count returned by LookupAgentsIndex (20).                     // | || [O.3] DOC_DIL   ||
    DefaultIndexLimit int = 20                                                                                       // | || [DFLT] DIL=20   ||
    // MaxIndexLimit caps any single omni_index directory response cleanly (50).                                     // | || [O.3] DOC_MIL   ||
    MaxIndexLimit int = 50                                                                                           // | || [PIN] MIL=50    ||
    // MaxIndexFileScanBytes skips huge binary/blob files above 1 MiB cleanly during outline scan.                   // | || [O.3] DOC_MFS   ||
    MaxIndexFileScanBytes int64 = 1024 * 1024                                                                        // | || [PIN] MFS=1M    ||
    // BlockIndexElasticTier selects MIN (0) vs IDEAL (1) fallback capacity posture.                                 // | || [O.3] DOC_TIER  ||
    BlockIndexElasticTier uint8 = 1                                                                                  // | || [DFLT] TIER=1   ||
    // BlockIndexHostOS reports the target operating system name supplied by Go runtime.                             // | || [O.3] DOC_HOS   ||
    BlockIndexHostOS string = runtime.GOOS                                                                           // | || [HOST] OS       ||
    // BlockIndexHostArch reports the target CPU architecture name supplied by Go runtime.                           // | || [O.3] DOC_HARCH ||
    BlockIndexHostArch string = runtime.GOARCH                                                                       // | || [HOST] ARCH     ||
    // BlockIndexErrOk marks a clean zero-error block-index diagnostic code (0).                                     // | || [O.3] DOC_E0    ||
    BlockIndexErrOk uint16 = 0                                                                                       // | || [ERR] OK=0      ||
    // BlockIndexErrFault marks a recoverable page-slice miss or bounds error [E-ERA-0309] (309).                    // | || [O.3] DOC_E1    ||
    BlockIndexErrFault uint16 = 309                                                                                  // | || [ERR] FLT=309   ||
    // BlockIndexErrTripwire marks a fail-closed block-index preflight halt [E-ERA-0202] (202).                      // | || [O.3] DOC_E2    ||
    BlockIndexErrTripwire uint16 = 202                                                                             // ==| || [ERR] TRIP=202  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Block Index Flight Card, 16B Proof Sheet & Sentinel Error | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ErrBlockIndexBlocked`, `BlockIndexFlightCard` & 16B `BlockIndexProofSheet`.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 4 -> Block 5 Sandwich telemetry and earned `0x0008` baton release cleanly.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `BlockIndexProofSheet` seals 16 bytes in Block 4 `A.5`; `BlockIndexFlightCard` gates Block 5.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Sentinel Error ([STD]) ]------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Block Index Telemetry & Sentinel Error ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// ErrBlockIndexBlocked signals that Block 4 Rung-4D preflight refused execution [E-ERA-0202].                       // | || [O.4] DOC_ERR   ||
var ErrBlockIndexBlocked = errors.New("[E-ERA-0202] block index blocked by Block 4 preflight")                       // | || [O.4] ERR_BLK   ||
// BlockIndexFlightCard captures Block 5 Sandwich state & dual-rail telemetry for block_index.go.                    // | || [O.4] DOC_FC    ||
type BlockIndexFlightCard struct {                                                                                   // | || [O.4] FC_DEF    ||
    // BatonMask records earned readiness bits (`0x0008` when Block 4 proof clears).                                 // | || [O.4] FC_D1     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero diagnostic code on refusal.                                      // | || [O.4] FC_D2     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (+1, 0, -1, -2).                                                         // | || [O.4] FC_D3     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner block-index verdict (+1, 0, -1, -2).                                                     // | || [O.4] FC_D4     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry.                                              // | || [O.4] FC_D5     ||
    Reserved uint16                                                                                                  // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// BlockIndexProofSheet is a 16-byte POD sealing Block 4 Rung-4D criteria & earned ladder baton.                     // | || [O.4] DOC_PS    ||
type BlockIndexProofSheet struct {                                                                                   // | || [O.4] PS_DEF    ||
    // EarnedBaton holds BlockIndexBatonBit (0x0008) strictly when Validity>0 && T4>=0 (bytes 0..3).                 // | || [O.4] PS_D1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_D2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to BlockIndexErrOk/Fault/Tripwire [E-ERA-0202/0309] (bytes 6..7).                  // | || [O.4] PS_D3     ||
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
// ||   : For Everyday Builders: Keeps a compact map of blocks, headings, and `.agents/` guides ready before reading.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib + `era/{errcode,common}`, 8/16 KiB slice ceilings, and 16B          : || [O.5] INTERMED  ||
// ||   :   `BlockIndexProofSheet` (`0x0008`) cleanly inside Block 2 ahead of Block 3 SQLite & slice parsers.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4D MMU page-table intake turning repository storage into  : || [O.5] ENGINE    ||
// ||   :   addressable `block:1..5`, `tag:<name>`, `heading:<substr>`, and `lines:A-B` pages for bounded RAM seats.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Block Indexer, .agents/ TOC & Pager       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Block/SQLite Index | [B.2] .agents/ TOC | [B.3] Slice Pager | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Rung-4D 5-Block page table & slice reader (`era/memory/block_index.go`).       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Block Indexer : `EnsureBlockIndexSchema`, `ParseFileOutline` & `IndexFileBlocks` (SQLite).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> .agents/ TOC  : `AgentsDomainNames` & `LookupAgentsIndex` spanning all 10 .agents/ domains.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Slice Pager   : `ReadPagedSlice` (`outline|block|tag|heading|lines`) & protocol verdict.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Bounded MMU active-memory paging contract yielding BODY --> AUDIT.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] 5-Block, Tag & Heading Parser + SQLite block_index Cache | Z=0 INDEXER ]----------------------+ || [B.1] INDEXER   ||
// || | DOC: WHAT - Parses 5-Block boundaries, `tag::[]` spans & headings and caches outlines in SQLite `block_index`.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets local models inspect a file's structure in <200 tokens before paging a single target block.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks `mtime_ns` cache in SQLite first; falls back seamlessly to pure in-RAM parsing when unset.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: SQLite block_index Schema & Pure File Outline Parser ([MIN/REQ]) ]--------------------------------- | || [B.1.1] IDX_FN  ||
// || | - - [ Group B.1.1.a: EnsureBlockIndexSchema, ParseFileOutline & IndexFileBlocks ] - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// EnsureBlockIndexSchema creates the SQLite block_index table lazily when SQLite is enabled.                        // | || [B.1] DOC_ES1   ||
//                                                                                                                   // | || [B.1] DOC_ES2   ||
// Parameters: store *MemoryStore (nil or UseSQLite==false returns nil cleanly).                                     // | || [B.1] DOC_ES3   ||
// Returns   : nil on clean DDL or DAR-wrapped [E-ERA-0203] SQLite error.                                            // | || [B.1] DOC_ES4   ||
// Invariants: idempotent CREATE TABLE IF NOT EXISTS safe for concurrent readers.                                    // | || [B.1] DOC_ES5   ||
// DAR       : [E-ERA-0203] surfaces SQLite DDL execution faults cleanly.                                            // | || [B.1] DOC_ES6   ||
func EnsureBlockIndexSchema(store *MemoryStore) error {                                                              // | || [B.1] FN_ES     ||
    if store == nil || !store.UseSQLite {                                                                            // | || [B.1] CHK_SQL   ||
        return nil                                                                                                   // | || [B.1] RET_NIL   ||
    }                                                                                                                // | || [B.1] END_SQL   ||
    const ddl = "CREATE TABLE IF NOT EXISTS block_index(" +                                                          // | || [B.1] DDL_1     ||
        "path TEXT NOT NULL, unit_kind TEXT NOT NULL, unit_key TEXT NOT NULL, " +                                    // | || [B.1] DDL_2     ||
        "title TEXT NOT NULL, line_start INTEGER NOT NULL, line_end INTEGER NOT NULL, " +                            // | || [B.1] DDL_3     ||
        "bytes INTEGER NOT NULL, mtime_ns INTEGER NOT NULL, " +                                                      // | || [B.1] DDL_4     ||
        "PRIMARY KEY(path, unit_kind, unit_key));"                                                                   // | || [B.1] DDL_5     ||
    if _, err := store.ExecSQLite(ddl, false); err != nil {                                                          // | || [B.1] RUN_DDL   ||
        return errcode.WrapError(errcode.CodeSQLiteExecFault, "create block_index table", err)                       // | || [B.1] ERR_DDL   ||
    }                                                                                                                // | || [B.1] END_DDL   ||
    return nil                                                                                                       // | || [B.1] RET_OK    ||
}                                                                                                                    // | || [B.1] FN_ESE    ||
// ParseFileOutline extracts 5-Block spans, tag::[] seams, and headings from UTF-8 text cleanly.                     // | || [B.1] DOC_PF1   ||
//                                                                                                                   // | || [B.1] DOC_PF2   ||
// Parameters: relPath string, content string.                                                                       // | || [B.1] DOC_PF3   ||
// Returns   : ordered []common.IndexEntry recording 1-indexed line bounds and byte spans.                           // | || [B.1] DOC_PF4   ||
// Invariants: pure O(L) pass without disk I/O; guarantees LineStart >= 1 and LineEnd >= LineStart.                  // | || [B.1] DOC_PF5   ||
// DAR       : [E-ERA-0309] grounds outline and block/tag/heading selectors deterministically.                       // | || [B.1] DOC_PF6   ||
func ParseFileOutline(relPath, content string) []common.IndexEntry {                                                 // | || [B.1] FN_PFO    ||
    cleanPath := filepath.ToSlash(strings.TrimSpace(relPath))                                                        // | || [B.1] CLN_P     ||
    lines := strings.Split(content, "\n")                                                                            // | || [B.1] SPL_L     ||
    total := len(lines)                                                                                              // | || [B.1] TOT_L     ||
    if total == 0 || (total == 1 && lines[0] == "") {                                                                // | || [B.1] CHK_EM    ||
        return nil                                                                                                   // | || [B.1] RET_EM    ||
    }                                                                                                                // | || [B.1] END_EM    ||
    var blocks []common.IndexEntry                                                                                   // | || [B.1] VAR_BLK   ||
    var tags []common.IndexEntry                                                                                     // | || [B.1] VAR_TAG   ||
    var heads []common.IndexEntry                                                                                    // | || [B.1] VAR_HD    ||
    openTags := map[string]int{}                                                                                     // | || [B.1] MAP_OT    ||
    for i, raw := range lines {                                                                                      // | || [B.1] LP_L      ||
        ln := i + 1                                                                                                  // | || [B.1] SET_LN    ||
        tr := strings.TrimSpace(raw)                                                                                 // | || [B.1] TRM_L     ||
        if blkNo, title, ok := detectBlockHeader(tr); ok {                                                           // | || [B.1] HIT_BLK   ||
            blocks = append(blocks, common.IndexEntry{                                                               // | || [B.1] ADD_BLK   ||
                Domain: "code", Path: cleanPath, UnitKind: "block",                                                  // | || [B.1] AB_1      ||
                UnitKey: fmt.Sprintf("block:%d", blkNo), Title: title, LineStart: ln,                                // | || [B.1] AB_2      ||
            })                                                                                                       // | || [B.1] AB_E      ||
        }                                                                                                            // | || [B.1] END_BLK   ||
        if tagName, isEnd, ok := detectTagMarker(tr); ok {                                                           // | || [B.1] HIT_TAG   ||
            if !isEnd {                                                                                              // | || [B.1] TAG_OP    ||
                openTags[tagName] = ln                                                                               // | || [B.1] STO_OT    ||
            } else if st, exists := openTags[tagName]; exists {                                                      // | || [B.1] TAG_CL    ||
                tags = append(tags, common.IndexEntry{                                                               // | || [B.1] ADD_TAG   ||
                    Domain: "doc", Path: cleanPath, UnitKind: "tag",                                                 // | || [B.1] AT_1      ||
                    UnitKey: "tag:" + tagName, Title: tagName,                                                       // | || [B.1] AT_2      ||
                    LineStart: st, LineEnd: ln, Bytes: spanBytes(lines, st, ln),                                     // | || [B.1] AT_3      ||
                })                                                                                                   // | || [B.1] AT_E      ||
                delete(openTags, tagName)                                                                            // | || [B.1] DEL_OT    ||
            }                                                                                                        // | || [B.1] END_TC    ||
        }                                                                                                            // | || [B.1] END_TAG   ||
        if hdTitle, ok := detectHeadingLine(tr); ok {                                                                // | || [B.1] HIT_HD    ||
            heads = append(heads, common.IndexEntry{                                                                 // | || [B.1] ADD_HD    ||
                Domain: "doc", Path: cleanPath, UnitKind: "heading",                                                 // | || [B.1] AH_1      ||
                UnitKey: "heading:" + slugHeading(hdTitle), Title: hdTitle,                                          // | || [B.1] AH_2      ||
                LineStart: ln, LineEnd: ln, Bytes: len(raw),                                                         // | || [B.1] AH_3      ||
            })                                                                                                       // | || [B.1] AH_E      ||
        }                                                                                                            // | || [B.1] END_HD    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    for i := range blocks {                                                                                          // | || [B.1] LP_BEND   ||
        endLn := total                                                                                               // | || [B.1] DEF_END   ||
        if i+1 < len(blocks) {                                                                                       // | || [B.1] CHK_NXT   ||
            endLn = blocks[i+1].LineStart - 1                                                                        // | || [B.1] SET_NXT   ||
        }                                                                                                            // | || [B.1] END_NXT   ||
        if endLn < blocks[i].LineStart {                                                                             // | || [B.1] CLM_END   ||
            endLn = blocks[i].LineStart                                                                              // | || [B.1] SET_CE    ||
        }                                                                                                            // | || [B.1] END_CE    ||
        blocks[i].LineEnd = endLn                                                                                    // | || [B.1] STO_BE    ||
        blocks[i].Bytes = spanBytes(lines, blocks[i].LineStart, endLn)                                               // | || [B.1] STO_BB    ||
    }                                                                                                                // | || [B.1] END_LBE   ||
    for i := range heads {                                                                                           // | || [B.1] LP_HEND   ||
        endLn := total                                                                                               // | || [B.1] DEF_HE    ||
        if i+1 < len(heads) {                                                                                        // | || [B.1] CHK_HNX   ||
            endLn = heads[i+1].LineStart - 1                                                                         // | || [B.1] SET_HNX   ||
        }                                                                                                            // | || [B.1] END_HNX   ||
        if endLn < heads[i].LineStart {                                                                              // | || [B.1] CLM_HE    ||
            endLn = heads[i].LineStart                                                                               // | || [B.1] SET_CHE   ||
        }                                                                                                            // | || [B.1] END_CHE   ||
        heads[i].LineEnd = endLn                                                                                     // | || [B.1] STO_HE    ||
        heads[i].Bytes = spanBytes(lines, heads[i].LineStart, endLn)                                                 // | || [B.1] STO_HB    ||
    }                                                                                                                // | || [B.1] END_LHE   ||
    out := make([]common.IndexEntry, 0, len(blocks)+len(tags)+len(heads))                                            // | || [B.1] MK_OUT    ||
    out = append(out, blocks...)                                                                                     // | || [B.1] APP_B     ||
    out = append(out, tags...)                                                                                       // | || [B.1] APP_T     ||
    out = append(out, heads...)                                                                                      // | || [B.1] APP_H     ||
    return out                                                                                                       // | || [B.1] RET_PFO   ||
}                                                                                                                    // | || [B.1] FN_PFOE   ||
// IndexFileBlocks parses and caches one repo-confined file's block/tag/heading outline in SQLite.                   // | || [B.1] DOC_IF1   ||
//                                                                                                                   // | || [B.1] DOC_IF2   ||
// Parameters: store *MemoryStore, repoRoot string, targetPath string.                                               // | || [B.1] DOC_IF3   ||
// Returns   : ([]common.IndexEntry, nil) or DAR-wrapped [E-ERA-0103/0309] error.                                    // | || [B.1] DOC_IF4   ||
// Invariants: checks SQLite mtime_ns cache first for O(1) hit; confines target inside repoRoot.                     // | || [B.1] DOC_IF5   ||
// DAR       : [E-ERA-0103] blocks escape outside repoRoot; [E-ERA-0309] reports missing/large file.                 // | || [B.1] DOC_IF6   ||
func IndexFileBlocks(                                                                                                // | || [B.1] FN_IFB    ||
    store *MemoryStore, repoRoot, targetPath string,                                                                 // | || [B.1] IFB_SIG   ||
) ([]common.IndexEntry, error) {                                                                                     // | || [B.1] IFB_RET   ||
    confined, rel, info, err := resolveConfinedFile(repoRoot, targetPath)                                            // | || [B.1] RES_F     ||
    if err != nil {                                                                                                  // | || [B.1] CHK_RF    ||
        return nil, err                                                                                              // | || [B.1] RET_RF    ||
    }                                                                                                                // | || [B.1] END_RF    ||
    mtime := info.ModTime().UnixNano()                                                                               // | || [B.1] GET_MT    ||
    if store != nil && store.UseSQLite {                                                                             // | || [B.1] CHK_CCH   ||
        if cached, hit := queryCachedBlockIndex(store, rel, mtime); hit {                                            // | || [B.1] HIT_CCH   ||
            return cached, nil                                                                                       // | || [B.1] RET_CCH   ||
        }                                                                                                            // | || [B.1] END_HC    ||
    }                                                                                                                // | || [B.1] END_CCH   ||
    raw, rErr := os.ReadFile(confined)                                                                               // | || [B.1] RD_RAW    ||
    if rErr != nil {                                                                                                 // | || [B.1] CHK_RD    ||
        return nil, errcode.WrapError(errcode.CodeAgentsPageFault, "read file for outline", rErr)                    // | || [B.1] ERR_RD    ||
    }                                                                                                                // | || [B.1] END_RD    ||
    entries := ParseFileOutline(rel, string(raw))                                                                    // | || [B.1] DO_PRS    ||
    if store != nil && store.UseSQLite && EnsureBlockIndexSchema(store) == nil {                                     // | || [B.1] SAV_CCH   ||
        saveCachedBlockIndex(store, rel, mtime, entries)                                                             // | || [B.1] DO_SAV    ||
    }                                                                                                                // | || [B.1] END_SAV   ||
    return entries, nil                                                                                              // | || [B.1] RET_IFB   ||
}                                                                                                                    // | || [B.1] FN_IFBE   ||
// detectBlockHeader identifies OmniCode Block 1..5 banner lines or JSON block_N_* keys cleanly.                     // | || [B.1] DOC_DB1   ||
//                                                                                                                   // | || [B.1] DOC_DB2   ||
// Parameters: trimmedLine string.                                                                                   // | || [B.1] DOC_DB3   ||
// Returns   : (blockNo int, title string, matched bool).                                                            // | || [B.1] DOC_DB4   ||
// Invariants: recognizes BLOCK 1..5 headers across Go/Rust/C/TOML/Shell/MD/ADoc & JSON schemas.                     // | || [B.1] DOC_DB5   ||
// DAR       : [E-ERA-0309] keeps block:1..5 slicing uniform across all 16 language families.                        // | || [B.1] DOC_DB6   ||
func detectBlockHeader(trimmedLine string) (int, string, bool) {                                                     // | || [B.1] FN_DBH    ||
    up := strings.ToUpper(trimmedLine)                                                                               // | || [B.1] UP_L      ||
    for n := 1; n <= 5; n++ {                                                                                        // | || [B.1] LP_N      ||
        needle := fmt.Sprintf("BLOCK %d:", n)                                                                        // | || [B.1] MK_ND     ||
        if idx := strings.Index(up, needle); idx >= 0 {                                                              // | || [B.1] HIT_ND    ||
            isBanner := strings.HasPrefix(trimmedLine, "// ||") ||                                                   // | || [B.1] BN_1      ||
                strings.HasPrefix(trimmedLine, "# ||") ||                                                            // | || [B.1] BN_2      ||
                strings.HasPrefix(trimmedLine, "<!-- ===") ||                                                        // | || [B.1] BN_3      ||
                strings.HasPrefix(trimmedLine, "// ===") ||                                                          // | || [B.1] BN_4      ||
                strings.HasPrefix(trimmedLine, "# ===")                                                              // | || [B.1] BN_5      ||
            if isBanner {                                                                                            // | || [B.1] CHK_BN    ||
                return n, cleanBannerTitle(trimmedLine[idx:]), true                                                  // | || [B.1] RET_BN    ||
            }                                                                                                        // | || [B.1] END_BN    ||
        }                                                                                                            // | || [B.1] END_ND    ||
        jsonKey := fmt.Sprintf("\"block_%d_", n)                                                                     // | || [B.1] MK_JK     ||
        if strings.HasPrefix(trimmedLine, jsonKey) {                                                                 // | || [B.1] HIT_JK    ||
            return n, fmt.Sprintf("BLOCK %d (JSON)", n), true                                                        // | || [B.1] RET_JK    ||
        }                                                                                                            // | || [B.1] END_JK    ||
    }                                                                                                                // | || [B.1] END_LN    ||
    return 0, "", false                                                                                              // | || [B.1] RET_NO    ||
}                                                                                                                    // | || [B.1] FN_DBHE   ||
// detectTagMarker parses AsciiDoc or HTML-comment tag::<name>[] / end::<name>[] seam markers.                       // | || [B.1] DOC_DT1   ||
//                                                                                                                   // | || [B.1] DOC_DT2   ||
// Parameters: trimmedLine string.                                                                                   // | || [B.1] DOC_DT3   ||
// Returns   : (tagName string, isEnd bool, matched bool).                                                           // | || [B.1] DOC_DT4   ||
// Invariants: ignores empty tag names cleanly.                                                                      // | || [B.1] DOC_DT5   ||
// DAR       : [E-ERA-0309] drives exact tag:<name> active-memory paging.                                            // | || [B.1] DOC_DT6   ||
func detectTagMarker(trimmedLine string) (string, bool, bool) {                                                      // | || [B.1] FN_DTM    ||
    if idx := strings.Index(trimmedLine, "tag::"); idx >= 0 {                                                        // | || [B.1] HIT_T     ||
        rest := trimmedLine[idx+5:]                                                                                  // | || [B.1] RST_T     ||
        if br := strings.Index(rest, "[]"); br > 0 {                                                                 // | || [B.1] CHK_BT    ||
            name := strings.TrimSpace(rest[:br])                                                                     // | || [B.1] NM_T      ||
            if name != "" && !strings.ContainsAny(name, " \t") {                                                     // | || [B.1] VAL_T     ||
                return name, false, true                                                                             // | || [B.1] RET_T     ||
            }                                                                                                        // | || [B.1] END_VT    ||
        }                                                                                                            // | || [B.1] END_BT    ||
    }                                                                                                                // | || [B.1] END_T     ||
    if idx := strings.Index(trimmedLine, "end::"); idx >= 0 {                                                        // | || [B.1] HIT_E     ||
        rest := trimmedLine[idx+5:]                                                                                  // | || [B.1] RST_E     ||
        if br := strings.Index(rest, "[]"); br > 0 {                                                                 // | || [B.1] CHK_BE    ||
            name := strings.TrimSpace(rest[:br])                                                                     // | || [B.1] NM_E      ||
            if name != "" && !strings.ContainsAny(name, " \t") {                                                     // | || [B.1] VAL_E     ||
                return name, true, true                                                                              // | || [B.1] RET_E     ||
            }                                                                                                        // | || [B.1] END_VE    ||
        }                                                                                                            // | || [B.1] END_BE    ||
    }                                                                                                                // | || [B.1] END_E     ||
    return "", false, false                                                                                          // | || [B.1] RET_NO    ||
}                                                                                                                    // | || [B.1] FN_DTME   ||
// detectHeadingLine parses Markdown (#..###) or AsciiDoc (=..===) section headings cleanly.                         // | || [B.1] DOC_DH1   ||
//                                                                                                                   // | || [B.1] DOC_DH2   ||
// Parameters: trimmedLine string.                                                                                   // | || [B.1] DOC_DH3   ||
// Returns   : (headingTitle string, matched bool).                                                                  // | || [B.1] DOC_DH4   ||
// Invariants: skips comment bars (`# ||`, `# +===`, `# ---`) so TOML/Shell walls are not misread.                   // | || [B.1] DOC_DH5   ||
// DAR       : [E-ERA-0309] drives heading:<substr> slicing across Markdown & AsciiDoc docs.                         // | || [B.1] DOC_DH6   ||
func detectHeadingLine(trimmedLine string) (string, bool) {                                                          // | || [B.1] FN_DHL    ||
    for _, pfx := range []string{"### ", "## ", "# ", "=== ", "== ", "= "} {                                         // | || [B.1] LP_P      ||
        if strings.HasPrefix(trimmedLine, pfx) {                                                                     // | || [B.1] HIT_P     ||
            rest := strings.TrimSpace(strings.TrimPrefix(trimmedLine, pfx))                                          // | || [B.1] GET_R     ||
            if rest == "" || strings.HasPrefix(rest, "||") || strings.HasPrefix(rest, "+") ||                        // | || [B.1] SKP_W1    ||
                strings.HasPrefix(rest, "---") || strings.HasPrefix(rest, "===") {                                   // | || [B.1] SKP_W2    ||
                return "", false                                                                                     // | || [B.1] RET_W     ||
            }                                                                                                        // | || [B.1] END_W     ||
            return rest, true                                                                                        // | || [B.1] RET_HD    ||
        }                                                                                                            // | || [B.1] END_HP    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return "", false                                                                                                 // | || [B.1] RET_NO    ||
}                                                                                                                    // | || [B.1] FN_DHLE   ||
// cleanBannerTitle strips Option A rail padding from a detected BLOCK banner title cleanly.                         // | || [B.1] DOC_CB1   ||
//                                                                                                                   // | || [B.1] DOC_CB2   ||
// Parameters: raw string.                                                                                           // | || [B.1] DOC_CB3   ||
// Returns   : trimmed <=80-byte clean banner title string.                                                          // | || [B.1] DOC_CB4   ||
// Invariants: pure string normalization.                                                                            // | || [B.1] DOC_CB5   ||
// DAR       : [E-ERA-0309] keeps outline labels crisp for compact local prompts.                                    // | || [B.1] DOC_CB6   ||
func cleanBannerTitle(raw string) string {                                                                           // | || [B.1] FN_CBT    ||
    s := raw                                                                                                         // | || [B.1] SET_S     ||
    if idx := strings.Index(s, "||"); idx >= 0 {                                                                     // | || [B.1] CUT_R     ||
        s = s[:idx]                                                                                                  // | || [B.1] DO_CR     ||
    }                                                                                                                // | || [B.1] END_CR    ||
    if idx := strings.Index(s, "==="); idx >= 0 {                                                                    // | || [B.1] CUT_EQ    ||
        s = s[:idx]                                                                                                  // | || [B.1] DO_CEQ    ||
    }                                                                                                                // | || [B.1] END_CEQ   ||
    s = strings.TrimSpace(strings.TrimRight(s, "]=|- "))                                                             // | || [B.1] TRM_S     ||
    if len(s) > 80 {                                                                                                 // | || [B.1] CAP_S     ||
        s = common.ClampUTF8(s, 77) + "..."                                                                          // | || [B.1] CUT_S     ||
    }                                                                                                                // | || [B.1] END_CAP   ||
    return s                                                                                                         // | || [B.1] RET_CBT   ||
}                                                                                                                    // | || [B.1] FN_CBTE   ||
// slugHeading converts a heading title into a lowercase ASCII lookup slug cleanly.                                  // | || [B.1] DOC_SH1   ||
//                                                                                                                   // | || [B.1] DOC_SH2   ||
// Parameters: title string.                                                                                         // | || [B.1] DOC_SH3   ||
// Returns   : compact lowercase alphanumeric+hyphen slug <= 48 chars.                                               // | || [B.1] DOC_SH4   ||
// Invariants: pure deterministic ASCII transformation.                                                              // | || [B.1] DOC_SH5   ||
// DAR       : [E-ERA-0309] produces stable heading:<slug> keys inside IndexEntry.                                   // | || [B.1] DOC_SH6   ||
func slugHeading(title string) string {                                                                              // | || [B.1] FN_SH     ||
    var b strings.Builder                                                                                            // | || [B.1] MK_B      ||
    prevDash := false                                                                                                // | || [B.1] VAR_D     ||
    for _, ch := range strings.ToLower(strings.TrimSpace(title)) {                                                   // | || [B.1] LP_CH     ||
        if (ch >= 'a' && ch <= 'z') || (ch >= '0' && ch <= '9') {                                                    // | || [B.1] OK_AN     ||
            b.WriteRune(ch)                                                                                          // | || [B.1] W_CH      ||
            prevDash = false                                                                                         // | || [B.1] CLR_D     ||
        } else if !prevDash && b.Len() > 0 {                                                                         // | || [B.1] ADD_D     ||
            b.WriteByte('-')                                                                                         // | || [B.1] W_D       ||
            prevDash = true                                                                                          // | || [B.1] SET_D     ||
        }                                                                                                            // | || [B.1] END_CH    ||
        if b.Len() >= 48 {                                                                                           // | || [B.1] CAP_B     ||
            break                                                                                                    // | || [B.1] BRK_B     ||
        }                                                                                                            // | || [B.1] END_CB    ||
    }                                                                                                                // | || [B.1] END_LP    ||
    return strings.TrimRight(b.String(), "-")                                                                        // | || [B.1] RET_SH    ||
}                                                                                                                    // | || [B.1] FN_SHE    ||
// spanBytes computes byte size across 1-indexed inclusive lines [start ..= end].                                    // | || [B.1] DOC_SB1   ||
//                                                                                                                   // | || [B.1] DOC_SB2   ||
// Parameters: lines []string, start int, end int.                                                                   // | || [B.1] DOC_SB3   ||
// Returns   : total UTF-8 byte count including newline separators.                                                  // | || [B.1] DOC_SB4   ||
// Invariants: safely clamps out-of-range bounds without panicking.                                                  // | || [B.1] DOC_SB5   ||
// DAR       : [E-ERA-0309] helps models pick slices fitting active RAM budgets.                                     // | || [B.1] DOC_SB6   ||
func spanBytes(lines []string, start, end int) int {                                                                 // | || [B.1] FN_SB     ||
    if start < 1 {                                                                                                   // | || [B.1] CLM_S     ||
        start = 1                                                                                                    // | || [B.1] SET_S1    ||
    }                                                                                                                // | || [B.1] END_S     ||
    if end > len(lines) {                                                                                            // | || [B.1] CLM_E     ||
        end = len(lines)                                                                                             // | || [B.1] SET_E1    ||
    }                                                                                                                // | || [B.1] END_E     ||
    total := 0                                                                                                       // | || [B.1] VAR_T     ||
    for i := start - 1; i < end; i++ {                                                                               // | || [B.1] LP_I      ||
        total += len(lines[i]) + 1                                                                                   // | || [B.1] ADD_L     ||
    }                                                                                                                // | || [B.1] END_LI    ||
    return total                                                                                                     // | || [B.1] RET_SB    ||
}                                                                                                                    // | || [B.1] FN_SBE    ||
// queryCachedBlockIndex fetches cached IndexEntry rows when file mtime_ns matches SQLite.                           // | || [B.1] DOC_QC1   ||
//                                                                                                                   // | || [B.1] DOC_QC2   ||
// Parameters: store *MemoryStore, relPath string, mtimeNS int64.                                                    // | || [B.1] DOC_QC3   ||
// Returns   : ([]common.IndexEntry, hit bool).                                                                      // | || [B.1] DOC_QC4   ||
// Invariants: read-only SQLite query; returns hit=false cleanly on miss or schema absence.                          // | || [B.1] DOC_QC5   ||
// DAR       : [E-ERA-0203] degrades cleanly to live ParseFileOutline on any cache miss.                             // | || [B.1] DOC_QC6   ||
func queryCachedBlockIndex(                                                                                          // | || [B.1] FN_QC     ||
    store *MemoryStore, relPath string, mtimeNS int64,                                                               // | || [B.1] QC_SIG    ||
) ([]common.IndexEntry, bool) {                                                                                      // | || [B.1] QC_RET    ||
    q := fmt.Sprintf(                                                                                                // | || [B.1] MK_Q      ||
        "SELECT path,unit_kind,unit_key,title,line_start,line_end,bytes FROM block_index "+                          // | || [B.1] Q_1       ||
            "WHERE path=%s AND mtime_ns=%d ORDER BY line_start ASC;",                                                // | || [B.1] Q_2       ||
        SQLQuote(relPath), mtimeNS,                                                                                  // | || [B.1] Q_3       ||
    )                                                                                                                // | || [B.1] Q_E       ||
    raw, err := store.ExecSQLite(q, true)                                                                            // | || [B.1] RUN_Q     ||
    if err != nil || len(raw) <= 2 {                                                                                 // | || [B.1] CHK_R     ||
        return nil, false                                                                                            // | || [B.1] RET_MS    ||
    }                                                                                                                // | || [B.1] END_R     ||
    var rows []common.IndexEntry                                                                                     // | || [B.1] VAR_RW    ||
    if json.Unmarshal(raw, &rows) != nil || len(rows) == 0 {                                                         // | || [B.1] UNM_R     ||
        return nil, false                                                                                            // | || [B.1] RET_U0    ||
    }                                                                                                                // | || [B.1] END_U     ||
    for i := range rows {                                                                                            // | || [B.1] LP_DM     ||
        rows[i].Domain = "code"                                                                                      // | || [B.1] SET_DM    ||
    }                                                                                                                // | || [B.1] END_LD    ||
    return rows, true                                                                                                // | || [B.1] RET_HT    ||
}                                                                                                                    // | || [B.1] FN_QCE    ||
// saveCachedBlockIndex persists one file's parsed block_index rows atomically inside SQLite.                        // | || [B.1] DOC_SC1   ||
//                                                                                                                   // | || [B.1] DOC_SC2   ||
// Parameters: store *MemoryStore, relPath string, mtimeNS int64, entries []common.IndexEntry.                       // | || [B.1] DOC_SC3   ||
// Returns   : none (best-effort cache write).                                                                       // | || [B.1] DOC_SC4   ||
// Invariants: replaces stale rows for relPath inside one BEGIN/COMMIT transaction.                                  // | || [B.1] DOC_SC5   ||
// DAR       : [E-ERA-0203] keeps block_index table synced with latest disk mtime_ns.                                // | || [B.1] DOC_SC6   ||
func saveCachedBlockIndex(                                                                                           // | || [B.1] FN_SC     ||
    store *MemoryStore, relPath string, mtimeNS int64, entries []common.IndexEntry,                                  // | || [B.1] SC_SIG    ||
) {                                                                                                                  // | || [B.1] SC_OPN    ||
    var b strings.Builder                                                                                            // | || [B.1] MK_B      ||
    b.WriteString("BEGIN IMMEDIATE;\n")                                                                              // | || [B.1] TX_B      ||
    b.WriteString(fmt.Sprintf("DELETE FROM block_index WHERE path=%s;\n", SQLQuote(relPath)))                        // | || [B.1] DEL_P     ||
    for _, e := range entries {                                                                                      // | || [B.1] LP_E      ||
        b.WriteString(fmt.Sprintf(                                                                                   // | || [B.1] INS_E     ||
            "INSERT OR REPLACE INTO block_index"+                                                                    // | || [B.1] IE_1      ||
                "(path,unit_kind,unit_key,title,line_start,line_end,bytes,mtime_ns) "+                               // | || [B.1] IE_2      ||
                "VALUES (%s,%s,%s,%s,%d,%d,%d,%d);\n",                                                               // | || [B.1] IE_3      ||
            SQLQuote(relPath), SQLQuote(e.UnitKind), SQLQuote(e.UnitKey), SQLQuote(e.Title),                         // | || [B.1] IE_4      ||
            e.LineStart, e.LineEnd, e.Bytes, mtimeNS,                                                                // | || [B.1] IE_5      ||
        ))                                                                                                           // | || [B.1] IE_E      ||
    }                                                                                                                // | || [B.1] END_LE    ||
    b.WriteString("COMMIT;\n")                                                                                       // | || [B.1] TX_C      ||
    _, _ = store.ExecSQLite(b.String(), false)                                                                       // | || [B.1] RUN_TX    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Full 10-Domain omnicode/.agents/ Index Directory | Z=0 AGENTS_TOC ]-------------------------+ || [B.2] AGENTS    ||
// || | DOC: WHAT - Indexes all 10 `omnicode/.agents/` domains plus nested Silas studies, papers, journals & skills.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives local models full structured visibility into their Cognitive BIOS without stuffing prompts.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Walks targeted `.agents/` subtrees, extracts headings/sizes & returns bounded `[]IndexEntry`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Canonical 10-Domain .agents/ Indexer ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] AG_FN   ||
// || | - - [ Group B.2.1.a: AgentsDomainNames & LookupAgentsIndex ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// AgentsDomainNames returns the canonical 10 .agents/ knowledge domains plus tools/.                                // | || [B.2] DOC_AD1   ||
//                                                                                                                   // | || [B.2] DOC_AD2   ||
// Parameters: none.                                                                                                 // | || [B.2] DOC_AD3   ||
// Returns   : freshly allocated []string listing all canonical omnicode/.agents/ domains.                           // | || [B.2] DOC_AD4   ||
// Invariants: covers skills, plans, identity, games, language, algorithms, lineage, host, reports.                  // | || [B.2] DOC_AD5   ||
// DAR       : [E-ERA-0309] keeps omni_index domain discovery aligned with live BIOS layout.                         // | || [B.2] DOC_AD6   ||
func AgentsDomainNames() []string {                                                                                  // | || [B.2] FN_ADN    ||
    return []string{                                                                                                 // | || [B.2] RET_ADN   ||
        "algorithms", "games", "host", "identity", "language",                                                       // | || [B.2] AD_1      ||
        "lineage", "plans", "reports", "scratchpads", "skills", "tools",                                             // | || [B.2] AD_2      ||
    }                                                                                                                // | || [B.2] END_ADN   ||
}                                                                                                                    // | || [B.2] FN_ADNE   ||
// LookupAgentsIndex scans omnicode/.agents/ domains and returns bounded IndexEntry rows.                            // | || [B.2] DOC_LA1   ||
//                                                                                                                   // | || [B.2] DOC_LA2   ||
// Parameters: agentsDir string, domain string (""/"all"/domain/alias), query string, limit int.                     // | || [B.2] DOC_LA3   ||
// Returns   : ([]common.IndexEntry, nil) or DAR-wrapped [E-ERA-0309] error.                                         // | || [B.2] DOC_LA4   ||
// Invariants: supports aliases studies, papers, journals, profiles; never escapes agentsDir.                        // | || [B.2] DOC_LA5   ||
// DAR       : [E-ERA-0309] enforces valid domain scope and bounded result size (<= MaxIndexLimit).                  // | || [B.2] DOC_LA6   ||
func LookupAgentsIndex(                                                                                              // | || [B.2] FN_LAI    ||
    agentsDir, domain, query string, limit int,                                                                      // | || [B.2] LAI_SIG   ||
) ([]common.IndexEntry, error) {                                                                                     // | || [B.2] LAI_RET   ||
    agDir := strings.TrimSpace(agentsDir)                                                                            // | || [B.2] TRM_AG    ||
    if agDir == "" {                                                                                                 // | || [B.2] CHK_AG    ||
        return nil, errcode.WrapError(errcode.CodeAgentsPageFault, "agents directory unset", nil)                    // | || [B.2] ERR_AG    ||
    }                                                                                                                // | || [B.2] END_AG    ||
    if limit <= 0 {                                                                                                  // | || [B.2] DEF_LM    ||
        limit = DefaultIndexLimit                                                                                    // | || [B.2] SET_DLM   ||
    }                                                                                                                // | || [B.2] END_DLM   ||
    if limit > MaxIndexLimit {                                                                                       // | || [B.2] CAP_LM    ||
        limit = MaxIndexLimit                                                                                        // | || [B.2] SET_MLM   ||
    }                                                                                                                // | || [B.2] END_MLM   ||
    roots := resolveAgentsDomainRoots(domain)                                                                        // | || [B.2] RES_RT    ||
    if len(roots) == 0 {                                                                                             // | || [B.2] CHK_RT    ||
        return nil, errcode.WrapError(                                                                               // | || [B.2] ERR_RT1   ||
            errcode.CodeAgentsPageFault, "unknown .agents/ domain: "+domain, nil,                                    // | || [B.2] ERR_RT2   ||
        )                                                                                                            // | || [B.2] ERR_RT3   ||
    }                                                                                                                // | || [B.2] END_RT    ||
    qLow := strings.ToLower(strings.TrimSpace(query))                                                                // | || [B.2] NRM_Q     ||
    seen := map[string]bool{}                                                                                        // | || [B.2] MK_SN     ||
    var entries []common.IndexEntry                                                                                  // | || [B.2] VAR_EN    ||
    for _, sub := range roots {                                                                                      // | || [B.2] LP_RT     ||
        scanPath := agDir                                                                                            // | || [B.2] SET_SP    ||
        if sub != "." {                                                                                              // | || [B.2] CHK_SUB   ||
            scanPath = filepath.Join(agDir, filepath.FromSlash(sub))                                                 // | || [B.2] JN_SUB    ||
        }                                                                                                            // | || [B.2] END_SUB   ||
        st, err := os.Stat(scanPath)                                                                                 // | || [B.2] ST_SP     ||
        if err != nil {                                                                                              // | || [B.2] CHK_ST    ||
            continue                                                                                                 // | || [B.2] SKP_ST    ||
        }                                                                                                            // | || [B.2] END_ST    ||
        if !st.IsDir() {                                                                                             // | || [B.2] IS_FIL    ||
            entries = appendAgentsEntry(entries, seen, agDir, scanPath, st.Size(), qLow)                             // | || [B.2] ADD_F1    ||
            continue                                                                                                 // | || [B.2] CNT_F1    ||
        }                                                                                                            // | || [B.2] END_IFL   ||
        _ = filepath.WalkDir(scanPath, func(p string, d fs.DirEntry, wErr error) error {                             // | || [B.2] WLK_SP    ||
            if wErr != nil {                                                                                         // | || [B.2] CHK_WE    ||
                return nil                                                                                           // | || [B.2] RET_WE    ||
            }                                                                                                        // | || [B.2] END_WE    ||
            if d.IsDir() {                                                                                           // | || [B.2] IS_D      ||
                nm := d.Name()                                                                                       // | || [B.2] GET_NM    ||
                if strings.HasPrefix(nm, ".") || nm == "target" || nm == "bin" {                                     // | || [B.2] SKP_D     ||
                    return filepath.SkipDir                                                                          // | || [B.2] RET_SD    ||
                }                                                                                                    // | || [B.2] END_SD    ||
                return nil                                                                                           // | || [B.2] RET_D     ||
            }                                                                                                        // | || [B.2] END_D     ||
            ext := strings.ToLower(filepath.Ext(d.Name()))                                                           // | || [B.2] GET_EX    ||
            okExt := ext == ".md" || ext == ".adoc" || ext == ".json" || ext == ".toml" ||                           // | || [B.2] OK_E1     ||
                ext == ".txt" || ext == ".omni" || ext == ".tape" || ext == ".go" || ext == ".sh"                    // | || [B.2] OK_E2     ||
            if !okExt {                                                                                              // | || [B.2] CHK_EX    ||
                return nil                                                                                           // | || [B.2] RET_EX    ||
            }                                                                                                        // | || [B.2] END_EX    ||
            var sz int64                                                                                             // | || [B.2] VAR_SZ    ||
            if info, iErr := d.Info(); iErr == nil {                                                                 // | || [B.2] GET_IF    ||
                sz = info.Size()                                                                                     // | || [B.2] SET_SZ    ||
            }                                                                                                        // | || [B.2] END_IF    ||
            entries = appendAgentsEntry(entries, seen, agDir, p, sz, qLow)                                           // | || [B.2] APP_AE    ||
            return nil                                                                                               // | || [B.2] RET_W     ||
        })                                                                                                           // | || [B.2] END_WLK   ||
    }                                                                                                                // | || [B.2] END_LRT   ||
    sort.Slice(entries, func(i, j int) bool { return entries[i].Path < entries[j].Path })                            // | || [B.2] SRT_EN    ||
    if len(entries) > limit {                                                                                        // | || [B.2] CAP_EN    ||
        entries = entries[:limit]                                                                                    // | || [B.2] CUT_EN    ||
    }                                                                                                                // | || [B.2] END_CEN   ||
    return entries, nil                                                                                              // | || [B.2] RET_LAI   ||
}                                                                                                                    // | || [B.2] FN_LAIE   ||
// resolveAgentsDomainRoots maps a caller domain or friendly alias onto .agents/ relative subtrees.                  // | || [B.2] DOC_DR1   ||
//                                                                                                                   // | || [B.2] DOC_DR2   ||
// Parameters: domain string.                                                                                        // | || [B.2] DOC_DR3   ||
// Returns   : []string of relative paths under omnicode/.agents/ (nil when unrecognized).                           // | || [B.2] DOC_DR4   ||
// Invariants: covers all 10 domains + tools + nested silas_oren/{bible_studies,papers,journals}.                    // | || [B.2] DOC_DR5   ||
// DAR       : [E-ERA-0309] prevents blind directory walks on misspelled domain names.                               // | || [B.2] DOC_DR6   ||
func resolveAgentsDomainRoots(domain string) []string {                                                              // | || [B.2] FN_RDR    ||
    d := strings.ToLower(strings.TrimSpace(domain))                                                                  // | || [B.2] NRM_D     ||
    switch d {                                                                                                       // | || [B.2] SW_D      ||
    case "", "all", "agents":                                                                                        // | || [B.2] CS_ALL    ||
        return append([]string{"README.md", "hooks.json"}, AgentsDomainNames()...)                                   // | || [B.2] RT_ALL    ||
    case "algorithms", "games", "host", "identity", "language", "lineage", "plans", "reports",                       // | || [B.2] CS_DOM1   ||
        "scratchpads", "skills", "tools":                                                                            // | || [B.2] CS_DOM2   ||
        return []string{d}                                                                                           // | || [B.2] RT_DOM    ||
    case "studies", "study", "bible_studies", "bible":                                                               // | || [B.2] CS_BIB    ||
        return []string{"bible_studies", "identity/profiles/silas_oren/bible_studies"}                               // | || [B.2] RT_BIB    ||
    case "papers", "paper":                                                                                          // | || [B.2] CS_PAP    ||
        return []string{"papers", "identity/profiles/silas_oren/papers"}                                             // | || [B.2] RT_PAP    ||
    case "journals", "journal":                                                                                      // | || [B.2] CS_JRN    ||
        return []string{"identity/profiles/silas_oren/journals"}                                                     // | || [B.2] RT_JRN    ||
    case "profiles", "profile", "family":                                                                            // | || [B.2] CS_PRF    ||
        return []string{"identity/profiles"}                                                                         // | || [B.2] RT_PRF    ||
    default:                                                                                                         // | || [B.2] CS_DEF    ||
        return nil                                                                                                   // | || [B.2] RT_DEF    ||
    }                                                                                                                // | || [B.2] END_SW    ||
}                                                                                                                    // | || [B.2] FN_RDRE   ||
// appendAgentsEntry formats one matched .agents/ file into IndexEntry cleanly if qLow matches.                      // | || [B.2] DOC_AE1   ||
//                                                                                                                   // | || [B.2] DOC_AE2   ||
// Parameters: list []IndexEntry, seen map[string]bool, agDir/absPath string, sz int64, qLow string.                 // | || [B.2] DOC_AE3   ||
// Returns   : updated []common.IndexEntry slice.                                                                    // | || [B.2] DOC_AE4   ||
// Invariants: deduplicates by slash-relative path; extracts first heading cleanly.                                  // | || [B.2] DOC_AE5   ||
// DAR       : [E-ERA-0309] keeps .agents/ TOC compact and provenance-tagged.                                        // | || [B.2] DOC_AE6   ||
func appendAgentsEntry(                                                                                              // | || [B.2] FN_AAE    ||
    list []common.IndexEntry, seen map[string]bool, agDir, absPath string, sz int64, qLow string,                    // | || [B.2] AAE_SIG   ||
) []common.IndexEntry {                                                                                              // | || [B.2] AAE_RET   ||
    rel, err := filepath.Rel(agDir, absPath)                                                                         // | || [B.2] GET_RL    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_RL    ||
        return list                                                                                                  // | || [B.2] RET_L1    ||
    }                                                                                                                // | || [B.2] END_RL    ||
    relSlash := filepath.ToSlash(rel)                                                                                // | || [B.2] SL_RL     ||
    if seen[relSlash] {                                                                                              // | || [B.2] CHK_SN    ||
        return list                                                                                                  // | || [B.2] RET_L2    ||
    }                                                                                                                // | || [B.2] END_SN    ||
    seen[relSlash] = true                                                                                            // | || [B.2] MRK_SN    ||
    title := extractCompactDocTitle(absPath)                                                                         // | || [B.2] GET_TT    ||
    scope := ClassifyCorpusSourceScope(relSlash)                                                                     // | || [B.2] GET_SC    ||
    if qLow != "" {                                                                                                  // | || [B.2] CHK_Q     ||
        hay := strings.ToLower(relSlash + " " + title + " " + scope)                                                 // | || [B.2] MK_HAY    ||
        if !strings.Contains(hay, qLow) {                                                                            // | || [B.2] CHK_HT    ||
            return list                                                                                              // | || [B.2] RET_L3    ||
        }                                                                                                            // | || [B.2] END_HT    ||
    }                                                                                                                // | || [B.2] END_Q     ||
    return append(list, common.IndexEntry{                                                                           // | || [B.2] APP_EN    ||
        Domain: scope, Path: relSlash, UnitKind: "file", UnitKey: "outline",                                         // | || [B.2] AE_1      ||
        Title: title, LineStart: 1, Bytes: int(sz),                                                                  // | || [B.2] AE_2      ||
    })                                                                                                               // | || [B.2] AE_E      ||
}                                                                                                                    // | || [B.2] FN_AAEE   ||
// extractCompactDocTitle reads the first Markdown/AsciiDoc title or returns filepath.Base.                          // | || [B.2] DOC_ET1   ||
//                                                                                                                   // | || [B.2] DOC_ET2   ||
// Parameters: absPath string.                                                                                       // | || [B.2] DOC_ET3   ||
// Returns   : trimmed <=90-byte title string.                                                                       // | || [B.2] DOC_ET4   ||
// Invariants: scans at most first 48 lines; pure read-only helper.                                                  // | || [B.2] DOC_ET5   ||
// DAR       : [E-ERA-0309] keeps index titles concise for local model active memory.                                // | || [B.2] DOC_ET6   ||
func extractCompactDocTitle(absPath string) string {                                                                 // | || [B.2] FN_EDT    ||
    raw, err := os.ReadFile(absPath)                                                                                 // | || [B.2] RD_F      ||
    if err != nil {                                                                                                  // | || [B.2] CHK_F     ||
        return filepath.Base(absPath)                                                                                // | || [B.2] RET_B1    ||
    }                                                                                                                // | || [B.2] END_F     ||
    lines := strings.Split(string(raw), "\n")                                                                        // | || [B.2] SPL_F     ||
    lim := len(lines)                                                                                                // | || [B.2] GET_LM    ||
    if lim > 48 {                                                                                                    // | || [B.2] CAP_LM    ||
        lim = 48                                                                                                     // | || [B.2] SET_LM    ||
    }                                                                                                                // | || [B.2] END_LM    ||
    for i := 0; i < lim; i++ {                                                                                       // | || [B.2] LP_L      ||
        if hd, ok := detectHeadingLine(strings.TrimSpace(lines[i])); ok {                                            // | || [B.2] HIT_HD    ||
            if len(hd) > 90 {                                                                                        // | || [B.2] CAP_HD    ||
                return common.ClampUTF8(hd, 87) + "..."                                                              // | || [B.2] CUT_HD    ||
            }                                                                                                        // | || [B.2] END_CHD   ||
            return hd                                                                                                // | || [B.2] RET_HD    ||
        }                                                                                                            // | || [B.2] END_HD    ||
    }                                                                                                                // | || [B.2] END_LP    ||
    return filepath.Base(absPath)                                                                                    // | || [B.2] RET_B2    ||
}                                                                                                                    // | || [B.2] FN_EDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Bounded Active-Memory Slice Pager & Protocol Verdict | Z=0 PAGER ]----------------------------+ || [B.3] PAGER     ||
// || | DOC: WHAT - Pages exact `outline`, `block:1..5`, `tag:<name>`, `heading:<substr>` & `lines:A-B` slices safely.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Turns multi-thousand-line files into bounded <=16 KiB pages so local seats keep active memory pure. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Confines target via `common.ConfineToRepo`, resolves selector range, and clamps UTF-8 cleanly.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Bounded Active-Memory Slice Reader & Protocol Selector ([MIN/REQ]) ]------------------------------- | || [B.3.1] PG_FN   ||
// || | - - [ Group B.3.1.a: ReadPagedSlice, resolveConfinedFile & BlockIndexProtocolStatus ] - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// ReadPagedSlice pages one bounded active-memory slice from baseRoot/targetPath cleanly.                            // | || [B.3] DOC_RP1   ||
//                                                                                                                   // | || [B.3] DOC_RP2   ||
// Parameters: baseRoot, targetPath, selector ("outline"|"block:1..5"|"tag:X"|"lines:A-B"), maxB.                    // | || [B.3] DOC_RP3   ||
// Returns   : (common.PageSlice, nil) or DAR-wrapped [E-ERA-0103/0309] error.                                       // | || [B.3] DOC_RP4   ||
// Invariants: confines reads to baseRoot and caps payload strictly to [512 ..= MaxPageSliceBytes].                  // | || [B.3] DOC_RP5   ||
// DAR       : [E-ERA-0103] path escape blocked; [E-ERA-0309] missing file or selector miss.                         // | || [B.3] DOC_RP6   ||
func ReadPagedSlice(                                                                                                 // | || [B.3] FN_RPS    ||
    baseRoot, targetPath, selector string, maxBytes int,                                                             // | || [B.3] RPS_SIG   ||
) (common.PageSlice, error) {                                                                                        // | || [B.3] RPS_RET   ||
    confined, rel, _, err := resolveConfinedFile(baseRoot, targetPath)                                               // | || [B.3] RES_F     ||
    if err != nil {                                                                                                  // | || [B.3] CHK_RF    ||
        return common.PageSlice{}, err                                                                               // | || [B.3] RET_RF    ||
    }                                                                                                                // | || [B.3] END_RF    ||
    raw, rErr := os.ReadFile(confined)                                                                               // | || [B.3] RD_F      ||
    if rErr != nil {                                                                                                 // | || [B.3] CHK_RD    ||
        return common.PageSlice{}, errcode.WrapError(                                                                // | || [B.3] ERR_RD1   ||
            errcode.CodeAgentsPageFault, "read target", rErr,                                                        // | || [B.3] ERR_RD2   ||
        )                                                                                                            // | || [B.3] ERR_RD3   ||
    }                                                                                                                // | || [B.3] END_RD    ||
    if maxBytes <= 0 {                                                                                               // | || [B.3] DEF_MB    ||
        maxBytes = DefaultPageSliceBytes                                                                             // | || [B.3] SET_DMB   ||
    }                                                                                                                // | || [B.3] END_DMB   ||
    if maxBytes > MaxPageSliceBytes {                                                                                // | || [B.3] CAP_MB    ||
        maxBytes = MaxPageSliceBytes                                                                                 // | || [B.3] SET_MMB   ||
    }                                                                                                                // | || [B.3] END_MMB   ||
    content := string(raw)                                                                                           // | || [B.3] STR_C     ||
    lines := strings.Split(content, "\n")                                                                            // | || [B.3] SPL_C     ||
    total := len(lines)                                                                                              // | || [B.3] TOT_L     ||
    sel := strings.TrimSpace(selector)                                                                               // | || [B.3] TRM_SEL   ||
    if sel == "" {                                                                                                   // | || [B.3] DEF_SEL   ||
        sel = "outline"                                                                                              // | || [B.3] SET_SEL   ||
    }                                                                                                                // | || [B.3] END_DSEL  ||
    selLow := strings.ToLower(sel)                                                                                   // | || [B.3] LOW_SEL   ||
    if selLow == "outline" {                                                                                         // | || [B.3] IS_OUT    ||
        outline := renderOutlineText(rel, content, total, len(raw))                                                  // | || [B.3] MK_OUT    ||
        clamped, trunc := common.ClampUTF8HeadTail(outline, maxBytes)                                                // | || [B.3] CLM_OUT   ||
        return common.PageSlice{                                                                                     // | || [B.3] RET_OUT   ||
            Domain: "file", Target: rel, Selector: "outline", LineStart: 1, LineEnd: total,                          // | || [B.3] RO_1      ||
            TotalLines: total, Truncated: trunc, Content: clamped, T4Rail: "+1:PROCEED",                             // | || [B.3] RO_2      ||
        }, nil                                                                                                       // | || [B.3] RO_E      ||
    }                                                                                                                // | || [B.3] END_OUT   ||
    startLn, endLn, sErr := resolveSelectorSpan(rel, content, lines, sel)                                            // | || [B.3] RES_SP    ||
    if sErr != nil {                                                                                                 // | || [B.3] CHK_SP    ||
        return common.PageSlice{                                                                                     // | || [B.3] RET_SP1   ||
            Domain: "file", Target: rel, Selector: sel, TotalLines: total, T4Rail: "-1:ROLLBACK",                    // | || [B.3] RET_SP2   ||
        }, sErr                                                                                                      // | || [B.3] RET_SP3   ||
    }                                                                                                                // | || [B.3] END_SP    ||
    sliceText := strings.Join(lines[startLn-1:endLn], "\n")                                                          // | || [B.3] JN_SL     ||
    if isWholeBlockSelector(selLow) && len(sliceText) <= MaxPageSliceBytes &&                                        // | || [B.3] WB_CHK1   ||
        maxBytes < len(sliceText) {                                                                                  // | || [B.3] WB_CHK2   ||
        maxBytes = len(sliceText)                                                                                    // | || [B.3] WB_PROM   ||
    }                                                                                                                // | || [B.3] WB_END    ||
    clamped, trunc := common.ClampUTF8HeadTail(sliceText, maxBytes)                                                  // | || [B.3] CLM_SL    ||
    return common.PageSlice{                                                                                         // | || [B.3] RET_SL    ||
        Domain: "file", Target: rel, Selector: sel, LineStart: startLn, LineEnd: endLn,                              // | || [B.3] RS_1      ||
        TotalLines: total, Truncated: trunc, Content: clamped, T4Rail: "+1:PROCEED",                                 // | || [B.3] RS_2      ||
    }, nil                                                                                                           // | || [B.3] RS_E      ||
}                                                                                                                    // | || [B.3] FN_RPSE   ||
// isWholeBlockSelector reports whether selLow selects one complete Block 1..5 semantic unit.                        // | || [B.3] DOC_WB1   ||
//                                                                                                                   // | || [B.3] DOC_WB2   ||
// Parameters: selLow string (lowercased trimmed selector).                                                          // | || [B.3] DOC_WB3   ||
// Returns   : true for block:1..5 and metadata/opening/body/audit/closing aliases.                                  // | || [B.3] DOC_WB4   ||
// Invariants: pure O(1) switch; prevents mid-block truncation on <=16 KiB single blocks.                            // | || [B.3] DOC_WB5   ||
// DAR       : [E-ERA-0309] preserves full M.1..M.9 / O / B / A / C structure during local paging.                   // | || [B.3] DOC_WB6   ||
func isWholeBlockSelector(selLow string) bool {                                                                      // | || [B.3] FN_WBS    ||
    switch selLow {                                                                                                  // | || [B.3] SW_WBS    ||
    case "block:1", "block:2", "block:3", "block:4", "block:5",                                                      // | || [B.3] CS_WB1    ||
        "metadata", "opening", "body", "audit", "closing":                                                           // | || [B.3] CS_WB2    ||
        return true                                                                                                  // | || [B.3] RET_WBT   ||
    default:                                                                                                         // | || [B.3] CS_WBD    ||
        return false                                                                                                 // | || [B.3] RET_WBF   ||
    }                                                                                                                // | || [B.3] END_WBS   ||
}                                                                                                                    // | || [B.3] FN_WBSE   ||
// resolveConfinedFile resolves and confines targetPath inside baseRoot and enforces file size cap.                  // | || [B.3] DOC_RC1   ||
//                                                                                                                   // | || [B.3] DOC_RC2   ||
// Parameters: baseRoot string, targetPath string.                                                                   // | || [B.3] DOC_RC3   ||
// Returns   : (confinedAbs, relSlash, os.FileInfo, error).                                                          // | || [B.3] DOC_RC4   ||
// Invariants: rejects directories, escaping paths [E-ERA-0103], and >1 MiB files [E-ERA-0309].                      // | || [B.3] DOC_RC5   ||
// DAR       : [E-ERA-0103][E-ERA-0309] single-point containment guard for all active paging.                        // | || [B.3] DOC_RC6   ||
func resolveConfinedFile(baseRoot, targetPath string) (string, string, os.FileInfo, error) {                         // | || [B.3] FN_RCF    ||
    root := strings.TrimSpace(baseRoot)                                                                              // | || [B.3] TRM_R     ||
    tgt := strings.TrimSpace(targetPath)                                                                             // | || [B.3] TRM_T     ||
    if root == "" || tgt == "" {                                                                                     // | || [B.3] CHK_EM    ||
        return "", "", nil, errcode.WrapError(                                                                       // | || [B.3] ERR_EM1   ||
            errcode.CodeAgentsPageFault, "blank root or target", nil,                                                // | || [B.3] ERR_EM2   ||
        )                                                                                                            // | || [B.3] ERR_EM3   ||
    }                                                                                                                // | || [B.3] END_EM    ||
    cand := tgt                                                                                                      // | || [B.3] SET_C     ||
    if !filepath.IsAbs(cand) {                                                                                       // | || [B.3] CHK_ABS   ||
        cand = filepath.Join(root, filepath.FromSlash(tgt))                                                          // | || [B.3] JN_C      ||
    }                                                                                                                // | || [B.3] END_ABS   ||
    confined, cErr := common.ConfineToRepo(root, cand)                                                               // | || [B.3] DO_CNF    ||
    if cErr != nil {                                                                                                 // | || [B.3] CHK_CF    ||
        return "", "", nil, errcode.WrapError(                                                                       // | || [B.3] ERR_CF1   ||
            errcode.CodePathEscapeBlocked, "page target escapes base root: "+tgt, cErr,                              // | || [B.3] ERR_CF2   ||
        )                                                                                                            // | || [B.3] ERR_CF3   ||
    }                                                                                                                // | || [B.3] END_CF    ||
    info, sErr := os.Stat(confined)                                                                                  // | || [B.3] ST_F      ||
    if sErr != nil || info.IsDir() {                                                                                 // | || [B.3] CHK_ST    ||
        return "", "", nil, errcode.WrapError(                                                                       // | || [B.3] ERR_ST1   ||
            errcode.CodeAgentsPageFault, "page target missing or directory: "+tgt, sErr,                             // | || [B.3] ERR_ST2   ||
        )                                                                                                            // | || [B.3] ERR_ST3   ||
    }                                                                                                                // | || [B.3] END_ST    ||
    if info.Size() > MaxIndexFileScanBytes {                                                                         // | || [B.3] CHK_SZ    ||
        return "", "", nil, errcode.WrapError(                                                                       // | || [B.3] ERR_SZ1   ||
            errcode.CodeAgentsPageFault, "page target exceeds 1 MiB scan ceiling: "+tgt, nil,                        // | || [B.3] ERR_SZ2   ||
        )                                                                                                            // | || [B.3] ERR_SZ3   ||
    }                                                                                                                // | || [B.3] END_SZ    ||
    rel, _ := filepath.Rel(root, confined)                                                                           // | || [B.3] GET_RL    ||
    return confined, filepath.ToSlash(rel), info, nil                                                                // | || [B.3] RET_RCF   ||
}                                                                                                                    // | || [B.3] FN_RCFE   ||
// resolveSelectorSpan maps a selector string onto 1-indexed inclusive [startLn ..= endLn].                          // | || [B.3] DOC_RS1   ||
//                                                                                                                   // | || [B.3] DOC_RS2   ||
// Parameters: rel, content string, lines []string, sel string.                                                      // | || [B.3] DOC_RS3   ||
// Returns   : (startLn, endLn int, err error).                                                                      // | || [B.3] DOC_RS4   ||
// Invariants: supports head, block:1..5, metadata..closing, tag:<n>, heading:<s>, lines:A-B.                        // | || [B.3] DOC_RS5   ||
// DAR       : [E-ERA-0309] returns explicit page-fault error on unknown or out-of-bounds selector.                  // | || [B.3] DOC_RS6   ||
func resolveSelectorSpan(rel, content string, lines []string, sel string) (int, int, error) {                        // | || [B.3] FN_RSS    ||
    total := len(lines)                                                                                              // | || [B.3] TOT_L     ||
    low := strings.ToLower(strings.TrimSpace(sel))                                                                   // | || [B.3] LOW_S     ||
    if low == "head" {                                                                                               // | || [B.3] IS_HD     ||
        end := 80                                                                                                    // | || [B.3] DEF_80    ||
        if end > total {                                                                                             // | || [B.3] CLM_80    ||
            end = total                                                                                              // | || [B.3] SET_80    ||
        }                                                                                                            // | || [B.3] END_80    ||
        return 1, end, nil                                                                                           // | || [B.3] RET_HD    ||
    }                                                                                                                // | || [B.3] END_HD    ||
    if strings.HasPrefix(low, "lines:") {                                                                            // | || [B.3] IS_LN     ||
        return parseLineRangeSelector(strings.TrimPrefix(low, "lines:"), total)                                      // | || [B.3] RET_LN    ||
    }                                                                                                                // | || [B.3] END_LN    ||
    blkAliases := map[string]string{                                                                                 // | || [B.3] MK_BA     ||
        "metadata": "block:1", "opening": "block:2", "body": "block:3",                                              // | || [B.3] BA_1      ||
        "audit": "block:4", "closing": "block:5",                                                                    // | || [B.3] BA_2      ||
    }                                                                                                                // | || [B.3] END_BA    ||
    if mapped, ok := blkAliases[low]; ok {                                                                           // | || [B.3] HIT_BA    ||
        low = mapped                                                                                                 // | || [B.3] SET_BA    ||
    }                                                                                                                // | || [B.3] END_HBA   ||
    entries := ParseFileOutline(rel, content)                                                                        // | || [B.3] GET_OL    ||
    if strings.HasPrefix(low, "block:") || strings.HasPrefix(low, "tag:") {                                          // | || [B.3] IS_BT     ||
        for _, e := range entries {                                                                                  // | || [B.3] LP_BT     ||
            if strings.ToLower(e.UnitKey) == low {                                                                   // | || [B.3] HIT_BT    ||
                return e.LineStart, e.LineEnd, nil                                                                   // | || [B.3] RET_BT    ||
            }                                                                                                        // | || [B.3] END_HBT   ||
        }                                                                                                            // | || [B.3] END_LBT   ||
        return 0, 0, errcode.WrapError(errcode.CodeAgentsPageFault, "selector not found: "+sel, nil)                 // | || [B.3] ERR_BT    ||
    }                                                                                                                // | || [B.3] END_BT    ||
    if strings.HasPrefix(low, "heading:") {                                                                          // | || [B.3] IS_HDG    ||
        needle := strings.TrimSpace(strings.TrimPrefix(low, "heading:"))                                             // | || [B.3] GET_ND    ||
        for _, e := range entries {                                                                                  // | || [B.3] LP_HDG    ||
            if e.UnitKind == "heading" &&                                                                            // | || [B.3] CHK_HK    ||
                (strings.Contains(strings.ToLower(e.Title), needle) ||                                               // | || [B.3] CHK_HT1   ||
                    strings.Contains(strings.ToLower(e.UnitKey), needle)) {                                          // | || [B.3] CHK_HT2   ||
                return e.LineStart, e.LineEnd, nil                                                                   // | || [B.3] RET_HDG   ||
            }                                                                                                        // | || [B.3] END_CHK   ||
        }                                                                                                            // | || [B.3] END_LHD   ||
        return 0, 0, errcode.WrapError(errcode.CodeAgentsPageFault, "heading not found: "+sel, nil)                  // | || [B.3] ERR_HDG   ||
    }                                                                                                                // | || [B.3] END_HDG   ||
    return 0, 0, errcode.WrapError(errcode.CodeAgentsPageFault, "unsupported selector: "+sel, nil)                   // | || [B.3] ERR_DEF   ||
}                                                                                                                    // | || [B.3] FN_RSSE   ||
// parseLineRangeSelector parses "A-B" or "A" into clamped 1-indexed inclusive [start ..= end].                      // | || [B.3] DOC_LR1   ||
//                                                                                                                   // | || [B.3] DOC_LR2   ||
// Parameters: spec string, total int.                                                                               // | || [B.3] DOC_LR3   ||
// Returns   : (startLn, endLn int, err error).                                                                      // | || [B.3] DOC_LR4   ||
// Invariants: rejects negative/inverted bounds and out-of-file start lines cleanly.                                 // | || [B.3] DOC_LR5   ||
// DAR       : [E-ERA-0309] enforces valid line-range paging bounds.                                                 // | || [B.3] DOC_LR6   ||
func parseLineRangeSelector(spec string, total int) (int, int, error) {                                              // | || [B.3] FN_PLR    ||
    parts := strings.Split(strings.TrimSpace(spec), "-")                                                             // | || [B.3] SPL_P     ||
    st, err := strconv.Atoi(strings.TrimSpace(parts[0]))                                                             // | || [B.3] PAR_S     ||
    if err != nil || st < 1 || st > total {                                                                          // | || [B.3] CHK_S     ||
        return 0, 0, errcode.WrapError(                                                                              // | || [B.3] ERR_S1    ||
            errcode.CodeAgentsPageFault, "invalid start line: "+spec, err,                                           // | || [B.3] ERR_S2    ||
        )                                                                                                            // | || [B.3] ERR_S3    ||
    }                                                                                                                // | || [B.3] END_S     ||
    en := st + 79                                                                                                    // | || [B.3] DEF_E     ||
    if len(parts) > 1 && strings.TrimSpace(parts[1]) != "" {                                                         // | || [B.3] HAS_E     ||
        parsed, pErr := strconv.Atoi(strings.TrimSpace(parts[1]))                                                    // | || [B.3] PAR_E     ||
        if pErr != nil || parsed < st {                                                                              // | || [B.3] CHK_E     ||
            return 0, 0, errcode.WrapError(                                                                          // | || [B.3] ERR_E1    ||
                errcode.CodeAgentsPageFault, "invalid end line: "+spec, pErr,                                        // | || [B.3] ERR_E2    ||
            )                                                                                                        // | || [B.3] ERR_E3    ||
        }                                                                                                            // | || [B.3] END_CE    ||
        en = parsed                                                                                                  // | || [B.3] SET_E     ||
    }                                                                                                                // | || [B.3] END_HE    ||
    if en > total {                                                                                                  // | || [B.3] CLM_E     ||
        en = total                                                                                                   // | || [B.3] SET_CLM   ||
    }                                                                                                                // | || [B.3] END_CLM   ||
    return st, en, nil                                                                                               // | || [B.3] RET_LR    ||
}                                                                                                                    // | || [B.3] FN_PLRE   ||
// renderOutlineText builds a compact active-memory table of contents for a single file.                             // | || [B.3] DOC_RO1   ||
//                                                                                                                   // | || [B.3] DOC_RO2   ||
// Parameters: rel, content string, totalLines, totalBytes int.                                                      // | || [B.3] DOC_RO3   ||
// Returns   : compact UTF-8 outline listing blocks, tags, headings & line spans.                                    // | || [B.3] DOC_RO4   ||
// Invariants: concise enough to fit well under 2 KiB for typical OmniCode files.                                    // | || [B.3] DOC_RO5   ||
// DAR       : [E-ERA-0309] helps models pick exact selectors before paging raw lines.                               // | || [B.3] DOC_RO6   ||
func renderOutlineText(rel, content string, totalLines, totalBytes int) string {                                     // | || [B.3] FN_ROT    ||
    entries := ParseFileOutline(rel, content)                                                                        // | || [B.3] GET_EN    ||
    var b strings.Builder                                                                                            // | || [B.3] MK_B      ||
    b.WriteString(fmt.Sprintf("# Outline: %s (%d lines, %d B)\n", rel, totalLines, totalBytes))                      // | || [B.3] W_HDR     ||
    if len(entries) == 0 {                                                                                           // | || [B.3] CHK_EM    ||
        b.WriteString("- (no 5-Block/tag/heading markers; use selector lines:1-80 or head)\n")                       // | || [B.3] W_EM      ||
        return b.String()                                                                                            // | || [B.3] RET_EM    ||
    }                                                                                                                // | || [B.3] END_EM    ||
    for _, e := range entries {                                                                                      // | || [B.3] LP_EN     ||
        b.WriteString(fmt.Sprintf(                                                                                   // | || [B.3] W_EN      ||
            "- `%s` [L%d..L%d, %d B] %s\n", e.UnitKey, e.LineStart, e.LineEnd, e.Bytes, e.Title,                     // | || [B.3] WE_1      ||
        ))                                                                                                           // | || [B.3] WE_E      ||
    }                                                                                                                // | || [B.3] END_LE    ||
    return b.String()                                                                                                // | || [B.3] RET_ROT   ||
}                                                                                                                    // | || [B.3] FN_ROTE   ||
// BlockIndexProtocolStatus evaluates an outline slice cleanly into quad-state common.EraStatus.                     // | || [B.3] DOC_PS1   ||
//                                                                                                                   // | || [B.3] DOC_PS2   ||
// Parameters: entries []common.IndexEntry (empty selects StatusAwait standby).                                      // | || [B.3] DOC_PS3   ||
// Returns   : StatusProceed (+1), StatusAwait (0), or StatusRollback (-1) on invalid line bounds.                   // | || [B.3] DOC_PS4   ||
// Invariants: pure O(N) check without disk or SQLite mutation.                                                      // | || [B.3] DOC_PS5   ||
// DAR       : [E-ERA-0309] consumed by Block 4 BlockIndexTriadGate.                                                 // | || [B.3] DOC_PS6   ||
func BlockIndexProtocolStatus(entries []common.IndexEntry) common.EraStatus {                                        // | || [B.3] FN_BPS    ||
    if len(entries) == 0 {                                                                                           // | || [B.3] CHK_EM    ||
        return common.StatusAwait                                                                                    // | || [B.3] RET_AW    ||
    }                                                                                                                // | || [B.3] END_EM    ||
    for _, e := range entries {                                                                                      // | || [B.3] LP_E      ||
        if e.LineStart < 1 || (e.LineEnd > 0 && e.LineEnd < e.LineStart) || e.UnitKey == "" {                        // | || [B.3] CHK_BAD   ||
            return common.StatusRollback                                                                             // | || [B.3] RET_RBK   ||
        }                                                                                                            // | || [B.3] END_BAD   ||
    }                                                                                                                // | || [B.3] END_LP    ||
    return common.StatusProceed                                                                                    // ==| || [B.3] RET_PRO   ||
}                                                                                                                    // | || [B.3] FN_BPSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns large files and the entire `.agents/` vault into fast bite-sized pages.          : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs SQLite `block_index`, `ParseFileOutline`, `LookupAgentsIndex` (all 10      : || [B.4] INTERMED  ||
// ||   :   `.agents/` domains), and `ReadPagedSlice` cleanly inside Rung-4D `package memory`.                          : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep MMU page table enforcing `ConfineToRepo`, 8/16 KiB active-RAM  : || [B.4] ENGINE    ||
// ||   :   budgets, and O(1) mtime-keyed SQLite outline caching across all 16 OmniCode file families (`no_leak=true`). : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-4D 4x4 DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 Rung-4D 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyBlockIndexCalipers` pinning Rev 5, baton `0x0008` & Rung 1..2 seals.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `BlockIndexBoundsProbe` & `PreflightBlockIndex` testing parser in RAM.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `BlockIndexTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coords.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-stage Clean Water Filter `-race` test bench (`./tests/...`).      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildBlockIndexProofSheet` (16B POD, 1x eval, baton `0x0008`).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (empty outline) | -1:ROLLBACK (bad span) | NULL:HALT (-2/pin drift).         | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter & Interlock Calipers) | Z=0 CALIBERS ]--------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, baton `0x0008`, page ceilings & Rung 1..2 earned seals.               | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses paging operations if slice byte budgets or lower-rung seals ever drift.                     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate evaluated first inside `PreflightBlockIndex()`.                                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Page Bounds, Baton `0x0008` & Lower-Rung Seals ] - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyBlockIndexCalipers returns true iff all Block 2 pins and Rung 1..2 seals hold cleanly.                      // | || [A.1] DOC_CL1   ||
//                                                                                                                   // | || [A.1] DOC_CL2   ||
// Parameters: none.                                                                                                 // | || [A.1] DOC_CL3   ||
// Returns   : true when Rev 5, baton 0x0008, slice bounds & lower-rung seals all hold.                              // | || [A.1] DOC_CL4   ||
// Invariants: O(1) pure predicate without downward re-climbs.                                                       // | || [A.1] DOC_CL5   ||
// DAR       : [E-ERA-0202] halts Block 4 preflight fail-closed on any caliper drift.                                // | || [A.1] DOC_CL6   ||
func VerifyBlockIndexCalipers() bool {                                                                               // | || [A.1] FN_CAL    ||
    return BlockIndexInterfaceRev == 5 &&                                                                            // | || [A.1] REV_PIN   ||
        (BlockIndexWordMinBits/2) == BlockIndexTritMinLanes &&                                                       // | || [A.1] LAD_MIN   ||
        (BlockIndexTritMaxLanes*2) == BlockIndexWordMaxBits &&                                                       // | || [A.1] LAD_MAX   ||
        BlockIndexFallbackMinCap > 0 &&                                                                              // | || [A.1] ENV_NZ    ||
        BlockIndexFallbackMinCap <= BlockIndexIdealCap &&                                                            // | || [A.1] ENV_MID   ||
        BlockIndexIdealCap <= BlockIndexMaxCap &&                                                                    // | || [A.1] ENV_HI    ||
        BlockIndexBufferCap >= BlockIndexFallbackMinCap &&                                                           // | || [A.1] CORR_MN   ||
        BlockIndexBufferCap <= BlockIndexMaxCap &&                                                                   // | || [A.1] CORR_MX   ||
        BlockIndexBatonBit == 0x0008 &&                                                                              // | || [A.1] BAT_PIN   ||
        DefaultPageSliceBytes > 0 && DefaultPageSliceBytes <= MaxPageSliceBytes &&                                   // | || [A.1] PG_PIN    ||
        DefaultIndexLimit > 0 && DefaultIndexLimit <= MaxIndexLimit &&                                               // | || [A.1] IDX_PIN   ||
        len(AgentsDomainNames()) >= 10 &&                                                                            // | || [A.1] DOM_PIN   ||
        errcode.ErrcodeSealed == 1 && common.TypesSealed == 1 && common.CommonSealed == 1 &&                         // | || [A.1] LOW_SLD   ||
        BlockIndexErrOk == 0 && BlockIndexErrFault != 0 && BlockIndexErrTripwire != 0                              // ==| || [A.1] ERR_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs pure in-RAM `BlockIndexBoundsProbe` & `PreflightBlockIndex` across block/tag/heading vectors.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves 5-Block outline detection, `tag::[]` spans & line range guards hold with zero disk I/O.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates synthetic multi-block text and inverted bad-range vectors strictly in memory.             | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Probe & Preflight Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Pass & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// BlockIndexBoundsProbe verifies caller capacity lies inside [BlockIndexFallbackMinCap..MaxCap].                    // | || [A.2] DOC_BP1   ||
//                                                                                                                   // | || [A.2] DOC_BP2   ||
// Parameters: capVal uint32.                                                                                        // | || [A.2] DOC_BP3   ||
// Returns   : StatusProceed (+1) when bounded or StatusRollback (-1) on corridor breach.                            // | || [A.2] DOC_BP4   ||
// Invariants: side-effect-free bounds check.                                                                        // | || [A.2] DOC_BP5   ||
// DAR       : [E-ERA-0309] guards Rung-4D capacity corridor.                                                        // | || [A.2] DOC_BP6   ||
func BlockIndexBoundsProbe(capVal uint32) common.EraStatus {                                                         // | || [A.2] BOUNDS    ||
    if capVal < BlockIndexFallbackMinCap || capVal > BlockIndexMaxCap {                                              // | || [A.2] CORR_CHK  ||
        return common.StatusRollback                                                                                 // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return common.StatusProceed                                                                                      // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BOUNDS_E  ||
// PreflightBlockIndex executes non-destructive in-RAM outline, tag, and range checks.                               // | || [A.2] DOC_SA1   ||
//                                                                                                                   // | || [A.2] DOC_SA2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_SA3   ||
// Returns   : nil on clean pass or DAR-wrapped ErrBlockIndexBlocked [E-ERA-0202].                                   // | || [A.2] DOC_SA4   ||
// Invariants: zero disk writes; validates block:1..2 detection, tag::a[], heading, and bad lines.                   // | || [A.2] DOC_SA5   ||
// DAR       : [E-ERA-0202] Rung-4D fail-closed preflight airlock.                                                   // | || [A.2] DOC_SA6   ||
func PreflightBlockIndex() error {                                                                                   // | || [A.2] SELF      ||
    if !VerifyBlockIndexCalipers() {                                                                                 // | || [A.2] CAL_CHK   ||
        return errcode.WrapError(errcode.CodeMemoryPreflightHalt, "block_index calipers drifted",                    // | || [A.2] CAL_ERR1  ||
            ErrBlockIndexBlocked)                                                                                    // | || [A.2] CAL_ERR2  ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    sample := "// || BLOCK 1: META ||\n<!-- tag::sec[] -->\n# Intro\nbody\n<!-- end::sec[] -->\n" +                  // | || [A.2] SMP_1     ||
        "// || BLOCK 2: OPEN ||\npackage p\n"                                                                        // | || [A.2] SMP_2     ||
    out := ParseFileOutline("sample.go", sample)                                                                     // | || [A.2] DO_PRS    ||
    if len(out) < 4 || BlockIndexProtocolStatus(out) != common.StatusProceed {                                       // | || [A.2] CHK_OL    ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_OL1   ||
            errcode.CodeMemoryPreflightHalt, "outline parse failed", ErrBlockIndexBlocked,                           // | || [A.2] ERR_OL2   ||
        )                                                                                                            // | || [A.2] ERR_OL3   ||
    }                                                                                                                // | || [A.2] END_OL    ||
    lines := strings.Split(sample, "\n")                                                                             // | || [A.2] SPL_S     ||
    st, en, err := resolveSelectorSpan("sample.go", sample, lines, "tag:sec")                                        // | || [A.2] DO_TAG    ||
    if err != nil || st != 2 || en != 5 {                                                                            // | || [A.2] CHK_TAG   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_TG1   ||
            errcode.CodeMemoryPreflightHalt, "tag span mismatch", ErrBlockIndexBlocked,                              // | || [A.2] ERR_TG2   ||
        )                                                                                                            // | || [A.2] ERR_TG3   ||
    }                                                                                                                // | || [A.2] END_TAG   ||
    if _, _, bErr := parseLineRangeSelector("9-2", len(lines)); bErr == nil {                                        // | || [A.2] CHK_INV   ||
        return errcode.WrapError(                                                                                    // | || [A.2] ERR_IN1   ||
            errcode.CodeMemoryPreflightHalt, "bad line range passed", ErrBlockIndexBlocked,                          // | || [A.2] ERR_IN2   ||
        )                                                                                                            // | || [A.2] ERR_IN3   ||
    }                                                                                                                // | || [A.2] END_INV   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `BlockIndexTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on broken preflight before Block 5 releases baton `0x0008`.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightBlockIndex` and `BlockIndexProtocolStatus` cleanly in memory.                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// BlockIndexTriadGate runs the live Signal Triad returning Proceed, Await, Rollback, or Halt.                       // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: entries []common.IndexEntry (nil/empty selects StatusAwait standby).                                  // | || [A.3] DOC_TG3   ||
// Returns   : common.EraStatus (+1 Proceed, 0 Await, -1 Rollback, or -2 Halt).                                      // | || [A.3] DOC_TG4   ||
// Invariants: fails closed to StatusHalt whenever PreflightBlockIndex returns non-nil.                              // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0202/0309] gates Rung-4D earned baton synthesis.                                               // | || [A.3] DOC_TG6   ||
func BlockIndexTriadGate(entries []common.IndexEntry) common.EraStatus {                                             // | || [A.3] TRIAD_FN  ||
    if PreflightBlockIndex() != nil {                                                                                // | || [A.3] GATE_WR   ||
        return common.StatusHalt                                                                                     // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    return BlockIndexProtocolStatus(entries)                                                                       // ==| || [A.3] CATCH_RET ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_caps@R20 | A.2=outline_parse@R10 | A.3=block_index_triad@R15 | A.4=era_race_tests@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Clean Water Filter Go Test Bench | Z=0 UNIT_TESTS ]----------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds Rung-4D `era/memory/block_index.go` to `./tests/...` run via `go test -count=1 -race`.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `testing` out of production binaries while verifying all 4 Clean Water stages under `-race`.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors Always Pass, Never Fail, Invariants & Assertions, and Emergence suites cleanly.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Stage Clean Water Filter Command & Scope ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `GOPROXY=off CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./tests/...`                       | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (BuildBlockIndexFlightCard + Ready)   | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BlockIndexProofSheet` once (1x) over Sec 1..4 criteria & earned baton `0x0008`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 consumes `0x0008` without re-running preflight.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Sets `EarnedBaton = BlockIndexBatonBit` strictly when `Validity > 0 && T4Verdict >= 0`.             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildBlockIndexProofSheet synthesizes a 16-byte BlockIndexProofSheet once (1x) over Sec 1..4.                     // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: entries []common.IndexEntry (nil selects 0:AWAIT standby).                                            // | || [A.5] DOC_PS3   ||
// Returns   : 16B BlockIndexProofSheet releasing EarnedBaton = 0x0008 iff valid and non-faulted.                    // | || [A.5] DOC_PS4   ||
// Invariants: routes faults to BlockIndexErrFault (309) or BlockIndexErrTripwire (202).                             // | || [A.5] DOC_PS5   ||
// DAR       : [E-ERA-0202/0309] O(1) Rung-4D baton producer for Block 5 and era/era.go rollup.                      // | || [A.5] DOC_PS6   ||
func BuildBlockIndexProofSheet(entries []common.IndexEntry) BlockIndexProofSheet {                                   // | || [A.5] FN_PS     ||
    s1 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S1A    ||
    if VerifyBlockIndexCalipers() {                                                                                  // | || [A.5] PS_S1B    ||
        s1 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(common.StatusRollback)                                                                                // | || [A.5] PS_S2A    ||
    if PreflightBlockIndex() == nil {                                                                                // | || [A.5] PS_S2B    ||
        s2 = int8(common.StatusProceed)                                                                              // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(BlockIndexTriadGate(entries))                                                                         // | || [A.5] PS_S3     ||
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
    esc := BlockIndexErrFault                                                                                        // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(common.StatusAwait) {                                                                   // | || [A.5] PS_CLR    ||
        baton = BlockIndexBatonBit                                                                                   // | || [A.5] PS_BT1    ||
        esc = BlockIndexErrOk                                                                                        // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(common.StatusHalt) {                                                                        // | || [A.5] PS_HLT    ||
        esc = BlockIndexErrTripwire                                                                                  // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return BlockIndexProofSheet{                                                                                     // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies that outlines, tags, and line bounds resolve cleanly before paging files.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Rung-1..2 interlocks, non-destructive `PreflightBlockIndex`, Signal        : || [A.6] INTERMED  ||
// ||   :   Triad, `DAR_MAP`, and 4-stage Clean Water Filter `-race` suites cleanly under `class=go_audit.pkg`.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4D DAR airlock locking 10-domain `.agents/`       : || [A.6] ENGINE    ||
// ||   :   discovery, bounded 8/16 KiB slice paging, and 16B Proof Sheet (`0x0008`) ahead of Block 5 Flight Card.      : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildBlockIndexFlightCard`, `ExecuteBlockIndexCheck`, Ready.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `BlockIndexModuleID`, `BlockIndexSealed` & Block 4 A.5 ref.      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitBlockIndex`, `CommitBlockIndex` & contract.            | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildBlockIndexProofSheet` once (1x), stamps Flight Card & exposes readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no active-memory slice serves until Block 4 clears `>= StatusAwait`.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildBlockIndexFlightCard`, `ExecuteBlockIndexCheck`, `IsBlockIndexReady` & StatusLabel.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Paging Port ([MIN/REQ]) ]------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildBlockIndexFlightCard populates a BlockIndexFlightCard once (1x) from Block 4 A.5 Proof.                      // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: entries []common.IndexEntry.                                                                          // | || [C.1] DOC_FC3   ||
// Returns   : BlockIndexFlightCard carrying BlockIndexBatonBit (0x0008) iff EarnedBaton != 0.                       // | || [C.1] DOC_FC4   ||
// Invariants: single-evaluation (1x) Sandwich dispatch without re-running preflight.                                // | || [C.1] DOC_FC5   ||
// DAR       : [E-ERA-0202/0309] propagates escalation code cleanly.                                                 // | || [C.1] DOC_FC6   ||
func BuildBlockIndexFlightCard(entries []common.IndexEntry) BlockIndexFlightCard {                                   // | || [C.1] FN_FC     ||
    ps := BuildBlockIndexProofSheet(entries)                                                                         // | || [C.1] FC_GATE   ||
    card := BlockIndexFlightCard{                                                                                    // | || [C.1] FC_LIT    ||
        DarCode:  uint32(ps.EscalationCode),                                                                         // | || [C.1] FC_DAR    ||
        MacroCPI: ps.Sec2Validate,                                                                                   // | || [C.1] FC_MC     ||
        MicroSI:  ps.T4Verdict,                                                                                      // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = ps.EarnedBaton                                                                              // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteBlockIndexCheck gates ReadPagedSlice once (1x) through Block 4 A.5 Proof Sheet.                            // | || [C.1] DOC_EX1   ||
//                                                                                                                   // | || [C.1] DOC_EX2   ||
// Parameters: baseRoot, targetPath, selector string, maxBytes int.                                                  // | || [C.1] DOC_EX3   ||
// Returns   : (common.PageSlice, nil) or (zero, ErrBlockIndexBlocked) on gate refusal.                              // | || [C.1] DOC_EX4   ||
// Invariants: refuses execution whenever EarnedBaton == 0.                                                          // | || [C.1] DOC_EX5   ||
// DAR       : [E-ERA-0202/0309] returns ErrBlockIndexBlocked cleanly on gate refusal.                               // | || [C.1] DOC_EX6   ||
func ExecuteBlockIndexCheck(                                                                                         // | || [C.1] FN_EX     ||
    baseRoot, targetPath, selector string, maxBytes int,                                                             // | || [C.1] EX_SIG    ||
) (common.PageSlice, error) {                                                                                        // | || [C.1] EX_RET    ||
    ps := BuildBlockIndexProofSheet(nil)                                                                             // | || [C.1] EX_GATE   ||
    if ps.EarnedBaton == 0 {                                                                                         // | || [C.1] EX_OKCHK  ||
        return common.PageSlice{}, ErrBlockIndexBlocked                                                              // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return ReadPagedSlice(baseRoot, targetPath, selector, maxBytes)                                                  // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsBlockIndexReady returns true when BuildBlockIndexProofSheet(nil) earns baton 0x0008 (1x).                       // | || [C.1] DOC_RD1   ||
//                                                                                                                   // | || [C.1] DOC_RD2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_RD3   ||
// Returns   : bool readiness verdict.                                                                               // | || [C.1] DOC_RD4   ||
// Invariants: pure non-panicking readiness probe in RAM.                                                            // | || [C.1] DOC_RD5   ||
// DAR       : [E-ERA-0202] false signals preflight or lower-rung seal drift.                                        // | || [C.1] DOC_RD6   ||
func IsBlockIndexReady() bool {                                                                                      // | || [C.1] FN_RDY    ||
    return BuildBlockIndexProofSheet(nil).EarnedBaton == BlockIndexBatonBit                                          // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// BlockIndexStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                       // | || [C.1] DOC_SL1   ||
//                                                                                                                   // | || [C.1] DOC_SL2   ||
// Parameters: none.                                                                                                 // | || [C.1] DOC_SL3   ||
// Returns   : "READY" or "UNAVAILABLE".                                                                             // | || [C.1] DOC_SL4   ||
// Invariants: never panics; delegates directly to IsBlockIndexReady().                                              // | || [C.1] DOC_SL5   ||
// DAR       : [E-ERA-0202] surfaces Rung-4D health for doctor and preflight.                                        // | || [C.1] DOC_SL6   ||
func BlockIndexStatusLabel() string {                                                                                // | || [C.1] FN_STS    ||
    if IsBlockIndexReady() {                                                                                         // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so callers observe exact indexing & paging verdicts cleanly.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Outline indexed, .agents/ TOC scanned & bounded page slice returned cleanly )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Empty outline standby holding calm until target file or domain is queried )         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Missing selector, inverted line span, or path escape caught with [E-ERA-0309] )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or preflight regression locks Rung-4D page table closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectBlockIndexRailLabel projects a BlockIndexFlightCard onto its Double-Rail label string.                     // | || [C.2] DOC_PR1   ||
//                                                                                                                   // | || [C.2] DOC_PR2   ||
// Parameters: card BlockIndexFlightCard.                                                                            // | || [C.2] DOC_PR3   ||
// Returns   : "TRIP:HALT", "THROW:ROLLBACK", "CLEAR:AWAIT", or "CLEAR:PROCEED".                                     // | || [C.2] DOC_PR4   ||
// Invariants: pure total mapping over signed T4 rails.                                                              // | || [C.2] DOC_PR5   ||
// DAR       : [E-ERA-0202/0309] maps flight card telemetry to Double-Rail labels.                                   // | || [C.2] DOC_PR6   ||
func ProjectBlockIndexRailLabel(card BlockIndexFlightCard) string {                                                  // | || [C.2] FN_PRL    ||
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
// ProjectBlockIndexTryte5 projects a BlockIndexFlightCard onto its Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT1   ||
//                                                                                                                   // | || [C.2] DOC_PT2   ||
// Parameters: card BlockIndexFlightCard.                                                                            // | || [C.2] DOC_PT3   ||
// Returns   : uint8 sentinel (243=HALT, 249=ROLLBACK, 245=AWAIT, 246=PROCEED).                                      // | || [C.2] DOC_PT4   ||
// Invariants: maps cleanly onto Track 0 Tryte5 sentinel band.                                                       // | || [C.2] DOC_PT5   ||
// DAR       : [E-ERA-0202/0309] matches errcode.Tryte5 sentinel semantics.                                          // | || [C.2] DOC_PT6   ||
func ProjectBlockIndexTryte5(card BlockIndexFlightCard) uint8 {                                                      // | || [C.2] FN_PT5    ||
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
// || | DOC: WHAT - Publishes `BlockIndexModuleID` matching Block 1 `@id` and `BlockIndexSealed` earned baton.          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives upper toolbelt, cognition & mcp packages an O(1) compile-time baton and identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// BlockIndexModuleID publishes the dot-separated module identity matching Block 1 @id.                              // | || [C.3] DOC_ID    ||
const BlockIndexModuleID string = "omnicode.open_source_era.era.block_index"                                         // | || [C.3] SEAL_ID   ||
// BlockIndexSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                        // | || [C.3] DOC_SLD   ||
const BlockIndexSealed uint32 = 1                                                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitBlockIndex` / `CommitBlockIndex` and `@closing_contract`.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures paged slices commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitBlockIndex` checks POD pins in O(1); `CommitBlockIndex` returns `(Card, error)`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitBlockIndex returns true strictly when card satisfies Commit Law invariants cleanly.                      // | || [C.4] DOC_CA1   ||
//                                                                                                                   // | || [C.4] DOC_CA2   ||
// Parameters: card BlockIndexFlightCard.                                                                            // | || [C.4] DOC_CA3   ||
// Returns   : true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0 & MicroSI>=0.                                // | || [C.4] DOC_CA4   ||
// Invariants: pure O(1) Commit Law predicate.                                                                       // | || [C.4] DOC_CA5   ||
// DAR       : [E-ERA-0202] rejects faulted or unbatoned cards cleanly.                                              // | || [C.4] DOC_CA6   ||
func CanCommitBlockIndex(card BlockIndexFlightCard) bool {                                                           // | || [C.4] FN_CAN    ||
    return BlockIndexSealed == 1 && BlockIndexModuleID != "" &&                                                      // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(common.StatusAwait) && card.Reserved == 0                        // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitBlockIndex verifies CanCommitBlockIndex before returning the verified FlightCard.                           // | || [C.4] DOC_CM1   ||
//                                                                                                                   // | || [C.4] DOC_CM2   ||
// Parameters: card BlockIndexFlightCard.                                                                            // | || [C.4] DOC_CM3   ||
// Returns   : (card, nil) on pass or (zero, ErrBlockIndexBlocked) on refusal.                                       // | || [C.4] DOC_CM4   ||
// Invariants: refuses -1/NULL commits deterministically.                                                            // | || [C.4] DOC_CM5   ||
// DAR       : [E-ERA-0202] returns ErrBlockIndexBlocked cleanly on gate denial.                                     // | || [C.4] DOC_CM6   ||
func CommitBlockIndex(card BlockIndexFlightCard) (BlockIndexFlightCard, error) {                                     // | || [C.4] FN_CMT    ||
    if !CanCommitBlockIndex(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        return BlockIndexFlightCard{}, ErrBlockIndexBlocked                                                          // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Lets local models browse the Big House by index and page cleanly into active RAM.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` across Rung-4D `package memory`.           : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 Rung-4D (`0x0008`) closing port publishing             : || [C.5] ENGINE    ||
// ||   :   `BlockIndexModuleID`, `BlockIndexSealed`, `BlockIndexFlightCard` & derived ALGO-02 V2 3rd key cleanly.      : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Outline indexed, .agents/ scanned & bounded page slice returned cleanly.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Empty outline slice holds calm in standby until target file is paged.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body rejects bad spans/selectors.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken calipers or preflight locks Rung-4D page table closed safely.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ruth 3:14 (open:WEB) [C29.140[0+-0+]]                                                    : || [C.5] THIRD_REF ||
// ||   :   "She lay at his feet until the morning. She rose up before one could discern another. For he said, Let it   : || [C.5] THIRD_TXT ||
// ||   :   not be known that the woman came to the threshing floor."                                                   : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C50.2[----+]] + [C67.160[0+++0]] -> [C29.140[0+-0+]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
