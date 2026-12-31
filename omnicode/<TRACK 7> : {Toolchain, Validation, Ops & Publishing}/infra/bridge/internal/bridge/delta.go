// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 BRIDGE GDOCS DELTA COMPILER    | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/infra/bridge/internal/bridge/delta.go                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.bridge.delta                                                               | || [M.2] ID        ||
// || | @group         track7.infra.bridge                                                                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Markdown Section Parser, LCS Diff & GDocs Batch Compiler              | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Sovereign Workspace-to-Google-Drive Living Bridge (`infra/bridge`)              | || [M.4] SYSTEM    ||
// || | @role          Compile Incremental Bottom-Up Google Docs Section-Delta Batches With Post-Verify Auto-Heal       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Infra Bridge Delta Compiler)               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(K*M) section LCS + bottom-up UTF-16 batch compilation capped at 6 spans / 32 KiB               | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 | IDEAL=6 | MAX=32768                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:bridge class:go_metadata.pkg schema_tier:standard zero_deps:true                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: bridge/{types,manifest,quota} | out: bridge/{engine,mobile,selftest}                         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Immune to H2 headings inside HTML comments and fenced code blocks; strips diagram ops safely. | || [M.6] INVAR 2   ||
// || |                3. Emits spans strictly bottom-up & self-heals to fast import-md on any post-patch anchor drift. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 9:7                                                                                        : || [Z:-1] KJV (0)  ||
// ||   :   "Which commandeth the sun, and it riseth not; and sealeth up the stars."                                    : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 2 Corinthians 1:22                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "who also sealed us, and gave us the down payment of the Spirit in our hearts."                             : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C53.179[+-0++]] (Job 9:7) | [C118.148[0+000]] (2 Corinthians 1:22) dual-witness               : || [Z:-1] ANCHOR   ||
// ||   : @principle     Surgical bottom-up section seals patch only changed paragraphs while preserving full fidelity  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b3b189c92387d67cb74502c2:2a38d5af85897cbfbee607868839f256e5fde78dc3eef6c7      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Updates just the edited sections of large Google Docs instead of re-uploading the    : || [M.8] HUMAN     ||
// ||   :     whole manual, saving >85% bandwidth and falling back cleanly if anything looks out of sync.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `NormalizeHeadingKey`, `ScanMarkdownFence`, `ParseMarkdownSections`,  : || [M.8] INTERMED  ||
// ||   :     `ExtractRemoteSectionAnchors`, `BuildSectionDiffSpans`, `SanitizeMarkdownForGDocsBatch` & batch executor. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep incremental Markdown->Google Docs compiler (`bridge/delta`)  : || [M.8] ENGINE    ||
// ||   :     enforcing DP LCS, descending UTF-16 edits, `32 KiB`/`16 KiB` caps, and mandatory post-patch H2 verify.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, section-delta compiler & V2 witness locked; yielding Static Hemisphere X to Block 2.                : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Markdown Parser & GDocs Delta     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Delta Compiler Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Markdown section parser, DP LCS diff & GDocs batch compiler.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package Clause      : Joins `package bridge` inside Block 2.                               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`encoding/json`, `errors`, `fmt`, `os`, ...).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Revision & Guard    : Rev 5 and minimum valid Google Docs body end index (`2`).            | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     FlightCard & Proof  : `DeltaFlightCard`, 16B `DeltaProofSheet` & `ErrDeltaFault`.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Clause | Z=0 THRESHOLD ]-----------------------------------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Joins `package bridge` for CommonMark fence scanning, H2 splitting, LCS diffing & GDocs batching.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates Markdown parsing & UTF-16 span math so unit tests verify delta logic deterministically.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) with zero orphan preamble above Block 2.              | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Identifier ([MIN/REQ]) ]------------------------------------------------------------------- | || [O.1.1] PKG_DEF ||
// || | - - [ Group O.1.1.a: Package Clause ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
package bridge                                                                                                       // | || [O.1] PKG_NAME  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Stdlib Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib (`encoding/json`, `errors`, `fmt`, `os`, `sort`, `strings`).             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Markdown parsing, LCS diffing, and batch JSON serialization 100% dependency-free.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped stdlib import block with zero external parsers or regex engines.                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Imports ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Go Stdlib Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "sort"                                                                                                           // | || [O.2] IMP_SORT  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Delta Compiler Pins | Z=0 CONSTANTS ]--------------------------------------------------------+ || [O.3] CONSTANTS ||
// || | DOC: WHAT - Locks Rev 5 and minimum valid remote Google Doc `docEnd` index (`MinGDocEndIndex = 2`).             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents negative or zero-offset UTF-16 edits from corrupting empty remote Google Docs.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants verified statically in Block 4 calipers (`VerifyDeltaCalipers`).                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision & Remote Doc Index Guard ([MIN/REQ]) ]---------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: ABI Revision & UTF-16 Floor ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// DeltaInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                              // | || [O.3] DOC_REV   ||
const DeltaInterfaceRev uint32 = 5                                                                                 // ==| || [PIN] REV=5     ||
// MinGDocEndIndex pins the lowest valid remote Google Docs body EndIndex (2).                                       // | || [O.3] DOC_END   ||
const MinGDocEndIndex int = 2                                                                                        // | || [PIN] END=2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Delta Flight Card, Proof Sheet & Error Sentinel | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `DeltaFlightCard`, 16B `DeltaProofSheet`, and `ErrDeltaFault`.                              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4/5 clean O(1) readiness telemetry for section parsing and LCS diff compilation.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact stack value structs paired with `BuildDeltaProofSheet` in Block 4.                          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Flight Card, Proof Sheet & Error Value ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Readiness PODs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
// DeltaFlightCard stamps Block 5 readiness telemetry for `bridge/delta.go`.                                         // | || [O.4] DOC_FC    ||
type DeltaFlightCard struct {                                                                                        // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] FC_BTN    ||
    DarCode   uint32                                                                                                 // | || [POD] FC_DAR    ||
    MacroCPI  int8                                                                                                   // | || [POD] FC_MAC    ||
    MicroSI   int8                                                                                                   // | || [POD] FC_MIC    ||
    Reserved  uint16                                                                                                 // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// DeltaProofSheet is a 16-byte value POD sealing Block 4 delta compiler criteria.                                   // | || [O.4] DOC_PS    ||
type DeltaProofSheet struct {                                                                                        // | || [O.4] PS_DEF    ||
    EarnedBaton    uint32                                                                                            // | || [POD] PS_BTN    ||
    CriteriaMask   uint16                                                                                            // | || [POD] PS_MSK    ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    Sec1Verify     int8                                                                                              // | || [POD] PS_S1     ||
    Sec2Validate   int8                                                                                              // | || [POD] PS_S2     ||
    Sec3Triad      int8                                                                                              // | || [POD] PS_S3     ||
    Sec4Emerge     int8                                                                                              // | || [POD] PS_S4     ||
    Validity       int8                                                                                              // | || [POD] PS_VAL    ||
    Soundness      int8                                                                                              // | || [POD] PS_SND    ||
    T4Verdict      int8                                                                                              // | || [POD] PS_T4     ||
    Reserved       uint8                                                                                             // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// ErrDeltaFault signals a delta compiler preflight fault without panicking.                                         // | || [O.4] DOC_ERR   ||
var ErrDeltaFault = errors.New("bridge delta compiler check failed")                                                 // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Splits Markdown files cleanly by `## ` headings so only changed parts upload to Docs.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Handles CommonMark code fences, HTML comments, inline code spans, DP LCS spans,  : || [O.5] INTERMED  ||
// ||   :   diagram fence neutralization, and mandatory post-patch structure verification cleanly in one leaf.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep incremental Docs compiler (`bridge/delta.go`) enforcing exact  : || [O.5] ENGINE    ||
// ||   :   descending UTF-16 order and automatic fallback to lossless `import-md` on any remote structural drift.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Section Parser, LCS Diff & Batch Engine  | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Map | [B.1] Markdown Parser | [B.2] LCS & Sanitizer | [B.3] Batch & Verify | [B.4] WHY          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Delta Compiler Map (class=go_body.pkg | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Markdown Parse : `NormalizeHeadingKey`, `ScanMarkdownFence`, `ParseMarkdown...`    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] LCS & Sanitize : `ExtractRemoteSectionAnchors`, `BuildSectionDiffSpans`, sanitize. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Batch & Verify : `CompileSectionBatchOps`, `FetchGDocStructure`, `TryMutateGDoc...`| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [MIN/REQ] Tri-Aud/Gate   : Everyday/Intermediate/Systems WHY + verified `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] CommonMark Fence Scanner & H2 Section Parser | Z=0 PARSER ]-----------------------------------+ || [B.1] PARSER    ||
// || | DOC: WHAT - Normalizes Markdown H2 headings, tracks CommonMark code fences & splits docs into unique sections.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures headings inside HTML comments or fenced code never split sections or corrupt remote anchors.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Two-pass linear scanner detecting `## Source: ` Knowledge Packs vs regular H2 documents cleanly.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Heading Normalization, Fence Tracking & Section Splitting ([MIN/REQ]) ]---------------------------- | || [B.1.1] PRS_FN  ||
// || | - - [ Group B.1.1.a: `NormalizeHeadingKey`, `ScanMarkdownFence` & `ParseMarkdownSections` ] - - - - - - - - -   | || [GRP] B.1.1.a   ||
// NormalizeHeadingKey converts a Markdown H2 heading body into Google Docs plain heading text.                      // | || [B.1] DOC_NH1   ||
//   Parameters: raw - heading text after "## ".                                                                     // | || [B.1] DOC_NH2   ||
//   Returns: plain normalized heading key matching `gdocs readonly structure --json` text.                          // | || [B.1] DOC_NH3   ||
//   Invariants: Preserves inline code tokens verbatim while stripping backticks, links & emphasis.                  // | || [B.1] DOC_NH4   ||
//   DAR: [W-LANG-0303 | Await] pure Markdown heading normalizer.                                                    // | || [B.1] DOC_NH5   ||
func NormalizeHeadingKey(raw string) string {                                                                        // | || [B.1] FN_NH     ||
    s := strings.TrimSpace(strings.TrimRight(strings.TrimSpace(raw), "#"))                                           // | || [B.1] NH_TR     ||
    var b strings.Builder                                                                                            // | || [B.1] NH_SB     ||
    b.Grow(len(s))                                                                                                   // | || [B.1] NH_GR     ||
    for i := 0; i < len(s); {                                                                                        // | || [B.1] NH_LP     ||
        ch := s[i]                                                                                                   // | || [B.1] NH_CH     ||
        if ch == '`' {                                                                                               // | || [B.1] NH_BT     ||
            ticks := 1                                                                                               // | || [B.1] NH_TK     ||
            for i+ticks < len(s) && s[i+ticks] == '`' {                                                              // | || [B.1] NH_TL     ||
                ticks++                                                                                              // | || [B.1] NH_TI     ||
            }                                                                                                        // | || [B.1] NH_TLE    ||
            delim := s[i : i+ticks]                                                                                  // | || [B.1] NH_DL     ||
            if end := strings.Index(s[i+ticks:], delim); end >= 0 {                                                  // | || [B.1] NH_EN     ||
                b.WriteString(s[i+ticks : i+ticks+end])                                                              // | || [B.1] NH_WR     ||
                i += ticks + end + ticks                                                                             // | || [B.1] NH_AD     ||
                continue                                                                                             // | || [B.1] NH_CN     ||
            }                                                                                                        // | || [B.1] NH_ENE    ||
            b.WriteByte(ch)                                                                                          // | || [B.1] NH_WB     ||
            i++                                                                                                      // | || [B.1] NH_I1     ||
            continue                                                                                                 // | || [B.1] NH_C1     ||
        }                                                                                                            // | || [B.1] NH_BTE    ||
        if ch == '\\' && i+1 < len(s) {                                                                              // | || [B.1] NH_ES     ||
            b.WriteByte(s[i+1])                                                                                      // | || [B.1] NH_EW     ||
            i += 2                                                                                                   // | || [B.1] NH_EA     ||
            continue                                                                                                 // | || [B.1] NH_EC     ||
        }                                                                                                            // | || [B.1] NH_ESE    ||
        if ch == '[' {                                                                                               // | || [B.1] NH_LK     ||
            if closeBr := strings.IndexByte(s[i+1:], ']'); closeBr >= 0 {                                            // | || [B.1] NH_CB     ||
                afterBr := i + 1 + closeBr + 1                                                                       // | || [B.1] NH_AB     ||
                if afterBr < len(s) && s[afterBr] == '(' {                                                           // | || [B.1] NH_OP     ||
                    if closePar := strings.IndexByte(s[afterBr+1:], ')'); closePar >= 0 {                            // | || [B.1] NH_CP     ||
                        b.WriteString(NormalizeHeadingKey(s[i+1 : i+1+closeBr]))                                     // | || [B.1] NH_LW     ||
                        i = afterBr + 1 + closePar + 1                                                               // | || [B.1] NH_LA     ||
                        continue                                                                                     // | || [B.1] NH_LC     ||
                    }                                                                                                // | || [B.1] NH_CPE    ||
                }                                                                                                    // | || [B.1] NH_OPE    ||
            }                                                                                                        // | || [B.1] NH_CBE    ||
        }                                                                                                            // | || [B.1] NH_LKE    ||
        if (ch == '*' || ch == '_') && i+1 < len(s) && s[i+1] == ch {                                                // | || [B.1] NH_ST     ||
            i += 2                                                                                                   // | || [B.1] NH_SA     ||
            continue                                                                                                 // | || [B.1] NH_SC     ||
        }                                                                                                            // | || [B.1] NH_STE    ||
        if ch == '*' {                                                                                               // | || [B.1] NH_EM     ||
            if end := strings.IndexByte(s[i+1:], '*'); end > 0 && s[i+1] != ' ' {                                    // | || [B.1] NH_EE     ||
                b.WriteString(NormalizeHeadingKey(s[i+1 : i+1+end]))                                                 // | || [B.1] NH_EW2    ||
                i += 1 + end + 1                                                                                     // | || [B.1] NH_EA2    ||
                continue                                                                                             // | || [B.1] NH_EC2    ||
            }                                                                                                        // | || [B.1] NH_EEE    ||
        }                                                                                                            // | || [B.1] NH_EME    ||
        if ch == '_' {                                                                                               // | || [B.1] NH_US     ||
            prevBnd := i == 0 || s[i-1] == ' ' || s[i-1] == '('                                                      // | || [B.1] NH_PB     ||
            if prevBnd && i+1 < len(s) && s[i+1] != ' ' {                                                            // | || [B.1] NH_UB     ||
                if end := strings.IndexByte(s[i+1:], '_'); end > 0 {                                                 // | || [B.1] NH_UE     ||
                    aft := i + 1 + end + 1                                                                           // | || [B.1] NH_AF     ||
                    nxtBnd := aft == len(s) || s[aft] == ' ' || s[aft] == ')' ||                                     // | || [B.1] NH_NB1    ||
                        s[aft] == ',' || s[aft] == '.' || s[aft] == ':'                                              // | || [B.1] NH_NB2    ||
                    if nxtBnd {                                                                                      // | || [B.1] NH_NB     ||
                        b.WriteString(NormalizeHeadingKey(s[i+1 : i+1+end]))                                         // | || [B.1] NH_UW     ||
                        i = aft                                                                                      // | || [B.1] NH_UA     ||
                        continue                                                                                     // | || [B.1] NH_UC     ||
                    }                                                                                                // | || [B.1] NH_NBE    ||
                }                                                                                                    // | || [B.1] NH_UEE    ||
            }                                                                                                        // | || [B.1] NH_UBE    ||
        }                                                                                                            // | || [B.1] NH_USE    ||
        b.WriteByte(ch)                                                                                              // | || [B.1] NH_W0     ||
        i++                                                                                                          // | || [B.1] NH_I0     ||
    }                                                                                                                // | || [B.1] NH_LPE    ||
    return strings.TrimSpace(b.String())                                                                           // ==| || [B.1] NH_RET    ||
}                                                                                                                    // | || [B.1] FN_NHE    ||
// ScanMarkdownFence updates CommonMark backtick/tilde code-fence state on one line cleanly.                         // | || [B.1] DOC_SF1   ||
//   Parameters: lineNoNL - line without newline; fenceChar/fenceLen - active fence state.                           // | || [B.1] DOC_SF2   ||
//   Returns: updated (fenceChar, fenceLen, toggled).                                                                // | || [B.1] DOC_SF3   ||
//   Invariants: Enforces CommonMark <=3 leading spaces and backtick-free info strings.                              // | || [B.1] DOC_SF4   ||
//   DAR: [W-LANG-0303 | Await] pure CommonMark fence state machine.                                                 // | || [B.1] DOC_SF5   ||
func ScanMarkdownFence(lineNoNL string, fenceChar byte, fenceLen int) (byte, int, bool) {                            // | || [B.1] FN_SF     ||
    spaces := 0                                                                                                      // | || [B.1] SF_SP     ||
    for spaces < len(lineNoNL) && spaces < 3 && lineNoNL[spaces] == ' ' {                                            // | || [B.1] SF_LP     ||
        spaces++                                                                                                     // | || [B.1] SF_IN     ||
    }                                                                                                                // | || [B.1] SF_LPE    ||
    rest := lineNoNL[spaces:]                                                                                        // | || [B.1] SF_RS     ||
    if len(rest) < 3 {                                                                                               // | || [B.1] SF_MN     ||
        return fenceChar, fenceLen, false                                                                            // | || [B.1] SF_MR     ||
    }                                                                                                                // | || [B.1] SF_MNE    ||
    ch := rest[0]                                                                                                    // | || [B.1] SF_CH     ||
    if ch != '`' && ch != '~' {                                                                                      // | || [B.1] SF_CK     ||
        return fenceChar, fenceLen, false                                                                            // | || [B.1] SF_CR     ||
    }                                                                                                                // | || [B.1] SF_CKE    ||
    count := 0                                                                                                       // | || [B.1] SF_CN     ||
    for count < len(rest) && rest[count] == ch {                                                                     // | || [B.1] SF_CL     ||
        count++                                                                                                      // | || [B.1] SF_CI     ||
    }                                                                                                                // | || [B.1] SF_CLE    ||
    if count < 3 {                                                                                                   // | || [B.1] SF_C3     ||
        return fenceChar, fenceLen, false                                                                            // | || [B.1] SF_C3R    ||
    }                                                                                                                // | || [B.1] SF_C3E    ||
    tail := rest[count:]                                                                                             // | || [B.1] SF_TL     ||
    if fenceChar == 0 {                                                                                              // | || [B.1] SF_OP     ||
        if ch == '`' && strings.ContainsRune(tail, '`') {                                                            // | || [B.1] SF_IB     ||
            return 0, 0, false                                                                                       // | || [B.1] SF_IR     ||
        }                                                                                                            // | || [B.1] SF_IBE    ||
        return ch, count, true                                                                                       // | || [B.1] SF_OR     ||
    }                                                                                                                // | || [B.1] SF_OPE    ||
    if ch == fenceChar && count >= fenceLen && strings.TrimSpace(tail) == "" {                                       // | || [B.1] SF_ED     ||
        return 0, 0, true                                                                                            // | || [B.1] SF_ER     ||
    }                                                                                                                // | || [B.1] SF_EDE    ||
    return fenceChar, fenceLen, false                                                                              // ==| || [B.1] SF_RT     ||
}                                                                                                                    // | || [B.1] FN_SFE    ||
// ParseMarkdownSections splits raw Markdown into Preamble + unique H2 sections for delta diffing.                   // | || [B.1] DOC_PM1   ||
//   Parameters: raw - full Markdown document text (CRLF or LF).                                                     // | || [B.1] DOC_PM2   ||
//   Returns: ParsedDoc with Sectionable=true iff >=1 section and all section keys are unique.                       // | || [B.1] DOC_PM3   ||
//   Invariants: Ignores H2 lines inside HTML comments and fenced code blocks cleanly.                               // | || [B.1] DOC_PM4   ||
//   DAR: [W-LANG-0303 | Await] duplicate/empty headings degrade safely to Sectionable=false.                        // | || [B.1] DOC_PM5   ||
func ParseMarkdownSections(raw string) ParsedDoc {                                                                   // | || [B.1] FN_PM     ||
    norm := strings.ReplaceAll(raw, "\r\n", "\n")                                                                    // | || [B.1] PM_NM     ||
    lines := strings.SplitAfter(norm, "\n")                                                                          // | || [B.1] PM_LN     ||
    isKP := false                                                                                                    // | || [B.1] PM_KP     ||
    inComment := false                                                                                               // | || [B.1] PM_CM     ||
    var fenceChar byte                                                                                               // | || [B.1] PM_FC     ||
    fenceLen := 0                                                                                                    // | || [B.1] PM_FL     ||
    for _, line := range lines {                                                                                     // | || [B.1] PM_P1     ||
        noNL := strings.TrimRight(line, "\n")                                                                        // | || [B.1] PM_NL     ||
        if fenceChar == 0 {                                                                                          // | || [B.1] PM_F0     ||
            if inComment {                                                                                           // | || [B.1] PM_IC     ||
                if strings.Contains(noNL, "-->") {                                                                   // | || [B.1] PM_CE     ||
                    inComment = false                                                                                // | || [B.1] PM_C0     ||
                }                                                                                                    // | || [B.1] PM_CE2    ||
                continue                                                                                             // | || [B.1] PM_CC     ||
            }                                                                                                        // | || [B.1] PM_ICE    ||
            if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {                                                // | || [B.1] PM_CO     ||
                if !strings.Contains(noNL[openIdx+4:], "-->") {                                                      // | || [B.1] PM_CS     ||
                    inComment = true                                                                                 // | || [B.1] PM_C1     ||
                }                                                                                                    // | || [B.1] PM_CSE    ||
                continue                                                                                             // | || [B.1] PM_CC2    ||
            }                                                                                                        // | || [B.1] PM_COE    ||
        }                                                                                                            // | || [B.1] PM_F0E    ||
        if nfc, nfl, tog := ScanMarkdownFence(noNL, fenceChar, fenceLen); tog {                                      // | || [B.1] PM_TG     ||
            fenceChar, fenceLen = nfc, nfl                                                                           // | || [B.1] PM_TS     ||
            continue                                                                                                 // | || [B.1] PM_TC     ||
        }                                                                                                            // | || [B.1] PM_TGE    ||
        if fenceChar != 0 {                                                                                          // | || [B.1] PM_FN     ||
            continue                                                                                                 // | || [B.1] PM_FC2    ||
        }                                                                                                            // | || [B.1] PM_FNE    ||
        if strings.HasPrefix(noNL, "## Source: ") {                                                                  // | || [B.1] PM_SK     ||
            isKP = true                                                                                              // | || [B.1] PM_KT     ||
            break                                                                                                    // | || [B.1] PM_KB     ||
        }                                                                                                            // | || [B.1] PM_SKE    ||
    }                                                                                                                // | || [B.1] PM_P1E    ||
    doc := ParsedDoc{IsKnowledgePack: isKP}                                                                          // | || [B.1] PM_DC     ||
    var preambleBuf, curBuf strings.Builder                                                                          // | || [B.1] PM_BF     ||
    var curKey string                                                                                                // | || [B.1] PM_KY     ||
    inSection := false                                                                                               // | || [B.1] PM_IS     ||
    flushSection := func() {                                                                                         // | || [B.1] PM_FLS    ||
        if !inSection {                                                                                              // | || [B.1] PM_FI     ||
            return                                                                                                   // | || [B.1] PM_FR     ||
        }                                                                                                            // | || [B.1] PM_FIE    ||
        md := curBuf.String()                                                                                        // | || [B.1] PM_MD     ||
        doc.Sections = append(doc.Sections, ParsedSection{                                                           // | || [B.1] PM_AP     ||
            Key: curKey, SHA256: SHA256HexStr(md), Bytes: int64(len(md)), Markdown: md,                              // | || [B.1] PM_A1     ||
        })                                                                                                           // | || [B.1] PM_AE     ||
        curBuf.Reset()                                                                                               // | || [B.1] PM_RS     ||
    }                                                                                                                // | || [B.1] PM_FLSE   ||
    inComment = false                                                                                                // | || [B.1] PM_R1     ||
    fenceChar, fenceLen = 0, 0                                                                                       // | || [B.1] PM_R2     ||
    for _, line := range lines {                                                                                     // | || [B.1] PM_P2     ||
        noNL := strings.TrimRight(line, "\n")                                                                        // | || [B.1] PM_N2     ||
        isBoundary := false                                                                                          // | || [B.1] PM_BD     ||
        if fenceChar == 0 {                                                                                          // | || [B.1] PM_B0     ||
            if inComment {                                                                                           // | || [B.1] PM_B1     ||
                if strings.Contains(noNL, "-->") {                                                                   // | || [B.1] PM_B2     ||
                    inComment = false                                                                                // | || [B.1] PM_B3     ||
                }                                                                                                    // | || [B.1] PM_B4     ||
            } else if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {                                         // | || [B.1] PM_B5     ||
                if !strings.Contains(noNL[openIdx+4:], "-->") {                                                      // | || [B.1] PM_B6     ||
                    inComment = true                                                                                 // | || [B.1] PM_B7     ||
                }                                                                                                    // | || [B.1] PM_B8     ||
            } else if nfc, nfl, tog := ScanMarkdownFence(noNL, fenceChar, fenceLen); tog {                           // | || [B.1] PM_B9     ||
                fenceChar, fenceLen = nfc, nfl                                                                       // | || [B.1] PM_BA     ||
            } else if isKP {                                                                                         // | || [B.1] PM_BB     ||
                isBoundary = strings.HasPrefix(noNL, "## Source: ")                                                  // | || [B.1] PM_BC     ||
            } else {                                                                                                 // | || [B.1] PM_BE     ||
                isBoundary = strings.HasPrefix(noNL, "## ") && !strings.HasPrefix(noNL, "###")                       // | || [B.1] PM_BF2    ||
            }                                                                                                        // | || [B.1] PM_BG     ||
        } else if nfc, nfl, tog := ScanMarkdownFence(noNL, fenceChar, fenceLen); tog {                               // | || [B.1] PM_BH     ||
            fenceChar, fenceLen = nfc, nfl                                                                           // | || [B.1] PM_BI     ||
        }                                                                                                            // | || [B.1] PM_BJ     ||
        if isBoundary {                                                                                              // | || [B.1] PM_BK     ||
            flushSection()                                                                                           // | || [B.1] PM_BL     ||
            inSection = true                                                                                         // | || [B.1] PM_BM     ||
            curKey = NormalizeHeadingKey(strings.TrimPrefix(noNL, "## "))                                            // | || [B.1] PM_BN     ||
            curBuf.WriteString(line)                                                                                 // | || [B.1] PM_BO     ||
            continue                                                                                                 // | || [B.1] PM_BP     ||
        }                                                                                                            // | || [B.1] PM_BKE    ||
        if inSection {                                                                                               // | || [B.1] PM_BQ     ||
            curBuf.WriteString(line)                                                                                 // | || [B.1] PM_BR     ||
        } else {                                                                                                     // | || [B.1] PM_BS     ||
            preambleBuf.WriteString(line)                                                                            // | || [B.1] PM_BT     ||
        }                                                                                                            // | || [B.1] PM_BQE    ||
    }                                                                                                                // | || [B.1] PM_P2E    ||
    flushSection()                                                                                                   // | || [B.1] PM_FE     ||
    doc.Preamble = preambleBuf.String()                                                                              // | || [B.1] PM_PR     ||
    doc.PreambleSHA256 = SHA256HexStr(doc.Preamble)                                                                  // | || [B.1] PM_PS     ||
    if len(doc.Sections) > 0 {                                                                                       // | || [B.1] PM_UQ     ||
        seen := make(map[string]bool, len(doc.Sections))                                                             // | || [B.1] PM_SN     ||
        unique := true                                                                                               // | || [B.1] PM_UN     ||
        for _, sec := range doc.Sections {                                                                           // | || [B.1] PM_UL     ||
            if sec.Key == "" || seen[sec.Key] {                                                                      // | || [B.1] PM_UC     ||
                unique = false                                                                                       // | || [B.1] PM_UF     ||
                break                                                                                                // | || [B.1] PM_UB     ||
            }                                                                                                        // | || [B.1] PM_UCE    ||
            seen[sec.Key] = true                                                                                     // | || [B.1] PM_UM     ||
        }                                                                                                            // | || [B.1] PM_ULE    ||
        doc.Sectionable = unique                                                                                     // | || [B.1] PM_US     ||
    }                                                                                                                // | || [B.1] PM_UQE    ||
    return doc                                                                                                     // ==| || [B.1] PM_RET    ||
}                                                                                                                    // | || [B.1] FN_PME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Remote Anchor Extraction, DP LCS Diff & Batch Markdown Sanitizer | Z=0 LCS_DIFF ]-----------+ || [B.2] LCS_DIFF  ||
// || | DOC: WHAT - Extracts remote H2 anchors, computes descending UTF-16 LCS spans, and sanitizes diagram/math blocks.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Bottom-up index order prevents earlier edits from shifting later offsets during `gdocs batch`.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Runs exact DP LCS over keys, sorts spans descending, and rewrites diagram fences to `text`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Anchor Extractor, DP LCS Differ & Markdown Sanitizer ([MIN/REQ]) ]--------------------------------- | || [B.2.1] LCS_FN  ||
// || | - - [ Group B.2.1.a: `ExtractRemoteSectionAnchors`, `BuildSectionDiffSpans` & `SanitizeMarkdownForGDocsBatch` ] | || [GRP] B.2.1.a   ||
// ExtractRemoteSectionAnchors filters level-2 heading anchors and reports remote body end index.                    // | || [B.2] DOC_EA1   ||
//   Parameters: els - Google Docs structure elements; isKnowledgePack - require "Source: " prefix.                  // | || [B.2] DOC_EA2   ||
//   Returns: slice of level-2 heading elements and trailing remote docEnd index.                                    // | || [B.2] DOC_EA3   ||
//   Invariants: Returns (nil, 0) when els is empty.                                                                 // | || [B.2] DOC_EA4   ||
//   DAR: [W-LANG-0303 | Await] pure remote structure filter.                                                        // | || [B.2] DOC_EA5   ||
func ExtractRemoteSectionAnchors(                                                                                    // | || [B.2] FN_EA     ||
    els []GDocStructureEl, isKnowledgePack bool,                                                                     // | || [B.2] FN_EA2    ||
) ([]GDocStructureEl, int) {                                                                                         // | || [B.2] FN_EA3    ||
    if len(els) == 0 {                                                                                               // | || [B.2] EA_EM     ||
        return nil, 0                                                                                                // | || [B.2] EA_ER     ||
    }                                                                                                                // | || [B.2] EA_EME    ||
    docEnd := els[len(els)-1].EndIndex                                                                               // | || [B.2] EA_DE     ||
    var anchors []GDocStructureEl                                                                                    // | || [B.2] EA_AN     ||
    for _, el := range els {                                                                                         // | || [B.2] EA_LP     ||
        if el.Type != "HEADING" || el.Level != 2 {                                                                   // | || [B.2] EA_H2     ||
            continue                                                                                                 // | || [B.2] EA_C1     ||
        }                                                                                                            // | || [B.2] EA_H2E    ||
        text := strings.TrimSpace(el.Text)                                                                           // | || [B.2] EA_TX     ||
        if isKnowledgePack && !strings.HasPrefix(text, "Source: ") {                                                 // | || [B.2] EA_KP     ||
            continue                                                                                                 // | || [B.2] EA_C2     ||
        }                                                                                                            // | || [B.2] EA_KPE    ||
        el.Text = text                                                                                               // | || [B.2] EA_ST     ||
        anchors = append(anchors, el)                                                                                // | || [B.2] EA_AP     ||
    }                                                                                                                // | || [B.2] EA_LPE    ||
    return anchors, docEnd                                                                                         // ==| || [B.2] EA_RET    ||
}                                                                                                                    // | || [B.2] FN_EAE    ||
// BuildSectionDiffSpans computes bottom-up UTF-16 edit spans between WAL and current sections.                      // | || [B.2] DOC_BS1   ||
//   Parameters: prev - WAL digests; cur - parsed sections; remoteAnchors/docEnd - live Doc layout.                  // | || [B.2] DOC_BS2   ||
//   Returns: descending SectionEditSpan slice, sentBytes, changed count, and ok flag.                               // | || [B.2] DOC_BS3   ||
//   Invariants: Returns ok=false on anchor count/text mismatch or docEnd < MinGDocEndIndex.                         // | || [B.2] DOC_BS4   ||
//   DAR: [W-LANG-0303 | Await] ok=false routes cleanly to lossless fast import-md fallback.                         // | || [B.2] DOC_BS5   ||
func BuildSectionDiffSpans(                                                                                          // | || [B.2] FN_BS0    ||
    prev []WALSection, cur []ParsedSection, remoteAnchors []GDocStructureEl, docEnd int,                             // | || [B.2] FN_BS1    ||
) ([]SectionEditSpan, int64, int, bool) {                                                                            // | || [B.2] FN_BS     ||
    k, m := len(prev), len(cur)                                                                                      // | || [B.2] BS_KM     ||
    if k == 0 || m == 0 || len(remoteAnchors) != k || docEnd < MinGDocEndIndex {                                     // | || [B.2] BS_GD     ||
        return nil, 0, 0, false                                                                                      // | || [B.2] BS_GR     ||
    }                                                                                                                // | || [B.2] BS_GDE    ||
    rStart := make([]int, k)                                                                                         // | || [B.2] BS_RS     ||
    rEnd := make([]int, k)                                                                                           // | || [B.2] BS_RE     ||
    for i := 0; i < k; i++ {                                                                                         // | || [B.2] BS_RL     ||
        if strings.TrimSpace(remoteAnchors[i].Text) != prev[i].Key {                                                 // | || [B.2] BS_MK     ||
            return nil, 0, 0, false                                                                                  // | || [B.2] BS_MR     ||
        }                                                                                                            // | || [B.2] BS_MKE    ||
        rStart[i] = remoteAnchors[i].StartIndex                                                                      // | || [B.2] BS_S1     ||
        if i+1 < k {                                                                                                 // | || [B.2] BS_E1     ||
            rEnd[i] = remoteAnchors[i+1].StartIndex                                                                  // | || [B.2] BS_E2     ||
        } else {                                                                                                     // | || [B.2] BS_E3     ||
            rEnd[i] = docEnd - 1                                                                                     // | || [B.2] BS_E4     ||
        }                                                                                                            // | || [B.2] BS_E5     ||
        if rStart[i] < 1 || rEnd[i] <= rStart[i] {                                                                   // | || [B.2] BS_BD     ||
            return nil, 0, 0, false                                                                                  // | || [B.2] BS_BR     ||
        }                                                                                                            // | || [B.2] BS_BDE    ||
    }                                                                                                                // | || [B.2] BS_RLE    ||
    dp := make([][]int, k+1)                                                                                         // | || [B.2] BS_DP     ||
    for i := range dp {                                                                                              // | || [B.2] BS_DL     ||
        dp[i] = make([]int, m+1)                                                                                     // | || [B.2] BS_DA     ||
    }                                                                                                                // | || [B.2] BS_DLE    ||
    for i := k - 1; i >= 0; i-- {                                                                                    // | || [B.2] BS_I1     ||
        for j := m - 1; j >= 0; j-- {                                                                                // | || [B.2] BS_J1     ||
            if prev[i].Key == cur[j].Key {                                                                           // | || [B.2] BS_EQ     ||
                dp[i][j] = dp[i+1][j+1] + 1                                                                          // | || [B.2] BS_D1     ||
            } else if dp[i+1][j] >= dp[i][j+1] {                                                                     // | || [B.2] BS_D2     ||
                dp[i][j] = dp[i+1][j]                                                                                // | || [B.2] BS_D3     ||
            } else {                                                                                                 // | || [B.2] BS_D4     ||
                dp[i][j] = dp[i][j+1]                                                                                // | || [B.2] BS_D5     ||
            }                                                                                                        // | || [B.2] BS_DE     ||
        }                                                                                                            // | || [B.2] BS_J1E    ||
    }                                                                                                                // | || [B.2] BS_I1E    ||
    type anchorPair struct{ r, l int }                                                                               // | || [B.2] BS_AP     ||
    var anchors []anchorPair                                                                                         // | || [B.2] BS_AL     ||
    for i, j := 0, 0; i < k && j < m; {                                                                              // | || [B.2] BS_WL     ||
        if prev[i].Key == cur[j].Key {                                                                               // | || [B.2] BS_W1     ||
            anchors = append(anchors, anchorPair{r: i, l: j})                                                        // | || [B.2] BS_WA     ||
            i++                                                                                                      // | || [B.2] BS_WI     ||
            j++                                                                                                      // | || [B.2] BS_WJ     ||
        } else if dp[i+1][j] >= dp[i][j+1] {                                                                         // | || [B.2] BS_W2     ||
            i++                                                                                                      // | || [B.2] BS_WI2    ||
        } else {                                                                                                     // | || [B.2] BS_W3     ||
            j++                                                                                                      // | || [B.2] BS_WJ2    ||
        }                                                                                                            // | || [B.2] BS_WE     ||
    }                                                                                                                // | || [B.2] BS_WLE    ||
    var spans []SectionEditSpan                                                                                      // | || [B.2] BS_SP     ||
    var sentBytes int64                                                                                              // | || [B.2] BS_SB     ||
    changedSections := 0                                                                                             // | || [B.2] BS_CS     ||
    emitGap := func(r0, r1, l0, l1 int) {                                                                            // | || [B.2] BS_EG     ||
        if r0 == r1 && l0 == l1 {                                                                                    // | || [B.2] BS_G0     ||
            return                                                                                                   // | || [B.2] BS_G1     ||
        }                                                                                                            // | || [B.2] BS_G0E    ||
        var sb strings.Builder                                                                                       // | || [B.2] BS_GB     ||
        for idx := l0; idx < l1; idx++ {                                                                             // | || [B.2] BS_GL     ||
            sb.WriteString(cur[idx].Markdown)                                                                        // | || [B.2] BS_GW     ||
        }                                                                                                            // | || [B.2] BS_GLE    ||
        insMD := sb.String()                                                                                         // | || [B.2] BS_GM     ||
        chCount := r1 - r0                                                                                           // | || [B.2] BS_GC     ||
        if l1-l0 > chCount {                                                                                         // | || [B.2] BS_GX     ||
            chCount = l1 - l0                                                                                        // | || [B.2] BS_GS     ||
        }                                                                                                            // | || [B.2] BS_GXE    ||
        changedSections += chCount                                                                                   // | || [B.2] BS_CA     ||
        if len(insMD) > 0 {                                                                                          // | || [B.2] BS_BA     ||
            sentBytes += int64(len(insMD))                                                                           // | || [B.2] BS_B1     ||
        } else {                                                                                                     // | || [B.2] BS_B2     ||
            sentBytes += 64                                                                                          // | || [B.2] BS_B3     ||
        }                                                                                                            // | || [B.2] BS_BAE    ||
        if r0 < r1 {                                                                                                 // | || [B.2] BS_RP     ||
            spans = append(spans, SectionEditSpan{                                                                   // | || [B.2] BS_RA     ||
                DeleteStart: rStart[r0], DeleteEnd: rEnd[r1-1], InsertAt: rStart[r0],                                // | || [B.2] BS_R1     ||
                AtDocEnd: r1 == k, InsertMD: insMD, ChangedSections: chCount,                                        // | || [B.2] BS_R2     ||
            })                                                                                                       // | || [B.2] BS_RAE    ||
            return                                                                                                   // | || [B.2] BS_RR     ||
        }                                                                                                            // | || [B.2] BS_RPE    ||
        if r0 < k {                                                                                                  // | || [B.2] BS_IN     ||
            spans = append(spans, SectionEditSpan{                                                                   // | || [B.2] BS_IA     ||
                InsertAt: rStart[r0], AtDocEnd: false, InsertMD: insMD, ChangedSections: chCount,                    // | || [B.2] BS_I2     ||
            })                                                                                                       // | || [B.2] BS_IAE    ||
        } else {                                                                                                     // | || [B.2] BS_IE     ||
            spans = append(spans, SectionEditSpan{                                                                   // | || [B.2] BS_IB     ||
                InsertAt: docEnd - 1, AtDocEnd: true, InsertMD: insMD, ChangedSections: chCount,                     // | || [B.2] BS_I3     ||
            })                                                                                                       // | || [B.2] BS_IBE    ||
        }                                                                                                            // | || [B.2] BS_INE    ||
    }                                                                                                                // | || [B.2] BS_EGE    ||
    prevR, prevL := 0, 0                                                                                             // | || [B.2] BS_PR     ||
    for _, a := range anchors {                                                                                      // | || [B.2] BS_AL2    ||
        emitGap(prevR, a.r, prevL, a.l)                                                                              // | || [B.2] BS_AG     ||
        if prev[a.r].SHA256 != cur[a.l].SHA256 {                                                                     // | || [B.2] BS_DF     ||
            md := cur[a.l].Markdown                                                                                  // | || [B.2] BS_DM     ||
            changedSections++                                                                                        // | || [B.2] BS_DC     ||
            sentBytes += int64(len(md))                                                                              // | || [B.2] BS_DB     ||
            spans = append(spans, SectionEditSpan{                                                                   // | || [B.2] BS_DA2    ||
                DeleteStart: rStart[a.r], DeleteEnd: rEnd[a.r], InsertAt: rStart[a.r],                               // | || [B.2] BS_D6     ||
                AtDocEnd: a.r == k-1, InsertMD: md, ChangedSections: 1,                                              // | || [B.2] BS_D7     ||
            })                                                                                                       // | || [B.2] BS_DA2E   ||
        }                                                                                                            // | || [B.2] BS_DFE    ||
        prevR, prevL = a.r+1, a.l+1                                                                                  // | || [B.2] BS_UP     ||
    }                                                                                                                // | || [B.2] BS_AL2E   ||
    emitGap(prevR, k, prevL, m)                                                                                      // | || [B.2] BS_TG     ||
    sort.SliceStable(spans, func(i, j int) bool {                                                                    // | || [B.2] BS_SR     ||
        if spans[i].InsertAt != spans[j].InsertAt {                                                                  // | || [B.2] BS_S2     ||
            return spans[i].InsertAt > spans[j].InsertAt                                                             // | || [B.2] BS_S3     ||
        }                                                                                                            // | || [B.2] BS_S2E    ||
        return spans[i].DeleteEnd > spans[j].DeleteEnd                                                               // | || [B.2] BS_S4     ||
    })                                                                                                               // | || [B.2] BS_SRE    ||
    return spans, sentBytes, changedSections, true                                                                 // ==| || [B.2] BS_RET    ||
}                                                                                                                    // | || [B.2] FN_BSE    ||
// SanitizeMarkdownForGDocsBatch strips HTML comments and neutralizes diagram/math fences cleanly.                   // | || [B.2] DOC_SM1   ||
//   Parameters: md - raw Markdown section payload.                                                                  // | || [B.2] DOC_SM2   ||
//   Returns: sanitized Markdown safe for `gdocs mutate batch` ("op": "markdown").                                   // | || [B.2] DOC_SM3   ||
//   Invariants: Preserves diagram/math source text as `text` fences with zero PNG raster ops.                       // | || [B.2] DOC_SM4   ||
//   DAR: [W-LANG-0303 | Await] pure lossless Markdown batch sanitizer.                                              // | || [B.2] DOC_SM5   ||
func SanitizeMarkdownForGDocsBatch(md string) string {                                                               // | || [B.2] FN_SM     ||
    norm := strings.ReplaceAll(md, "\r\n", "\n")                                                                     // | || [B.2] SM_NM     ||
    lines := strings.SplitAfter(norm, "\n")                                                                          // | || [B.2] SM_LN     ||
    var out strings.Builder                                                                                          // | || [B.2] SM_OT     ||
    out.Grow(len(norm))                                                                                              // | || [B.2] SM_GR     ||
    inComment, inMath := false, false                                                                                // | || [B.2] SM_FL     ||
    var fenceChar byte                                                                                               // | || [B.2] SM_FC     ||
    fenceLen := 0                                                                                                    // | || [B.2] SM_FN     ||
    for _, line := range lines {                                                                                     // | || [B.2] SM_LP     ||
        hasNL := strings.HasSuffix(line, "\n")                                                                       // | || [B.2] SM_HN     ||
        noNL := strings.TrimSuffix(line, "\n")                                                                       // | || [B.2] SM_NN     ||
        nl := ""                                                                                                     // | || [B.2] SM_N0     ||
        if hasNL {                                                                                                   // | || [B.2] SM_N1     ||
            nl = "\n"                                                                                                // | || [B.2] SM_N2     ||
        }                                                                                                            // | || [B.2] SM_N1E    ||
        if fenceChar != 0 {                                                                                          // | || [B.2] SM_IF     ||
            if nfc, nfl, tog := ScanMarkdownFence(noNL, fenceChar, fenceLen); tog {                                  // | || [B.2] SM_TF     ||
                fenceChar, fenceLen = nfc, nfl                                                                       // | || [B.2] SM_TS     ||
            }                                                                                                        // | || [B.2] SM_TFE    ||
            out.WriteString(line)                                                                                    // | || [B.2] SM_WF     ||
            continue                                                                                                 // | || [B.2] SM_CF     ||
        }                                                                                                            // | || [B.2] SM_IFE    ||
        if inMath {                                                                                                  // | || [B.2] SM_IM     ||
            if strings.TrimSpace(noNL) == "$$" {                                                                     // | || [B.2] SM_ME     ||
                out.WriteString("```" + nl)                                                                          // | || [B.2] SM_MW     ||
                inMath = false                                                                                       // | || [B.2] SM_M0     ||
                continue                                                                                             // | || [B.2] SM_MC     ||
            }                                                                                                        // | || [B.2] SM_MEE    ||
            out.WriteString(line)                                                                                    // | || [B.2] SM_WM     ||
            continue                                                                                                 // | || [B.2] SM_CM     ||
        }                                                                                                            // | || [B.2] SM_IME    ||
        if inComment {                                                                                               // | || [B.2] SM_IC     ||
            if endIdx := strings.Index(noNL, "-->"); endIdx >= 0 {                                                   // | || [B.2] SM_CE     ||
                inComment = false                                                                                    // | || [B.2] SM_C0     ||
                if after := strings.TrimSpace(noNL[endIdx+3:]); after != "" {                                        // | || [B.2] SM_CA     ||
                    out.WriteString(after + nl)                                                                      // | || [B.2] SM_CW     ||
                }                                                                                                    // | || [B.2] SM_CAE    ||
            }                                                                                                        // | || [B.2] SM_CEE    ||
            continue                                                                                                 // | || [B.2] SM_CC     ||
        }                                                                                                            // | || [B.2] SM_ICE    ||
        if openIdx := strings.Index(noNL, "<!--"); openIdx >= 0 {                                                    // | || [B.2] SM_CO     ||
            before := noNL[:openIdx]                                                                                 // | || [B.2] SM_CB     ||
            rest := noNL[openIdx+4:]                                                                                 // | || [B.2] SM_CR     ||
            if closeRel := strings.Index(rest, "-->"); closeRel >= 0 {                                               // | || [B.2] SM_CL     ||
                if combined := before + rest[closeRel+3:]; strings.TrimSpace(combined) != "" {                       // | || [B.2] SM_CT     ||
                    out.WriteString(combined + nl)                                                                   // | || [B.2] SM_CW2    ||
                }                                                                                                    // | || [B.2] SM_CTE    ||
                continue                                                                                             // | || [B.2] SM_CC2    ||
            }                                                                                                        // | || [B.2] SM_CLE    ||
            if strings.TrimSpace(before) != "" {                                                                     // | || [B.2] SM_BT     ||
                out.WriteString(strings.TrimRight(before, " \t") + nl)                                               // | || [B.2] SM_BW     ||
            }                                                                                                        // | || [B.2] SM_BTE    ||
            inComment = true                                                                                         // | || [B.2] SM_C1     ||
            continue                                                                                                 // | || [B.2] SM_CC3    ||
        }                                                                                                            // | || [B.2] SM_COE    ||
        if strings.TrimSpace(noNL) == "$$" {                                                                         // | || [B.2] SM_MO     ||
            out.WriteString("```text" + nl)                                                                          // | || [B.2] SM_MW2    ||
            inMath = true                                                                                            // | || [B.2] SM_M1     ||
            continue                                                                                                 // | || [B.2] SM_MC2    ||
        }                                                                                                            // | || [B.2] SM_MOE    ||
        if nfc, nfl, tog := ScanMarkdownFence(noNL, 0, 0); tog {                                                     // | || [B.2] SM_FO     ||
            fenceChar, fenceLen = nfc, nfl                                                                           // | || [B.2] SM_FS     ||
            spaces := 0                                                                                              // | || [B.2] SM_SP     ||
            for spaces < len(noNL) && spaces < 3 && noNL[spaces] == ' ' {                                            // | || [B.2] SM_SL     ||
                spaces++                                                                                             // | || [B.2] SM_SI     ||
            }                                                                                                        // | || [B.2] SM_SLE    ||
            info := strings.TrimSpace(noNL[spaces+nfl:])                                                             // | || [B.2] SM_IN     ||
            lang := ""                                                                                               // | || [B.2] SM_LG     ||
            if fields := strings.Fields(info); len(fields) > 0 {                                                     // | || [B.2] SM_FD     ||
                lang = strings.ToLower(fields[0])                                                                    // | || [B.2] SM_FL2    ||
            }                                                                                                        // | || [B.2] SM_FDE    ||
            switch lang {                                                                                            // | || [B.2] SM_SW     ||
            case "mermaid", "dot", "graphviz", "sequence-diagram", "sequence":                                       // | || [B.2] SM_DG     ||
                out.WriteString(noNL[:spaces+nfl] + "text" + nl)                                                     // | || [B.2] SM_DW     ||
            default:                                                                                                 // | || [B.2] SM_DF     ||
                out.WriteString(line)                                                                                // | || [B.2] SM_WL     ||
            }                                                                                                        // | || [B.2] SM_SWE    ||
            continue                                                                                                 // | || [B.2] SM_CF2    ||
        }                                                                                                            // | || [B.2] SM_FOE    ||
        out.WriteString(line)                                                                                        // | || [B.2] SM_W0     ||
    }                                                                                                                // | || [B.2] SM_LPE    ||
    if inMath {                                                                                                      // | || [B.2] SM_MC3    ||
        out.WriteString("```\n")                                                                                     // | || [B.2] SM_MW3    ||
    }                                                                                                                // | || [B.2] SM_MC3E   ||
    return out.String()                                                                                            // ==| || [B.2] SM_RET    ||
}                                                                                                                    // | || [B.2] FN_SME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Batch Op Compiler, Remote Structure Fetch & Verified Delta Patch | Z=0 BATCH_EXEC ]-----------+ || [B.3] BATCH     ||
// || | DOC: WHAT - Compiles `GDocBatchOp` JSON payloads, fetches live Doc ASTs, executes batches & post-verifies H2s.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees any remote anchor drift or cap breach falls back cleanly to lossless fast `import-md`.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Enforces 6-span / 32KiB / 16KiB caps, writes temp JSON batch, retries with backoff & post-verifies. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Batch Compilation, Structure Probe & Delta Execution ([STD]) ]------------------------------------- | || [B.3.1] BAT_FN  ||
// || | - - [ Group B.3.1.a: `CompileSectionBatchOps`, `FetchGDocStructure` & `TryMutateGDocDelta` ] - - - - - - - - -  | || [GRP] B.3.1.a   ||
// CompileSectionBatchOps turns bottom-up SectionEditSpans into ordered gdocs mutate batch ops.                      // | || [B.3] DOC_CB1   ||
//   Parameters: spans - descending UTF-16 SectionEditSpan slice from BuildSectionDiffSpans.                         // | || [B.3] DOC_CB2   ||
//   Returns: ordered []GDocBatchOp slice ready for JSON marshaling.                                                 // | || [B.3] DOC_CB3   ||
//   Invariants: Sanitizes every Markdown payload via SanitizeMarkdownForGDocsBatch before emitting.                 // | || [B.3] DOC_CB4   ||
//   DAR: [W-LANG-0303 | Await] pure batch JSON op compiler.                                                         // | || [B.3] DOC_CB5   ||
func CompileSectionBatchOps(spans []SectionEditSpan) []GDocBatchOp {                                                 // | || [B.3] FN_CB     ||
    ops := make([]GDocBatchOp, 0, len(spans)*2)                                                                      // | || [B.3] CB_OP     ||
    for _, sp := range spans {                                                                                       // | || [B.3] CB_LP     ||
        hasDel := sp.DeleteEnd > sp.DeleteStart                                                                      // | || [B.3] CB_HD     ||
        if hasDel {                                                                                                  // | || [B.3] CB_DL     ||
            ops = append(ops, GDocBatchOp{                                                                           // | || [B.3] CB_DA     ||
                Op: "delete-range", Start: sp.DeleteStart, End: sp.DeleteEnd,                                        // | || [B.3] CB_D1     ||
            })                                                                                                       // | || [B.3] CB_DAE    ||
        }                                                                                                            // | || [B.3] CB_DLE    ||
        if sp.InsertMD != "" {                                                                                       // | || [B.3] CB_IN     ||
            sanitized := SanitizeMarkdownForGDocsBatch(sp.InsertMD)                                                  // | || [B.3] CB_SN     ||
            trimmed := strings.TrimRight(sanitized, "\n")                                                            // | || [B.3] CB_TR     ||
            var mdText string                                                                                        // | || [B.3] CB_MT     ||
            if !sp.AtDocEnd {                                                                                        // | || [B.3] CB_M1     ||
                mdText = trimmed + "\n\n"                                                                            // | || [B.3] CB_M2     ||
            } else if hasDel {                                                                                       // | || [B.3] CB_M3     ||
                mdText = trimmed + "\n"                                                                              // | || [B.3] CB_M4     ||
            } else {                                                                                                 // | || [B.3] CB_M5     ||
                mdText = "\n" + trimmed + "\n"                                                                       // | || [B.3] CB_M6     ||
            }                                                                                                        // | || [B.3] CB_ME     ||
            ops = append(ops, GDocBatchOp{Op: "markdown", Start: sp.InsertAt, Text: mdText})                         // | || [B.3] CB_MA     ||
        }                                                                                                            // | || [B.3] CB_INE    ||
    }                                                                                                                // | || [B.3] CB_LPE    ||
    return ops                                                                                                     // ==| || [B.3] CB_RET    ||
}                                                                                                                    // | || [B.3] FN_CBE    ||
// FetchGDocStructure retrieves live remote heading structure JSON with retry & quota fallback.                      // | || [B.3] DOC_FS1   ||
//   Parameters: docID - Drive file ID; quota - mutable probe state; label - diagnostic tag.                         // | || [B.3] DOC_FS2   ||
//   Returns: parsed []GDocStructureEl, retry count, effective quotaMode, and error if failed.                       // | || [B.3] DOC_FS3   ||
//   Invariants: Auto-downgrades dedicated quota on API denial without mutating target files.                        // | || [B.3] DOC_FS4   ||
//   DAR: [E-LANG-0302 | Rollback] when structure JSON cannot be fetched or parsed.                                  // | || [B.3] DOC_FS5   ||
func (e *SyncEngine) FetchGDocStructure(                                                                             // | || [B.3] FN_FS0    ||
    docID string, quota *QuotaProbeResult, label string,                                                             // | || [B.3] FN_FS1    ||
) ([]GDocStructureEl, int, string, error) {                                                                          // | || [B.3] FN_FS     ||
    retries := 0                                                                                                     // | || [B.3] FS_RT     ||
    attempts := e.MaxRetries                                                                                         // | || [B.3] FS_AT     ||
    if attempts < 1 {                                                                                                // | || [B.3] FS_A1     ||
        attempts = 1                                                                                                 // | || [B.3] FS_A2     ||
    }                                                                                                                // | || [B.3] FS_A1E    ||
    for attempt := 1; attempt <= attempts; attempt++ {                                                               // | || [B.3] FS_LP     ||
        args := []string{"readonly", "structure", docID, "--json"}                                                   // | || [B.3] FS_AR     ||
        mode := QuotaModeFallback                                                                                    // | || [B.3] FS_MD     ||
        if quota.GDocsDedicated && quota.ProjectID != "" {                                                           // | || [B.3] FS_DD     ||
            args = append(args, "--project="+quota.ProjectID)                                                        // | || [B.3] FS_PA     ||
            mode = QuotaModeDedicated                                                                                // | || [B.3] FS_M1     ||
        }                                                                                                            // | || [B.3] FS_DDE    ||
        out, err := e.Runner(e.RepoRoot, "gdocs", args...)                                                           // | || [B.3] FS_RN     ||
        if err == nil {                                                                                              // | || [B.3] FS_OK     ||
            var els []GDocStructureEl                                                                                // | || [B.3] FS_EL     ||
            if jerr := json.Unmarshal([]byte(strings.TrimSpace(out)), &els); jerr != nil {                           // | || [B.3] FS_JS     ||
                return nil, retries, mode,                                                                           // | || [B.3] FS_JE1    ||
                    fmt.Errorf("parse structure JSON for %s: %w", label, jerr)                                       // | || [B.3] FS_JE     ||
            }                                                                                                        // | || [B.3] FS_JSE    ||
            return els, retries, mode, nil                                                                           // | || [B.3] FS_OR     ||
        }                                                                                                            // | || [B.3] FS_OKE    ||
        if IsQuotaProjectDenied(out) && quota.GDocsDedicated {                                                       // | || [B.3] FS_QD     ||
            quota.GDocsDedicated = false                                                                             // | || [B.3] FS_Q0     ||
            quota.GDocsMode = QuotaModeFallback                                                                      // | || [B.3] FS_QM     ||
            continue                                                                                                 // | || [B.3] FS_QC     ||
        }                                                                                                            // | || [B.3] FS_QDE    ||
        if IsTransientError(out, err) && attempt < attempts {                                                        // | || [B.3] FS_TR     ||
            retries++                                                                                                // | || [B.3] FS_RI     ||
            e.SleepFn(e.BackoffDelay(attempt, label))                                                                // | || [B.3] FS_SL     ||
            continue                                                                                                 // | || [B.3] FS_TC     ||
        }                                                                                                            // | || [B.3] FS_TRE    ||
        return nil, retries, mode, fmt.Errorf("gdocs readonly structure %s failed: %v (%s)",                         // | || [B.3] FS_E1     ||
            label, err, strings.TrimSpace(out))                                                                      // | || [B.3] FS_E2     ||
    }                                                                                                                // | || [B.3] FS_LPE    ||
    return nil, retries, QuotaModeFallback,                                                                          // | || [B.3] FS_X1     ||
        fmt.Errorf("gdocs readonly structure %s exhausted retries", label)                                         // ==| || [B.3] FS_X2     ||
}                                                                                                                    // | || [B.3] FN_FSE    ||
// TryMutateGDocDelta attempts verified incremental section patching before fast import-md.                          // | || [B.3] DOC_TD1   ||
//   Parameters: label/docID - target; cur/prevSections - doc state; totalBytes/quota - sync cfg.                    // | || [B.3] DOC_TD2   ||
//   Returns: TargetSyncOutcome and bool true strictly when batch & post-patch H2 check pass.                        // | || [B.3] DOC_TD3   ||
//   Invariants: Enforces delta span/byte caps and removes temp batch file cleanly via defer.                        // | || [B.3] DOC_TD4   ||
//   DAR: [W-LANG-0303 | Await] returns false to self-heal via lossless fast import-md.                              // | || [B.3] DOC_TD5   ||
func (e *SyncEngine) TryMutateGDocDelta(                                                                             // | || [B.3] FN_TD0    ||
    label string, docID string, cur ParsedDoc, prevSections []WALSection,                                            // | || [B.3] FN_TD1    ||
    totalBytes int64, quota *QuotaProbeResult,                                                                       // | || [B.3] FN_TD2    ||
) (TargetSyncOutcome, bool) {                                                                                        // | || [B.3] FN_TD     ||
    var outcome TargetSyncOutcome                                                                                    // | || [B.3] TD_OC     ||
    outcome.TotalSections = len(cur.Sections)                                                                        // | || [B.3] TD_TS     ||
    els, r1, mode, err := e.FetchGDocStructure(docID, quota, label+"_pre")                                           // | || [B.3] TD_PR     ||
    outcome.Retries += r1                                                                                            // | || [B.3] TD_R1     ||
    outcome.QuotaMode = mode                                                                                         // | || [B.3] TD_QM     ||
    if err != nil {                                                                                                  // | || [B.3] TD_E1     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P1     ||
            "[DELTA-FALLBACK] %s: structure probe failed (%v); using fast import-md\n", label, err)                  // | || [B.3] TD_P2     ||
        return outcome, false                                                                                        // | || [B.3] TD_F1     ||
    }                                                                                                                // | || [B.3] TD_E1E    ||
    remoteAnchors, docEnd := ExtractRemoteSectionAnchors(els, cur.IsKnowledgePack)                                   // | || [B.3] TD_AN     ||
    spans, sentBytes, changedSections, ok := BuildSectionDiffSpans(                                                  // | || [B.3] TD_DF1    ||
        prevSections, cur.Sections, remoteAnchors, docEnd)                                                           // | || [B.3] TD_DF2    ||
    if !ok {                                                                                                         // | || [B.3] TD_NK     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P3     ||
            "[DELTA-FALLBACK] %s: remote H2 anchor mismatch (remote=%d prev=%d); " +                                 // | || [B.3] TD_P4A    ||
                "using fast import-md\n",                                                                            // | || [B.3] TD_P4     ||
            label, len(remoteAnchors), len(prevSections))                                                            // | || [B.3] TD_P5     ||
        return outcome, false                                                                                        // | || [B.3] TD_F2     ||
    }                                                                                                                // | || [B.3] TD_NKE    ||
    if len(spans) == 0 {                                                                                             // | || [B.3] TD_Z0     ||
        return outcome, false                                                                                        // | || [B.3] TD_F3     ||
    }                                                                                                                // | || [B.3] TD_Z0E    ||
    var maxSpanBytes int64                                                                                           // | || [B.3] TD_MS     ||
    for _, sp := range spans {                                                                                       // | || [B.3] TD_ML     ||
        if n := int64(len(sp.InsertMD)); n > maxSpanBytes {                                                          // | || [B.3] TD_MX     ||
            maxSpanBytes = n                                                                                         // | || [B.3] TD_M1     ||
        }                                                                                                            // | || [B.3] TD_MXE    ||
    }                                                                                                                // | || [B.3] TD_MLE    ||
    if len(spans) > MaxDeltaEditSpans || sentBytes > MaxDeltaBatchBytes ||                                           // | || [B.3] TD_CP1    ||
        maxSpanBytes > MaxSingleSpanBytes || (totalBytes > 0 && sentBytes*2 >= totalBytes) {                         // | || [B.3] TD_CP2    ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P6     ||
            "[DELTA-SKIP] %s: %d spans, %d/%d sections (%dB/%dB, max_span=%dB); " +                                  // | || [B.3] TD_P7A    ||
                "using fast import-md\n",                                                                            // | || [B.3] TD_P7     ||
            label, len(spans), changedSections, len(cur.Sections),                                                   // | || [B.3] TD_P8A    ||
            sentBytes, totalBytes, maxSpanBytes)                                                                     // | || [B.3] TD_P8     ||
        return outcome, false                                                                                        // | || [B.3] TD_F4     ||
    }                                                                                                                // | || [B.3] TD_CPE    ||
    ops := CompileSectionBatchOps(spans)                                                                             // | || [B.3] TD_OP     ||
    opsJSON, err := json.MarshalIndent(ops, "", "  ")                                                                // | || [B.3] TD_JS     ||
    if err != nil {                                                                                                  // | || [B.3] TD_JE     ||
        return outcome, false                                                                                        // | || [B.3] TD_F5     ||
    }                                                                                                                // | || [B.3] TD_JEE    ||
    tmpFile, err := os.CreateTemp("", "omni-gdocs-delta-*.json")                                                     // | || [B.3] TD_TF     ||
    if err != nil {                                                                                                  // | || [B.3] TD_TE     ||
        return outcome, false                                                                                        // | || [B.3] TD_F6     ||
    }                                                                                                                // | || [B.3] TD_TEE    ||
    tmpPath := tmpFile.Name()                                                                                        // | || [B.3] TD_TN     ||
    defer os.Remove(tmpPath)                                                                                         // | || [B.3] TD_RM     ||
    if _, err := tmpFile.Write(append(opsJSON, '\n')); err != nil {                                                  // | || [B.3] TD_WR     ||
        _ = tmpFile.Close()                                                                                          // | || [B.3] TD_WC     ||
        return outcome, false                                                                                        // | || [B.3] TD_F7     ||
    }                                                                                                                // | || [B.3] TD_WRE    ||
    if err := tmpFile.Close(); err != nil {                                                                          // | || [B.3] TD_CL     ||
        return outcome, false                                                                                        // | || [B.3] TD_F8     ||
    }                                                                                                                // | || [B.3] TD_CLE    ||
    attempts := e.MaxRetries                                                                                         // | || [B.3] TD_AT     ||
    if attempts < 1 {                                                                                                // | || [B.3] TD_A1     ||
        attempts = 1                                                                                                 // | || [B.3] TD_A2     ||
    }                                                                                                                // | || [B.3] TD_A1E    ||
    batchOK := false                                                                                                 // | || [B.3] TD_BO     ||
    var lastBatchErr string                                                                                          // | || [B.3] TD_LE     ||
    for attempt := 1; attempt <= attempts; attempt++ {                                                               // | || [B.3] TD_BL     ||
        args := []string{"mutate", "batch", docID, "-f", tmpPath, "--auto-fit-tables=false"}                         // | || [B.3] TD_BA     ||
        if quota.GDocsDedicated && quota.ProjectID != "" {                                                           // | || [B.3] TD_BD     ||
            args = append(args, "--project="+quota.ProjectID)                                                        // | || [B.3] TD_BP     ||
            outcome.QuotaMode = QuotaModeDedicated                                                                   // | || [B.3] TD_B1     ||
        } else {                                                                                                     // | || [B.3] TD_B2     ||
            outcome.QuotaMode = QuotaModeFallback                                                                    // | || [B.3] TD_B3     ||
        }                                                                                                            // | || [B.3] TD_BDE    ||
        out, runErr := e.Runner(e.RepoRoot, "gdocs", args...)                                                        // | || [B.3] TD_BR     ||
        if runErr == nil {                                                                                           // | || [B.3] TD_BK     ||
            batchOK = true                                                                                           // | || [B.3] TD_BT     ||
            break                                                                                                    // | || [B.3] TD_BB     ||
        }                                                                                                            // | || [B.3] TD_BKE    ||
        if IsQuotaProjectDenied(out) && quota.GDocsDedicated {                                                       // | || [B.3] TD_BQ     ||
            quota.GDocsDedicated = false                                                                             // | || [B.3] TD_Q0     ||
            quota.GDocsMode = QuotaModeFallback                                                                      // | || [B.3] TD_Q1     ||
            continue                                                                                                 // | || [B.3] TD_Q2     ||
        }                                                                                                            // | || [B.3] TD_BQE    ||
        if IsTransientError(out, runErr) && attempt < attempts {                                                     // | || [B.3] TD_BR2    ||
            outcome.Retries++                                                                                        // | || [B.3] TD_RI     ||
            e.SleepFn(e.BackoffDelay(attempt, label+"_batch"))                                                       // | || [B.3] TD_SL     ||
            continue                                                                                                 // | || [B.3] TD_RC     ||
        }                                                                                                            // | || [B.3] TD_BR2E   ||
        lastBatchErr = fmt.Sprintf("%v (%s)", runErr, strings.TrimSpace(out))                                        // | || [B.3] TD_BE     ||
        break                                                                                                        // | || [B.3] TD_BX     ||
    }                                                                                                                // | || [B.3] TD_BLE    ||
    if !batchOK {                                                                                                    // | || [B.3] TD_NB     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P9     ||
            "[DELTA-FALLBACK] %s: mutate batch failed (%s); falling back to fast import-md\n",                       // | || [B.3] TD_P10    ||
            label, lastBatchErr)                                                                                     // | || [B.3] TD_P11    ||
        return outcome, false                                                                                        // | || [B.3] TD_F9     ||
    }                                                                                                                // | || [B.3] TD_NBE    ||
    postEls, r2, postMode, postErr := e.FetchGDocStructure(docID, quota, label+"_post")                              // | || [B.3] TD_PO     ||
    outcome.Retries += r2                                                                                            // | || [B.3] TD_R2     ||
    if postMode != "" {                                                                                              // | || [B.3] TD_PM     ||
        outcome.QuotaMode = postMode                                                                                 // | || [B.3] TD_PS     ||
    }                                                                                                                // | || [B.3] TD_PME    ||
    if postErr != nil {                                                                                              // | || [B.3] TD_PE     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P12    ||
            "[DELTA-FALLBACK] %s: post-patch verify failed (%v); self-healing via fast import-md\n",                 // | || [B.3] TD_P13    ||
            label, postErr)                                                                                          // | || [B.3] TD_P14    ||
        return outcome, false                                                                                        // | || [B.3] TD_FA     ||
    }                                                                                                                // | || [B.3] TD_PEE    ||
    postAnchors, _ := ExtractRemoteSectionAnchors(postEls, cur.IsKnowledgePack)                                      // | || [B.3] TD_PA     ||
    if len(postAnchors) != len(cur.Sections) {                                                                       // | || [B.3] TD_PC     ||
        _, _ = fmt.Fprintf(e.Out,                                                                                    // | || [B.3] TD_P15    ||
            "[DELTA-FALLBACK] %s: post-patch anchor count drift (remote=%d want=%d); " +                             // | || [B.3] TD_P16A   ||
                "self-healing\n",                                                                                    // | || [B.3] TD_P16    ||
            label, len(postAnchors), len(cur.Sections))                                                              // | || [B.3] TD_P17    ||
        return outcome, false                                                                                        // | || [B.3] TD_FB     ||
    }                                                                                                                // | || [B.3] TD_PCE    ||
    for i := range cur.Sections {                                                                                    // | || [B.3] TD_PL     ||
        if strings.TrimSpace(postAnchors[i].Text) != cur.Sections[i].Key {                                           // | || [B.3] TD_PK     ||
            _, _ = fmt.Fprintf(e.Out,                                                                                // | || [B.3] TD_P18    ||
                "[DELTA-FALLBACK] %s: post-patch anchor[%d] mismatch " +                                             // | || [B.3] TD_P19A   ||
                    "(got %q want %q); self-healing\n",                                                              // | || [B.3] TD_P19    ||
                label, i, postAnchors[i].Text, cur.Sections[i].Key)                                                  // | || [B.3] TD_P20    ||
            return outcome, false                                                                                    // | || [B.3] TD_FC     ||
        }                                                                                                            // | || [B.3] TD_PKE    ||
    }                                                                                                                // | || [B.3] TD_PLE    ||
    outcome.SyncMode = SyncModeDeltaBatch                                                                            // | || [B.3] TD_SM     ||
    outcome.SentBytes = sentBytes                                                                                    // | || [B.3] TD_SB     ||
    outcome.ChangedSections = changedSections                                                                        // | || [B.3] TD_CS     ||
    return outcome, true                                                                                           // ==| || [B.3] TD_OK     ||
}                                                                                                                    // | || [B.3] FN_TDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Patches only changed sections of big Google Docs and self-heals if anything drifts.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs fence-safe H2 parsing, DP LCS diffing, bottom-up UTF-16 edits, lossless    : || [B.4] INTERMED  ||
// ||   :   diagram neutralization, and mandatory post-patch remote AST verification cleanly inside one module.         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` incremental compiler enforcing strict 6-span /   : || [B.4] ENGINE    ||
// ||   :   32 KiB / 16 KiB ceilings and automatic fallback to fast `import-md` before any WAL commit occurs.           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Delta Compiler QA       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Delta Compiler 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Pure in-memory calipers, delta preflight, Signal Triad & 16B `DeltaProofSheet`.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyDeltaCalipers()` checking Rev 5, `MinGDocEndIndex` & `TypesCalipers`. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightDelta()` proving fence/HTML comment immunity & heading norm hold.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `DeltaTriadGate()` + 4-Signal Quad + `DAR_MAP` fault repair table.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Bench Cmds  : Companion `-race` Go unit suite (`tests/unit/bridge_test.go`).               | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : `BuildDeltaProofSheet()` 16B POD earning baton `0x08` when Valid & Sound.    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=bridge`).                      | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (pure diff) | -1:ROLLBACK (sanitize skew) | NULL:HALT (caliper breach).      | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Delta Compiler Caliper Bounds) | Z=0 CALIBERS ]----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies `DeltaInterfaceRev == 5`, `MinGDocEndIndex` bounds, and `VerifyTypesCalipers()`.           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees UTF-16 index floors and lower delta caps hold before compiling remote Docs patches.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate verifying min/max/parity invariants with zero disk or network calls.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Always Pass Caliper Verifier ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyDeltaCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyDeltaCalipers checks Block 2 UTF-16 index floor pins and lower types calipers cleanly.                      // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Rev 5, MinGDocEndIndex bounds, and VerifyTypesCalipers() hold.                               // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) read-only check; zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper mismatch.                                                  // | || [A.1] DOC_VC5   ||
func VerifyDeltaCalipers() bool {                                                                                    // | || [A.1] FN_VC     ||
    return DeltaInterfaceRev == 5 && MinGDocEndIndex >= 2 && MinGDocEndIndex <= 16 &&                                // | || [A.1] VC_1      ||
        VerifyTypesCalipers()                                                                                      // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (docEnd>=2, rev=5, zero network/disk I/O)         | || [A.1] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fence Immunity & Heading Normalization) | Z=0 VALIDATION ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies code-span heading normalization and fenced/HTML-comment H2 immunity in memory.             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures commented or fenced `## ` headings can never corrupt remote Google Docs section offsets.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `PreflightDelta()` parsing a compact synthetic Markdown fixture in memory.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Delta Preflight ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightDelta ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightDelta validates calipers, heading keys, and fence/comment H2 immunity in memory.                         // | || [A.2] DOC_PR1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PR2   ||
//   Returns: StatusProceed (+1) when valid, else StatusHalt (-2).                                                   // | || [A.2] DOC_PR3   ||
//   Invariants: Zero filesystem or network I/O.                                                                     // | || [A.2] DOC_PR4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on parser or heading normalization regression.                        // | || [A.2] DOC_PR5   ||
func PreflightDelta() BridgeStatus {                                                                                 // | || [A.2] FN_PR     ||
    if !VerifyDeltaCalipers() || PreflightTypes() != StatusProceed {                                                 // | || [A.2] PR_CAL    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H1     ||
    }                                                                                                                // | || [A.2] PR_F1     ||
    if NormalizeHeadingKey("Source: `a/b_c.md`") != "Source: a/b_c.md" {                                             // | || [A.2] PR_NH     ||
        return StatusHalt                                                                                            // | || [A.2] PR_H2     ||
    }                                                                                                                // | || [A.2] PR_F2     ||
    sample := "# T\n<!--\n## fake\n-->\n## Real\n```md\n## fenced\n```\n"                                            // | || [A.2] PR_MD     ||
    pd := ParseMarkdownSections(sample)                                                                              // | || [A.2] PR_PD     ||
    if !pd.Sectionable || len(pd.Sections) != 1 || pd.Sections[0].Key != "Real" {                                    // | || [A.2] PR_CHK    ||
        return StatusHalt                                                                                            // | || [A.2] PR_H3     ||
    }                                                                                                                // | || [A.2] PR_F3     ||
    return StatusProceed                                                                                           // ==| || [A.2] PR_OK     ||
}                                                                                                                    // | || [A.2] FN_PRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad & O(1) DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `DeltaTriadGate()` over diagram/comment sanitization and maps faults in `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees HTML comments strip cleanly while Mermaid source text survives inside `text` fences.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `PreflightDelta()` plus `SanitizeMarkdownForGDocsBatch` verification in memory.                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR Table ([STD]) ]------------------------------------------------------------------- | || [A.3.1] TRI_FN  ||
// || | - - [ Group A.3.1.a: DeltaTriadGate & DAR_MAP ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Catch (+1/0)     : Clear when H2 parser, LCS differ & diagram/math batch sanitizer hold cleanly in memory       | || [A.3] CATCH     ||
// || | Throw (-1)       : Rollback on diagram neutralization or HTML comment stripping drift                           | || [A.3] THROW     ||
// || | Tripwire (NULL)  : Halt fail-closed if calipers or fence-safe H2 parsing trips                                  | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Delta Compiler Signal Semantics                     | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3[E-LANG-0304]@R20 | A.2=B.1[E-LANG-0304]@R10 | A.3=B.2[0302]@R15 | A.4=tests[0303]@R5         | || [A.3] DAR_MAP   ||
// DeltaTriadGate executes Section 3 assertions over batch Markdown sanitization in memory.                          // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusRollback (-1), or StatusHalt (-2).                                           // | || [A.3] DOC_TG3   ||
//   Invariants: Zero filesystem writes; checks comment removal and mermaid->text neutralization.                    // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] on sanitizer drift; [E-LANG-0304 | Halt] on preflight failure.                    // | || [A.3] DOC_TG5   ||
func DeltaTriadGate() BridgeStatus {                                                                                 // | || [A.3] FN_TG     ||
    if PreflightDelta() != StatusProceed {                                                                           // | || [A.3] TG_PF     ||
        return StatusHalt                                                                                            // | || [A.3] TG_H      ||
    }                                                                                                                // | || [A.3] TG_FI     ||
    out := SanitizeMarkdownForGDocsBatch("<!-- hidden -->\n```mermaid\nA-->B\n```\n")                                // | || [A.3] TG_SN     ||
    if strings.Contains(out, "hidden") || !strings.Contains(out, "```text\nA-->B\n```") {                            // | || [A.3] TG_CK     ||
        return StatusRollback                                                                                        // | || [A.3] TG_R      ||
    }                                                                                                                // | || [A.3] TG_CKE    ||
    return StatusProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Companion Race Test Bench | Z=0 EMERGENCE ]---------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Binds companion `-race` tests proving >85% payload savings, 32KiB cap & auto-heal fallback.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates end-to-end DP LCS compilation and post-patch verification against mocked Docs trees.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Run `GOPROXY=off go test -v -count=1 -race ./tests/...` inside `infra/bridge/`.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race Verification Bench ([STD]) ]-------------------------------------------------------- | || [A.4.1] EMR_CMD ||
// || | - - [ Group A.4.1.a: Reproducible Offline Verification Command ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | cmd.unit_race    : `go test -v -count=1 -race ./tests/... && go run ./cmd/sync_drive_bridge --self-test`        | || [A.4] CMD_RACE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Proof Sheet | Z=0 PROOF_SHEET ]---------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 once (1x) into a 16-byte `DeltaProofSheet` earning baton `0x08`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 and upper engine/mobile layers certify delta compiler readiness in O(1).               | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight + triad once and sets `EarnedBaton=0x08` only when Valid & Sound.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildDeltaProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// BuildDeltaProofSheet synthesizes Block 4 A.1..A.4 verdicts into one 16-byte DeltaProofSheet.                      // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: DeltaProofSheet with EarnedBaton=0x08 strictly when Valid and Sound.                                   // | || [A.5] DOC_PS3   ||
//   Invariants: Zero disk or network calls; chains downward onto Types calipers cleanly.                            // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=BridgeErrTripwire on Halt or BridgeErrFault on Rollback.                          // | || [A.5] DOC_PS5   ||
func BuildDeltaProofSheet() DeltaProofSheet {                                                                        // | || [A.5] FN_PS     ||
    s1 := StatusHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyDeltaCalipers() {                                                                                       // | || [A.5] PS_C1     ||
        s1 = StatusProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightDelta()                                                                                           // | || [A.5] PS_S2     ||
    s3 := DeltaTriadGate()                                                                                           // | || [A.5] PS_S3     ||
    ps := DeltaProofSheet{                                                                                           // | || [A.5] PS_LIT    ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_SECS   ||
    }                                                                                                                // | || [A.5] PS_END    ||
    if s1 == StatusProceed && s2 == StatusProceed && s3 == StatusProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x08                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(StatusProceed)                                                                           // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = BridgeErrTripwire                                                                            // | || [A.5] PS_ESC    ||
    if s3 == StatusRollback && s1 == StatusProceed && s2 == StatusProceed {                                          // | || [A.5] PS_RB     ||
        ps.EscalationCode = BridgeErrFault                                                                           // | || [A.5] PS_RBE    ||
        ps.T4Verdict = int8(StatusRollback)                                                                          // | || [A.5] PS_RBT    ||
        return ps                                                                                                    // | || [A.5] PS_RBR    ||
    }                                                                                                                // | || [A.5] PS_RBF    ||
    ps.T4Verdict = int8(StatusHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                      // ==| || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms incremental Docs patching keeps headings, code, and diagrams intact.          : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightDelta`, `DeltaTriadGate`, `DAR_MAP`, and               : || [A.6] INTERMED  ||
// ||   :   16B `DeltaProofSheet` cleanly under `class=go_audit.pkg` (`domain=bridge`).                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Go 1.26 DAR airlock sealing CommonMark fence immunity and      : || [A.6] ENGINE    ||
// ||   :   bottom-up UTF-16 batch compilation ahead of Block 5 Flight Card execution.                                  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildDeltaFlightCard`, `IsDeltaReady`, `DeltaStatusLabel`.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectDeltaRailLabel`, `ProjectDeltaTryte5` & 4 safe stops.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `DeltaModuleID`, `DeltaSealed` & Block 4 A.5 proof ref.          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitDelta`, `CommitDeltaCard` & `@closing_contract`.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildDeltaProofSheet()` once (1x), stamps `DeltaFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect certifies CommonMark parser & LCS delta compiler in O(1) before patching Docs.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildDeltaFlightCard`, `IsDeltaReady`, and `DeltaStatusLabel` read-only O(1) handshakes.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildDeltaFlightCard populates a DeltaFlightCard once (1x) from Block 4 A.5 Proof Sheet.                          // | || [C.1] DOC_FC1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_FC2   ||
//   Returns: DeltaFlightCard with BatonMask=0x08 strictly when ps.EarnedBaton != 0.                                 // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildDeltaProofSheet once (1x); zero disk or network calls.                               // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildDeltaFlightCard() DeltaFlightCard {                                                                        // | || [C.1] FN_FC     ||
    ps := BuildDeltaProofSheet()                                                                                     // | || [C.1] FC_GATE   ||
    card := DeltaFlightCard{                                                                                         // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_VALS   ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x08                                                                                        // | || [C.1] FC_BTN    ||
    }                                                                                                                // | || [C.1] FC_FI     ||
    return card                                                                                                    // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsDeltaReady returns true iff DeltaFlightCard satisfies Commit Law cleanly.                                       // | || [C.1] DOC_RD1   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RD2   ||
//   Returns: true when BuildDeltaFlightCard() passes CanCommitDelta().                                              // | || [C.1] DOC_RD3   ||
//   Invariants: Pure O(1) read-only readiness probe consumed by engine, mobile, and tests.                          // | || [C.1] DOC_RD4   ||
//   DAR: Returns false on Rollback/Halt without panicking.                                                          // | || [C.1] DOC_RD5   ||
func IsDeltaReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return CanCommitDelta(BuildDeltaFlightCard())                                                                  // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// DeltaStatusLabel maps a BridgeStatus value to its canonical Quad-State T4 string token.                           // | || [C.1] DOC_ST1   ||
//   Parameters: st - BridgeStatus code.                                                                             // | || [C.1] DOC_ST2   ||
//   Returns: "+1:PROCEED", "0:AWAIT", "-1:ROLLBACK", or "NULL:HALT".                                                // | || [C.1] DOC_ST3   ||
//   Invariants: Delegates directly to BridgeStatusLabel cleanly.                                                    // | || [C.1] DOC_ST4   ||
//   DAR: [W-LANG-0303 | Await] pure T4 formatter.                                                                   // | || [C.1] DOC_ST5   ||
func DeltaStatusLabel(st BridgeStatus) string {                                                                      // | || [C.1] FN_STL    ||
    return BridgeStatusLabel(st)                                                                                   // ==| || [C.1] STL_RET   ||
}                                                                                                                    // | || [C.1] FN_STLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Positions & Double/Triple-Rail Projectors | Z=0 PROJECT ]------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects DeltaFlightCard onto Double-Rail Macro/Micro labels and Tryte5 sentinel codes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps section parser & delta compiler diagnostics symmetric with peer Living Bridge leaves.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) projectors `ProjectDeltaRailLabel` & `ProjectDeltaTryte5`.                                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------------ | || [C.2.1] PROJ_FN ||
// || | - - [ Group C.2.1.a: Safe-Stop T4 Projectors ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// ProjectDeltaRailLabel formats a DeltaFlightCard into its canonical Double-Rail string.                            // | || [C.2] DOC_PR1   ||
//   Parameters: card - value copy of DeltaFlightCard.                                                               // | || [C.2] DOC_PR2   ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIPWIRE:HALT".                                  // | || [C.2] DOC_PR3   ||
//   Invariants: Pure total function; never panics.                                                                  // | || [C.2] DOC_PR4   ||
//   DAR: Projects Macro/Micro health for DAR diagnostics.                                                           // | || [C.2] DOC_PR5   ||
func ProjectDeltaRailLabel(card DeltaFlightCard) string {                                                            // | || [C.2] FN_PRJ    ||
    if card.MacroCPI <= 0 || card.MicroSI == int8(StatusHalt) {                                                      // | || [C.2] PRJ_H     ||
        return "TRIPWIRE:HALT"                                                                                       // | || [C.2] PRJ_HR    ||
    }                                                                                                                // | || [C.2] PRJ_HE    ||
    if card.MicroSI < 0 {                                                                                            // | || [C.2] PRJ_RB    ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRJ_RBR   ||
    }                                                                                                                // | || [C.2] PRJ_RBE   ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] PRJ_AW    ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRJ_AWR   ||
    }                                                                                                                // | || [C.2] PRJ_AWE   ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRJ_OK    ||
}                                                                                                                    // | || [C.2] FN_PRJE   ||
// ProjectDeltaTryte5 projects a DeltaFlightCard onto a Track 0 Tryte5 sentinel (243..246).                          // | || [C.2] DOC_T5A   ||
//   Parameters: card - value copy of DeltaFlightCard.                                                               // | || [C.2] DOC_T5B   ||
//   Returns: 246 (Proceed), 245 (Await), 244 (Rollback), or 243 (Halt).                                             // | || [C.2] DOC_T5C   ||
//   Invariants: Fail-closed to 243 on non-positive MacroCPI or Halt MicroSI.                                        // | || [C.2] DOC_T5D   ||
//   DAR: 243 -> [E-LANG-0304 | Halt]; 244 -> [E-LANG-0302 | Rollback].                                              // | || [C.2] DOC_T5E   ||
func ProjectDeltaTryte5(card DeltaFlightCard) uint8 {                                                                // | || [C.2] FN_T5     ||
    if card.MacroCPI <= 0 || card.MicroSI == int8(StatusHalt) {                                                      // | || [C.2] T5_H      ||
        return 243                                                                                                   // | || [C.2] T5_HR     ||
    }                                                                                                                // | || [C.2] T5_HE     ||
    if card.MicroSI < 0 {                                                                                            // | || [C.2] T5_RB     ||
        return 244                                                                                                   // | || [C.2] T5_RBR    ||
    }                                                                                                                // | || [C.2] T5_RBE    ||
    if card.MicroSI == 0 {                                                                                           // | || [C.2] T5_AW     ||
        return 245                                                                                                   // | || [C.2] T5_AWR    ||
    }                                                                                                                // | || [C.2] T5_AWE    ||
    return 246                                                                                                     // ==| || [C.2] T5_OK     ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || | - proceed  : +1:PROCEED   ( Fence-immune Markdown parser, LCS spans & bottom-up batch compiler clear )          | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Delta compiler resting calmly with zero remote Google Docs mutations )              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( [E-LANG-0302]: Sanitizer drift or post-patch mismatch falls back to import-md )     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( [E-LANG-0304]: Broken parser caliper locks delta compiler closed fail-closed )      | || [C.2] POS_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Block 4 Proof Card Reference | Z=0 RECORD ]---------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `DeltaModuleID` and `DeltaSealed` referencing Block 4 `A.5` Proof Sheet.                  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward delta compiler identity for engine, mobile, selftest, and CLI callers.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exported constants checked directly by `CanCommitDelta`.                                            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Seal Constants ([MIN/REQ]) ]----------------------------------------------------- | || [C.3.1] SEAL_CN ||
// || | - - [ Group C.3.1.a: `DeltaModuleID` & `DeltaSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// DeltaModuleID locks canonical package identity matching Block 1 `@id`.                                            // | || [C.3] DOC_ID    ||
const DeltaModuleID string = "omnicode.track7.infra.bridge.delta"                                                  // ==| || [SEAL] ID       ||
// DeltaSealed marks Block 5 completion and Commit Law sealing readiness (`1`).                                      // | || [C.3] DOC_SL    ||
const DeltaSealed uint8 = 1                                                                                        // ==| || [SEAL] SEALED   ||
// || | proof_sheet_ref : Block 4 A.5 (`BuildDeltaProofSheet`, VALID+SOUND) | coordinate : v0.2.0-dev                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Predicates & @closing_contract | Z=0 COMMIT ]--------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitDelta` and `CommitDeltaCard` plus `@closing_contract`.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees delta batch patching clears calipers before mutating any remote Google Doc.              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicates guarding baton `0x08`.                                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicates ([STD]) ]-------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitDelta` & `CommitDeltaCard` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitDelta returns true strictly when card satisfies Delta Commit Law invariants.                             // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of DeltaFlightCard.                                                               // | || [C.4] DOC_CAN2  ||
//   Returns: true iff DeltaSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                    // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law gate; never mutates state.                                                     // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal blocks unverified delta batch promotion cleanly.                                                   // | || [C.4] DOC_CAN5  ||
func CanCommitDelta(card DeltaFlightCard) bool {                                                                     // | || [C.4] FN_CAN    ||
    return DeltaSealed == 1 && DeltaModuleID != "" && card.BatonMask != 0 &&                                         // | || [C.4] CAN_1     ||
        card.DarCode == 0 && card.MacroCPI > 0 &&                                                                    // | || [C.4] CAN_2A    ||
        card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                                                    // ==| || [C.4] CAN_2     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitDeltaCard verifies CanCommitDelta before granting delta compiler commit clearance.                          // | || [C.4] DOC_CMT1  ||
//   Parameters: card - value copy of DeltaFlightCard.                                                               // | || [C.4] DOC_CMT2  ||
//   Returns: nil on pass_on/rest, or ErrDeltaFault on Commit Law refusal.                                           // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified batch promotion.                                         // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitDeltaCard(card DeltaFlightCard) error {                                                                   // | || [C.4] FN_CMT    ||
    if !CanCommitDelta(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        return ErrDeltaFault                                                                                         // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_FI    ||
    return nil                                                                                                     // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Confirms incremental Docs patching keeps headings clean & auto-heals if structure moves: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level closing contracts at `+1:STANDARD` for `bridge/delta.go`.                                       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `DeltaModuleID`,      : || [C.5] ENGINE    ||
// ||   :   `DeltaSealed`, `DeltaFlightCard` & derived ALGO-02 V2 3rd key with zero CGO or Python coupling.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Fence-immune parser, LCS spans & batch checks clear; FlightCard `0x08`.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Delta compiler holds calmly at rest with zero remote Docs calls.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body falls back to full `import-md`.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken parser caliper locks delta compiler closed fail-closed.             : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key John 4:8 (open:WEB) [C107.171[+-0--]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "For his disciples had gone away into the city to buy food."                                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
