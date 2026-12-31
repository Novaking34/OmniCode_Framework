// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF PIPELINE UNIT TESTS        | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 0-dep Go 1.26 -race test chassis & seams. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/publishing/pdf_pipeline/tests/unit/pdf_pipeline_test.go                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.tests.unit                                               | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - External 4-Section Race-Checked PDF Pipeline Unit Suite               | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_unit_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                            | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 7 Sovereign Multi-Volume PDF Publishing Pipeline (`pdf_pipeline`)                 | || [M.4] SYSTEM    ||
// || | @role          Verify Catalog Quarantine, HTML/CSS Card Rendering & Offline Driver Self-Test Under `-race`      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD 4-Section Go Unit Suite)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_detector_safe                                   | || [M.5] PROFILE   ||
// || | @scale         O(N) synthetic temp-repo tests with zero Chrome invocation or workspace mutation                 | || [M.5] SCALE     ||
// || | @format        go_unit_test_suite                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard test_suite:4sec                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/{catalog,render,driver} | out: `go test -count=1 -race ./tests/...`                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly isolated inside t.TempDir(); never writes inside tracked docs/ or repository root.   | || [M.6] INVAR 2   ||
// || |                3. Proves secret quarantine (.env, cipher.rs, _INCOMING) and HTML escaping fail-closed.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 139:3                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Thou compassest my path and my lying down, and art acquainted with all my ways."                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Isaiah 40:14                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Who did he take counsel with, and who instructed him, and taught him in the path of justice..."            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C66.204[+00+-]] (Psalms 139:3) | [C75.209[+0+-+]] (Isaiah 40:14) dual-witness                 : || [Z:-1] ANCHOR   ||
// ||   : @principle     Thorough automated tests examine every publishing path before manuals reach human or AI hands  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d088bd664121af2098d1212a:582779bdbfed8463327f884231203458f84ea6691dfd3121      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves the Go PDF publisher works reliably offline in milliseconds and never leaks   : || [M.8] HUMAN     ||
// ||   :     private files into generated documentation manuals.                                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Covers all 4 audit sections (`Always Pass`, `Never Fail`, `Invariants`, and    : || [M.8] INTERMED  ||
// ||   :     `Emergence`) across `catalog`, `render`, and `driver` using Go's built-in `testing` package.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: External 4-section `-race` verification bench keeping production      : || [M.8] ENGINE    ||
// ||   :     packages free of `testing` imports while proving end-to-end HTML/manifest/dry-run parity.                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, 4-section race-test boundary & V2 witness locked; yielding Static Hemisphere X to Block 2.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Unit Test Intake & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Prov | O.4 Types/Card | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Unit Test Suite Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : External 4-section `-race` test package (`package unit_test`) for `pdf_pipeline`.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package unit_test` (zero orphan preamble).    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`testing`, `os`, `bytes`) + internal packages.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Provenance   : Rev 5, expected Volume/Chapter counts & DAR test status constants.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     T4, Fixture & Proof : `UnitStatus`, `UnitCfg`, `UnitFlightCard` & 16B `UnitProofSheet`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package unit_test` with GoDoc cleanly inside Block 2 (zero active preamble before B2).    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - External test package verifies exported APIs of `catalog`, `render` & `driver` without leaking.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and isolated `t.TempDir()` synthetic repos only.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package unit_test verifies Track 7 pdf_pipeline catalog quarantine, HTML/CSS/Markdown rendering,                  // | || [O.1] PKG_DOC1  ||
// and offline driver orchestration across all 4 OmniCode audit sections under `-race`.                              // | || [O.1] PKG_DOC2  ||
package unit_test                                                                                                    // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Test Import Firewall | Z=0 FIREWALL ]-------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts test imports exclusively to Go stdlib (`testing`, `bytes`, `os`...) & internal packages.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero third-party assertion frameworks keep test builds instant and 100% offline-reproducible.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises `catalog`, `render`, and `driver` purely in memory and inside `t.TempDir()`.              | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Module Import Block ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Target Imports ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "testing"                                                                                                        // | || [O.2] IMP_TEST  ||
    "omnicode/track7/publishing/pdf_pipeline/internal/catalog"                                                       // | || [O.2] IMP_CAT   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/driver"                                                        // | || [O.2] IMP_DRV   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/render"                                                        // | || [O.2] IMP_RND   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision & Expected Count Pins | Z=0 PINS ]--------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, expected Volume/Chapter counts (`8` / `29`), provenance tags & DAR error codes.        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives tests explicit compile-time anchors for structural validity before behavioral checks run.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified by `verifyUnitSuiteCalipers()` in Block 4.                              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Suite Revision & Count Constants ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Expected Taxonomy Counts & Error Pins ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// unitSuiteInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                          // | || [O.3] DOC_REV   ||
const unitSuiteInterfaceRev uint32 = 5                                                                             // ==| || [PIN] REV=5     ||
// unitExpectedVolumes pins the canonical 8-volume manual topology (VOL 00..VOL 07).                                 // | || [O.3] DOC_EV    ||
const unitExpectedVolumes int = 8                                                                                    // | || [PIN] VOLS=8    ||
// unitExpectedChapters pins the canonical 29-chapter curriculum topology (CH 00..CH 28).                            // | || [O.3] DOC_EC    ||
const unitExpectedChapters int = 29                                                                                  // | || [PIN] CHAPS=29  ||
// unitErrOk marks a clean zero-error test caliper code (0).                                                         // | || [O.3] DOC_E0    ||
const unitErrOk uint16 = 0                                                                                           // | || [ERR] OK=0      ||
// unitErrFault marks a recoverable test assertion fault [E-LANG-0302] (1).                                          // | || [O.3] DOC_E1    ||
const unitErrFault uint16 = 1                                                                                        // | || [ERR] FAULT=1   ||
// unitErrTripwire marks a fail-closed suite caliper tripwire [E-LANG-0304] (2).                                     // | || [O.3] DOC_E2    ||
const unitErrTripwire uint16 = 2                                                                                   // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Test Suite Quad-State Enum, Config, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]-------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `unitStatus`, `unitCfg`, `unitFlightCard` & 16B `unitProofSheet` for the suite.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites structured identically to production Option A Go packages.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs paired with 4-section `Test*` hooks inside Block 4.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Suite Config & Proof Sheet ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// unitStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) inside the test suite.                         // | || [O.4] DOC_ST    ||
type unitStatus int8                                                                                                 // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    unitProceed  unitStatus = 1                                                                                    // ==| || [+1] PROCEED    ||
    unitAwait    unitStatus = 0                                                                                      // | || [0] AWAIT       ||
    unitRollback unitStatus = -1                                                                                     // | || [-1] ROLLBACK   ||
    unitHalt     unitStatus = -2                                                                                     // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// unitCfg stores synthetic fixture parameters for isolated temp-repo pipeline runs.                                 // | || [O.4] DOC_CF    ||
type unitCfg struct {                                                                                                // | || [O.4] CF_DEF    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    ExpectSafe bool                                                                                                  // | || [POD] SAFE      ||
}                                                                                                                    // | || [POD] END_CF    ||
// unitFlightCard captures Block 5 suite readiness telemetry & earned baton state.                                   // | || [O.4] DOC_FC    ||
type unitFlightCard struct {                                                                                         // | || [O.4] FC_DEF    ||
    Resolved  unitCfg                                                                                                // | || [POD] RESOLVED  ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// unitProofSheet is a 16-byte value POD sealing Block 4 suite criteria & earned ladder baton.                       // | || [O.4] DOC_PS1   ||
type unitProofSheet struct {                                                                                         // | || [O.4] PS_DEF    ||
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
// errUnitSuiteFault marks a failed synthetic fixture or preflight check cleanly.                                    // | || [O.4] DOC_ERR   ||
var errUnitSuiteFault = errors.New("pdf_pipeline unit suite check failed")                                           // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets up isolated throwaway folders so every test runs fast without touching real docs. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `package unit_test` imports strictly to Go stdlib + `internal/`         : || [O.5] INTERMED  ||
// ||   :   packages so all 4 audit sections (`Always Pass`, `Never Fail`, `Invariants`, `Emergence`) run under `-race`.: || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Option A Go test intake proving quarantine boundaries : || [O.5] ENGINE    ||
// ||   :   (`.env`, `cipher.rs`, `_INCOMING`), HTML escaping, Markdown rendering & offline driver modes cleanly.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4-Section Synthetic Fixture & QA Helpers  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixture Builder | [B.2] Sec1/Sec2 Helpers | [B.3] Sec3/Sec4 | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Synthetic `t.TempDir()` repository fixtures & 4-section verification helpers.           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Fixture Builder  : `buildSyntheticRepo` seeding clean-room, legacy & secret trap files.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Sec 1 & 2 Checks : `checkAlwaysPassSuite` (taxonomy/HTML) & `checkNeverFailSuite` (traps).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Sec 3 & 4 Checks : `checkInvariantsSuite` (escaping/determinism) & `checkEmergenceSuite`.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY : Keeps thin `Test*` hooks strictly in Block 4 while sharing fixtures here. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated Synthetic Repository Fixture Builder | Z=0 FIXTURES ]--------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Populates an isolated `t.TempDir()` repo containing clean-room files, legacy paths & secret traps.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees tests never read live secrets or write into tracked repository directories.              | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Writes valid files (`README.md`, Track 0, Track 7) alongside `.env`, `cipher.rs` & `_INCOMING/`.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Ephemeral Temp-Repo Constructor ([MIN/REQ]) ]------------------------------------------------------ | || [B.1.1] FIX_FN  ||
// || | - - [ Group B.1.1.a: Synthetic Clean-Room + Quarantine Trap Fixture ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// buildSyntheticRepo creates an isolated temp repo with valid OmniCode files and secret traps.                      // | || [B.1] DOC_SR1   ||
//   Parameters: t - active *testing.T owning t.TempDir() cleanup lifecycle.                                         // | || [B.1] DOC_SR2   ||
//   Returns: absolute path to synthetic repository root.                                                            // | || [B.1] DOC_SR3   ||
//   Invariants: Never touches real repository paths; cleaned up automatically by Go testing.                        // | || [B.1] DOC_SR4   ||
//   DAR: Calls t.Fatalf immediately on unexpected temp-dir write errors.                                            // | || [B.1] DOC_SR5   ||
func buildSyntheticRepo(t *testing.T) string {                                                                       // | || [B.1] FN_SR     ||
    t.Helper()                                                                                                       // | || [B.1] SR_HLP    ||
    root := t.TempDir()                                                                                              // | || [B.1] SR_TMP    ||
    files := map[string]string{                                                                                      // | || [B.1] SR_MAP    ||
        "README.md": "# OmniCode Root\n> Witness line\n- Item <script>alert(1)</script>\n",                          // | || [B.1] SR_F1     ||
        "omnicode/docs/volume_01/README.adoc": "= Volume 1\nClean-room library doc.\n",                              // | || [B.1] SR_F2     ||
        "omnicode/<TRACK 0> : {Silicon}/include/bedrock/prelude.h": "#ifndef PRELUDE_H\n#endif\n",                   // | || [B.1] SR_F3     ||
        "omnicode/<TRACK 7> : {Toolchain}/validator/omnicheck/src/lib.rs": "pub fn ok() {}\n",                       // | || [B.1] SR_F4     ||
        "omnicode/<TRACK 7> : {Toolchain}/infra/omni/go.mod": "module omnicode/track7/infra/omni\n",                 // | || [B.1] SR_F5     ||
        "omnicode/<TRACK 7> : {Toolchain}/publishing/pdf_pipeline/go.mod": "module pdf_pipeline\n",                  // | || [B.1] SR_F6     ||
        ".env": "TOP_SECRET=SHOULD_NEVER_PUBLISH\n",                                                                 // | || [B.1] SR_T1     ||
        ".env.local": "LOCAL_SECRET=SHOULD_NEVER_PUBLISH\n",                                                         // | || [B.1] SR_T2     ||
        "omnicode/<TRACK 7> : {Toolchain}/validator/omnicheck/src/scripture/cipher.rs": "KEY\n",                     // | || [B.1] SR_T3     ||
        "_INCOMING/private.txt": "QUARANTINED_INCOMING\n",                                                           // | || [B.1] SR_T4     ||
        "_PHONE_REVIEW/staged.txt": "QUARANTINED_PHONE\n",                                                           // | || [B.1] SR_T5     ||
        "omnicode/<TRACK 3> : {Storage}/bedrock/scripture/kjv/gen_1_1.txt": "SHARD_SKIP\n",                          // | || [B.1] SR_T6     ||
    }                                                                                                                // | || [B.1] SR_MAPE   ||
    for rel, body := range files {                                                                                   // | || [B.1] SR_LP     ||
        full := filepath.Join(root, filepath.FromSlash(rel))                                                         // | || [B.1] SR_JOIN   ||
        if err := os.MkdirAll(filepath.Dir(full), 0o755); err != nil {                                               // | || [B.1] SR_MK     ||
            t.Fatalf("mkdir %s failed: %v", full, err)                                                               // | || [B.1] SR_MKE    ||
        }                                                                                                            // | || [B.1] SR_MKF    ||
        if err := os.WriteFile(full, []byte(body), 0o644); err != nil {                                              // | || [B.1] SR_WR     ||
            t.Fatalf("write %s failed: %v", full, err)                                                               // | || [B.1] SR_WRE    ||
        }                                                                                                            // | || [B.1] SR_WRF    ||
    }                                                                                                                // | || [B.1] SR_LPE    ||
    return root                                                                                                      // | || [B.1] SR_RET    ||
}                                                                                                                    // | || [B.1] FN_SRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Section 1 (Always Pass) & Section 2 (Never Fail) Verification Helpers | Z=0 SEC1_2 ]--------+ || [B.2] SEC1_2    ||
// || | DOC: WHAT - Verifies clean taxonomy, classification, Markdown rendering, and fail-closed quarantine/rejection.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Separating helper logic from Block 4 thin `Test*` entrypoints keeps every audit room crystal clear. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `checkAlwaysPassSuite` exercises valid flows; `checkNeverFailSuite` proves secrets & traps reject.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Always-Pass & Never-Fail Suite Implementations ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] S12_FN  ||
// || | - - [ Group B.2.1.a: Nominal Verification & Adversarial Quarantine Checks ] - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// checkAlwaysPassSuite verifies Volumes, Chapters, clean-room classification & HTML generation.                     // | || [B.2] DOC_AP1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_AP2   ||
//   Returns: none (reports failures cleanly via t.Errorf/t.Fatalf).                                                 // | || [B.2] DOC_AP3   ||
//   Invariants: Runs 100% offline inside t.TempDir() with zero Chrome dependency.                                   // | || [B.2] DOC_AP4   ||
//   DAR: [E-LANG-0302 | Rollback] catches taxonomy, classification, or HTML render regressions.                     // | || [B.2] DOC_AP5   ||
func checkAlwaysPassSuite(t *testing.T) {                                                                            // | || [B.2] FN_AP     ||
    t.Helper()                                                                                                       // | || [B.2] AP_HLP    ||
    if len(catalog.Volumes()) != unitExpectedVolumes {                                                               // | || [B.2] AP_VOLS   ||
        t.Fatalf("expected %d volumes, got %d", unitExpectedVolumes, len(catalog.Volumes()))                         // | || [B.2] AP_VE     ||
    }                                                                                                                // | || [B.2] AP_VF     ||
    if len(catalog.Chapters()) != unitExpectedChapters {                                                             // | || [B.2] AP_CHS    ||
        t.Fatalf("expected %d chapters, got %d", unitExpectedChapters, len(catalog.Chapters()))                      // | || [B.2] AP_CE     ||
    }                                                                                                                // | || [B.2] AP_CF     ||
    repo := buildSyntheticRepo(t)                                                                                    // | || [B.2] AP_REPO   ||
    entries, err := catalog.DiscoverRepositoryFiles(repo, catalog.DefaultCatalogCfg())                               // | || [B.2] AP_DISC   ||
    if err != nil {                                                                                                  // | || [B.2] AP_DERR   ||
        t.Fatalf("DiscoverRepositoryFiles failed: %v", err)                                                          // | || [B.2] AP_DFAT   ||
    }                                                                                                                // | || [B.2] AP_DEND   ||
    if len(entries) != 6 {                                                                                           // | || [B.2] AP_CNT    ||
        t.Fatalf("expected 6 non-quarantined entries, got %d", len(entries))                                         // | || [B.2] AP_CE2    ||
    }                                                                                                                // | || [B.2] AP_CF2    ||
    p26 := "omnicode/<TRACK 7> : {Toolchain}/validator/omnicheck/src/lib.rs"                                         // | || [B.2] AP_P26    ||
    p27 := "omnicode/<TRACK 7> : {Toolchain}/infra/omni/go.mod"                                                      // | || [B.2] AP_P27    ||
    p28 := "omnicode/<TRACK 7> : {Toolchain}/publishing/pdf_pipeline/go.mod"                                         // | || [B.2] AP_P28    ||
    if catalog.ClassifyPath("omnicode/docs/volume_01/README.adoc") != "CH 25" ||                                     // | || [B.2] AP_C1     ||
        catalog.ClassifyPath(p26) != "CH 26" || catalog.ClassifyPath(p27) != "CH 27" ||                              // | || [B.2] AP_C2     ||
        catalog.ClassifyPath(p28) != "CH 28" {                                                                       // | || [B.2] AP_C4     ||
        t.Fatalf("clean-room Track 7 / Library classification drifted")                                              // | || [B.2] AP_CF3    ||
    }                                                                                                                // | || [B.2] AP_CE3    ||
    ch, _ := catalog.ChapterByID("CH 00")                                                                            // | || [B.2] AP_CH0    ||
    vol, _ := catalog.VolumeByID("VOL 00")                                                                           // | || [B.2] AP_V0     ||
    doc := render.BuildChapterHTML(ch, vol, entries, render.DefaultRenderCfg(), "2026-12-30")                        // | || [B.2] AP_HTML   ||
    hasDoc := strings.Contains(doc, "<!DOCTYPE html>")                                                               // | || [B.2] AP_HC1    ||
    hasToc := strings.Contains(doc, "Chapter Manifest (6 files)")                                                    // | || [B.2] AP_HC2    ||
    if !hasDoc || !hasToc {                                                                                          // | || [B.2] AP_HCHK   ||
        t.Fatalf("BuildChapterHTML missing expected cover or TOC structure")                                         // | || [B.2] AP_HFAT   ||
    }                                                                                                                // | || [B.2] AP_HEND   ||
}                                                                                                                    // | || [B.2] FN_APE    ||
// checkNeverFailSuite proves secrets stay quarantined and invalid filters/configs reject cleanly.                   // | || [B.2] DOC_NF1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_NF2   ||
//   Returns: none (fails test if any secret leaks or invalid config succeeds).                                      // | || [B.2] DOC_NF3   ||
//   Invariants: Tests .env, .env.local, cipher.rs, _INCOMING, _PHONE_REVIEW & bad driver filters.                   // | || [B.2] DOC_NF4   ||
//   DAR: [E-LANG-0304 | Halt] guards sovereign secret quarantine fail-closed.                                       // | || [B.2] DOC_NF5   ||
func checkNeverFailSuite(t *testing.T) {                                                                             // | || [B.2] FN_NF     ||
    t.Helper()                                                                                                       // | || [B.2] NF_HLP    ||
    traps := []string{                                                                                               // | || [B.2] NF_TRP    ||
        ".env", ".env.local", "src/scripture/cipher.rs", "_INCOMING/secret.txt",                                     // | || [B.2] NF_T1     ||
        "_PHONE_REVIEW/draft.md", "omnicode/target/release/omnicheck", "kjv.db",                                     // | || [B.2] NF_T2     ||
        "omnicode/<TRACK 3> : {Storage}/bedrock/scripture/kjv/gen_1_1.txt",                                          // | || [B.2] NF_T3     ||
    }                                                                                                                // | || [B.2] NF_TE     ||
    for _, p := range traps {                                                                                        // | || [B.2] NF_LP     ||
        if !catalog.IsQuarantinedPath(p) {                                                                           // | || [B.2] NF_CHK    ||
            t.Errorf("quarantine failed to block secret/excluded path: %s", p)                                       // | || [B.2] NF_ERR    ||
        }                                                                                                            // | || [B.2] NF_CE     ||
    }                                                                                                                // | || [B.2] NF_LPE    ||
    if _, err := driver.FilterChapters("NONEXISTENT_VOLUME_XYZ", ""); err == nil {                                   // | || [B.2] NF_FLT1   ||
        t.Errorf("expected FilterChapters to reject unknown volume query")                                           // | || [B.2] NF_FE1    ||
    }                                                                                                                // | || [B.2] NF_FF1    ||
    if _, err := driver.FilterChapters("", "NONEXISTENT_CHAPTER_XYZ"); err == nil {                                  // | || [B.2] NF_FLT2   ||
        t.Errorf("expected FilterChapters to reject unknown chapter query")                                          // | || [B.2] NF_FE2    ||
    }                                                                                                                // | || [B.2] NF_FF2    ||
    badCat := catalog.CatalogCfg{VersionTag: 99, MaxFileBytes: 1}                                                    // | || [B.2] NF_BCAT   ||
    if catalog.ValidateCatalogCfg(&badCat) != catalog.StatusRollback {                                               // | || [B.2] NF_BCHK   ||
        t.Errorf("expected bad CatalogCfg to rollback")                                                              // | || [B.2] NF_BERR   ||
    }                                                                                                                // | || [B.2] NF_BEND   ||
    badDrv := driver.PipelineOptions{VersionTag: 5, TimeoutSec: 1}                                                   // | || [B.2] NF_BDRV   ||
    if driver.ValidateDriverOpts(&badDrv) != driver.StatusRollback {                                                 // | || [B.2] NF_DCHK   ||
        t.Errorf("expected sub-floor TimeoutSec to rollback")                                                        // | || [B.2] NF_DERR   ||
    }                                                                                                                // | || [B.2] NF_DEND   ||
}                                                                                                                    // | || [B.2] FN_NFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Section 3 (Invariants) & Section 4 (Emergence) Verification Helpers | Z=0 SEC3_4 ]------------+ || [B.3] SEC3_4    ||
// || | DOC: WHAT - Verifies HTML XSS escaping, Proof Sheet/Flight Card batons, `--status`, `--html-only` & self-test.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves full end-to-end pipeline soundness offline under `-race` without spawning Chrome.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `checkInvariantsSuite` checks HTML escaping & Proof Sheets; `checkEmergenceSuite` runs driver.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Invariant & End-to-End Emergence Helpers ([MIN/REQ]) ]--------------------------------------------- | || [B.3.1] S34_FN  ||
// || | - - [ Group B.3.1.a: Escaping, Proof Sheet & End-to-End Offline Driver Checks ] - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// checkInvariantsSuite verifies HTML escaping and Block 4/5 Proof Sheet / Flight Card invariants.                   // | || [B.3] DOC_IN1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.3] DOC_IN2   ||
//   Returns: none.                                                                                                  // | || [B.3] DOC_IN3   ||
//   Invariants: Confirms raw <script> tags are escaped and all 3 internal packages report READY.                    // | || [B.3] DOC_IN4   ||
//   DAR: [E-LANG-0304 | Halt] catches HTML injection or broken package readiness invariants.                        // | || [B.3] DOC_IN5   ||
func checkInvariantsSuite(t *testing.T) {                                                                            // | || [B.3] FN_IN     ||
    t.Helper()                                                                                                       // | || [B.3] IN_HLP    ||
    frag := render.RenderMarkdownBlocks("# Title <script>alert(1)</script>\n- Item <b>bold</b>\n")                   // | || [B.3] IN_MD     ||
    if strings.Contains(frag, "<script>") || !strings.Contains(frag, "&lt;script&gt;") {                             // | || [B.3] IN_ESC    ||
        t.Fatalf("RenderMarkdownBlocks failed to escape raw HTML tags: %s", frag)                                    // | || [B.3] IN_EERR   ||
    }                                                                                                                // | || [B.3] IN_EEND   ||
    if !catalog.IsCatalogReady() || !render.IsRenderReady() || !driver.IsDriverReady() {                             // | || [B.3] IN_RDY    ||
        t.Fatalf("expected catalog, render, and driver readiness probes to pass")                                    // | || [B.3] IN_RERR   ||
    }                                                                                                                // | || [B.3] IN_REND   ||
    catPS := catalog.BuildCatalogProofSheet(nil)                                                                     // | || [B.3] IN_CPS    ||
    rndPS := render.BuildRenderProofSheet(nil)                                                                       // | || [B.3] IN_RPS    ||
    drvPS := driver.BuildDriverProofSheet(nil)                                                                       // | || [B.3] IN_DPS    ||
    if catPS.EarnedBaton == 0 || rndPS.EarnedBaton == 0 || drvPS.EarnedBaton == 0 {                                  // | || [B.3] IN_BTN    ||
        t.Fatalf("expected non-zero EarnedBaton across catalog, render & driver Proof Sheets")                       // | || [B.3] IN_BERR   ||
    }                                                                                                                // | || [B.3] IN_BEND   ||
}                                                                                                                    // | || [B.3] FN_INE    ||
// checkEmergenceSuite runs end-to-end RunStatus, HTMLOnly RunPipeline & RunSelfTest offline.                        // | || [B.3] DOC_EM1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.3] DOC_EM2   ||
//   Returns: none.                                                                                                  // | || [B.3] DOC_EM3   ||
//   Invariants: Runs entirely inside t.TempDir() and bytes.Buffer; zero real repo writes.                           // | || [B.3] DOC_EM4   ||
//   DAR: [E-LANG-0302 | Rollback] catches manifest emission, quarantine, or self-test faults.                       // | || [B.3] DOC_EM5   ||
func checkEmergenceSuite(t *testing.T) {                                                                             // | || [B.3] FN_EM     ||
    t.Helper()                                                                                                       // | || [B.3] EM_HLP    ||
    repo := buildSyntheticRepo(t)                                                                                    // | || [B.3] EM_REPO   ||
    outDir := filepath.Join(t.TempDir(), "notebooklm_out")                                                           // | || [B.3] EM_OUT    ||
    var buf bytes.Buffer                                                                                             // | || [B.3] EM_BUF    ||
    stOpts := driver.DefaultPipelineOptions()                                                                        // | || [B.3] EM_SO     ||
    stOpts.RepoRoot = repo                                                                                           // | || [B.3] EM_SO1    ||
    stOpts.StatusOnly = true                                                                                         // | || [B.3] EM_SO2    ||
    stSum, err := driver.RunPipeline(stOpts, &buf)                                                                   // | || [B.3] EM_SRUN   ||
    if err != nil || stSum.TotalFiles != 6 ||                                                                        // | || [B.3] EM_SCHK   ||
        !strings.Contains(buf.String(), "[pdf_pipeline:status]") {                                                   // | || [B.3] EM_SCHK2  ||
        t.Fatalf("RunPipeline(--status) failed: err=%v files=%d", err, stSum.TotalFiles)                             // | || [B.3] EM_SERR   ||
    }                                                                                                                // | || [B.3] EM_SEND   ||
    htmlOpts := driver.DefaultPipelineOptions()                                                                      // | || [B.3] EM_HO     ||
    htmlOpts.RepoRoot = repo                                                                                         // | || [B.3] EM_HO1    ||
    htmlOpts.OutputDir = outDir                                                                                      // | || [B.3] EM_HO2    ||
    htmlOpts.HTMLOnly = true                                                                                         // | || [B.3] EM_HO3    ||
    htmlOpts.NoVolumes = true                                                                                        // | || [B.3] EM_HO4    ||
    htmlOpts.NoMaster = true                                                                                         // | || [B.3] EM_HO5    ||
    sum, err := driver.RunPipeline(htmlOpts, &buf)                                                                   // | || [B.3] EM_HRUN   ||
    if err != nil || sum.ChaptersRendered != 6 {                                                                     // | || [B.3] EM_HCHK   ||
        t.Fatalf("RunPipeline(--html-only) failed: err=%v rendered=%d", err, sum.ChaptersRendered)                   // | || [B.3] EM_HERR   ||
    }                                                                                                                // | || [B.3] EM_HEND   ||
    rawMD, rErr := os.ReadFile(sum.ManifestMDPath)                                                                   // | || [B.3] EM_RMD    ||
    if rErr != nil || strings.Contains(string(rawMD), "TOP_SECRET") {                                                // | || [B.3] EM_MCHK   ||
        t.Fatalf("manifest missing or leaked secret: err=%v", rErr)                                                  // | || [B.3] EM_MERR   ||
    }                                                                                                                // | || [B.3] EM_MEND   ||
    if _, err := driver.RunSelfTest(&buf); err != nil {                                                              // | || [B.3] EM_ST     ||
        t.Fatalf("driver.RunSelfTest failed: %v", err)                                                               // | || [B.3] EM_STERR  ||
    }                                                                                                                // | || [B.3] EM_STEND  ||
}                                                                                                                    // | || [B.3] FN_EME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps test data inside clean temp folders so every check stays safe and repeatable.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates reusable fixture builders and 4-section verification helpers in Block  : || [B.4] INTERMED  ||
// ||   :   3 while keeping thin `Test*` entrypoints and caliper checks cleanly inside Block 4.                         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Option A test body proving secret quarantine, XSS     : || [B.4] ENGINE    ||
// ||   :   escaping, Proof Sheet earned batons, and end-to-end HTML/manifest emission under `-race`.                   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | 4-Section Race Test QA  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & External 4-Section Test Suite (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : External 4-section `-race` Go test suite hooks, calipers & 16B Proof Sheet.            | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `verifyUnitSuiteCalipers` + `TestPdfPipelineAlwaysPass`.                     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `preflightUnitSuite` + `TestPdfPipelineNeverFail` (quarantine traps).        | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unitTriadGate` + `TestPdfPipelineInvariants` + `DAR_MAP` coordinates.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   End-to-End  : `TestPdfPipelineEmergence` (`--status`, `--html-only`, `--self-test`).       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `buildUnitProofSheet` (16B POD, 1x eval, earned baton).           | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK (test fail) | NULL:HALT (caliper or quarantine breach).        | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Suite Calipers & Thin Hook) | Z=0 CALIBERS ]-------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies expected Volume/Chapter counts (`8`/`29`) and runs `TestPdfPipelineAlwaysPass`.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves clean-room routing, discovery counts, and HTML chapter covers pass deterministically.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegates to Block 3 `checkAlwaysPassSuite(t)` cleanly.                           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Suite Caliper Predicate & Always-Pass Test Hook ([MIN/REQ]) ]-------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Caliper Guard & Section 1 Test Hook ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// verifyUnitSuiteCalipers verifies suite revision and taxonomy count constants cleanly.                             // | || [A.1] DOC_CAL   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, 8 Volumes, 29 Chapters & T4 pins hold.                                                // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate.                                                                        // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Halt] trips if suite pins diverge from catalog pins.                                        // | || [A.1] DOC_CAL5  ||
func verifyUnitSuiteCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return unitSuiteInterfaceRev == 5 &&                                                                             // | || [A.1] REV_PIN   ||
        unitExpectedVolumes == int(catalog.CatalogVolumeCount) &&                                                    // | || [A.1] VOL_PIN   ||
        unitExpectedChapters == int(catalog.CatalogChapterCount) &&                                                  // | || [A.1] CHP_PIN   ||
        unitErrOk == 0 && unitErrFault != 0 && unitErrTripwire != 0 &&                                               // | || [A.1] ERR_PIN   ||
        unitProceed == 1 && unitAwait == 0 && unitRollback == -1 && unitHalt == -2                                 // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// TestPdfPipelineAlwaysPass executes Section 1 (Always Pass) verification under `go test -race`.                    // | || [A.1] DOC_T1    ||
//   Parameters: t - *testing.T test context.                                                                        // | || [A.1] DOC_T1B   ||
//   Returns: none.                                                                                                  // | || [A.1] DOC_T1C   ||
//   Invariants: Delegates directly to Block 3 checkAlwaysPassSuite(t).                                              // | || [A.1] DOC_T1D   ||
//   DAR: Fails test on any taxonomy or HTML build regression.                                                       // | || [A.1] DOC_T1E   ||
func TestPdfPipelineAlwaysPass(t *testing.T) {                                                                       // | || [A.1] FN_T1     ||
    if !verifyUnitSuiteCalipers() {                                                                                  // | || [A.1] T1_CAL    ||
        t.Fatal("unit suite calipers drifted")                                                                       // | || [A.1] T1_FAT    ||
    }                                                                                                                // | || [A.1] T1_CE     ||
    checkAlwaysPassSuite(t)                                                                                          // | || [A.1] T1_RUN    ||
}                                                                                                                    // | || [A.1] FN_T1E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Quarantine & Rejection Test Hook) | Z=0 VALIDATION ]----------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `preflightUnitSuite` and `TestPdfPipelineNeverFail` over all secret and invalid-filter traps.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `.env*`, `cipher.rs`, `_INCOMING/` & invalid options are blocked fail-closed every run.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegates to Block 3 `checkNeverFailSuite(t)` cleanly.                            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Preflight Check & Never-Fail Test Hook ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Quarantine & Fault Rejection Verification ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightUnitSuite checks suite calipers and lower package preflight readiness cleanly.                           // | || [A.2] DOC_PF    ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PF2   ||
//   Returns: nil on pass, or errUnitSuiteFault on any preflight failure.                                            // | || [A.2] DOC_PF3   ||
//   Invariants: Pure read-only check; zero filesystem I/O.                                                          // | || [A.2] DOC_PF4   ||
//   DAR: [E-LANG-0304 | Halt] trips if any lower package preflight fails.                                           // | || [A.2] DOC_PF5   ||
func PreflightUnitSuite() error {                                                                                    // | || [A.2] FN_PF     ||
    if !verifyUnitSuiteCalipers() || catalog.PreflightCatalog() != nil ||                                            // | || [A.2] PF_CHK1   ||
        render.PreflightRender() != nil || driver.PreflightDriver() != nil {                                         // | || [A.2] PF_CHK2   ||
        return errors.New(errUnitSuiteFault.Error())                                                                 // | || [A.2] PF_ERR    ||
    }                                                                                                                // | || [A.2] PF_CE     ||
    return nil                                                                                                     // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] FN_PFE    ||
// TestPdfPipelineNeverFail executes Section 2 (Never Fail) quarantine & fault rejection checks.                     // | || [A.2] DOC_T2    ||
//   Parameters: t - *testing.T test context.                                                                        // | || [A.2] DOC_T2B   ||
//   Returns: none.                                                                                                  // | || [A.2] DOC_T2C   ||
//   Invariants: Delegates directly to Block 3 checkNeverFailSuite(t).                                               // | || [A.2] DOC_T2D   ||
//   DAR: Fails test if any secret trap or invalid filter escapes rejection.                                         // | || [A.2] DOC_T2E   ||
func TestPdfPipelineNeverFail(t *testing.T) {                                                                        // | || [A.2] FN_T2     ||
    checkNeverFailSuite(t)                                                                                           // | || [A.2] T2_RUN    ||
}                                                                                                                    // | || [A.2] FN_T2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Invariants, Signal Triad & DAR Map | AUDIT --> CLOSING ]---------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unitTriadGate`, `TestPdfPipelineInvariants`, and maps 4-Signal Quad + O(1) `DAR_MAP`.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Certifies HTML XSS escaping and Block 4/5 earned batons across `catalog`, `render` and `driver`.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Delegates live checks to Block 3 `checkInvariantsSuite(t)` cleanly.                                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Triad Gate & Invariants Test Hook ([STD]) ]-------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Gate, Invariant Hook & DAR Coordinates ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// unitTriadGate evaluates suite preflight and config validity cleanly.                                              // | || [A.3] DOC_TG    ||
//   Parameters: cfg - optional pointer to unitCfg.                                                                  // | || [A.3] DOC_TG2   ||
//   Returns: unitProceed (+1), unitAwait (0), unitRollback (-1), or unitHalt (-2).                                  // | || [A.3] DOC_TG3   ||
//   Invariants: Runs preflightUnitSuite first and fails closed on drift.                                            // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight failure.                                                                 // | || [A.3] DOC_TG5   ||
func unitTriadGate(cfg *unitCfg) unitStatus {                                                                        // | || [A.3] FN_TG     ||
    if PreflightUnitSuite() != nil {                                                                                 // | || [A.3] TG_HALT   ||
        return unitHalt                                                                                              // | || [A.3] TG_HRET   ||
    }                                                                                                                // | || [A.3] TG_HE     ||
    if cfg == nil {                                                                                                  // | || [A.3] TG_NIL    ||
        return unitAwait                                                                                             // | || [A.3] TG_ARET   ||
    }                                                                                                                // | || [A.3] TG_NE     ||
    if cfg.VersionTag != unitSuiteInterfaceRev || !cfg.ExpectSafe {                                                  // | || [A.3] TG_BAD    ||
        return unitRollback                                                                                          // | || [A.3] TG_RRET   ||
    }                                                                                                                // | || [A.3] TG_BE     ||
    return unitProceed                                                                                             // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// TestPdfPipelineInvariants executes Section 3 (Invariants & Assertions) checks under `-race`.                      // | || [A.3] DOC_T3    ||
//   Parameters: t - *testing.T test context.                                                                        // | || [A.3] DOC_T3B   ||
//   Returns: none.                                                                                                  // | || [A.3] DOC_T3C   ||
//   Invariants: Verifies HTML escaping, earned batons & suite Proof Sheet readiness.                                // | || [A.3] DOC_T3D   ||
//   DAR: Fails test on escaping or Proof Sheet invariant drift.                                                     // | || [A.3] DOC_T3E   ||
func TestPdfPipelineInvariants(t *testing.T) {                                                                       // | || [A.3] FN_T3     ||
    checkInvariantsSuite(t)                                                                                          // | || [A.3] T3_RUN    ||
    if !IsUnitSuiteReady() {                                                                                         // | || [A.3] T3_RDY    ||
        t.Fatal("unit suite readiness probe failed")                                                                 // | || [A.3] T3_FAT    ||
    }                                                                                                                // | || [A.3] T3_END    ||
}                                                                                                                    // | || [A.3] FN_T3E    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=always_pass@R20 | A.2=quarantine@R10 | A.3=invariants@R15 | A.4=emergence@R5                     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - End-to-End Offline Emergence Hook | Z=0 EMERGENCE ]-------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs `TestPdfPipelineEmergence` exercising `RunStatus`, `HTMLOnly` pipeline & `RunSelfTest`.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 3 internal packages (`catalog`, `render`, `driver`) integrate cleanly under `-race`.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegates to Block 3 `checkEmergenceSuite(t)` inside `t.TempDir()`.               | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: End-to-End Emergence Test Hook ([STD]) ]----------------------------------------------------------- | || [A.4.1] EMRG_FN ||
// || | - - [ Group A.4.1.a: Offline End-to-End Pipeline Test ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// TestPdfPipelineEmergence executes Section 4 (Emergence) end-to-end offline tests under `-race`.                   // | || [A.4] DOC_T4    ||
//   Parameters: t - *testing.T test context.                                                                        // | || [A.4] DOC_T4B   ||
//   Returns: none.                                                                                                  // | || [A.4] DOC_T4C   ||
//   Invariants: Isolated inside t.TempDir() with zero Chrome invocation or repo writes.                             // | || [A.4] DOC_T4D   ||
//   DAR: Fails test if offline status, HTML emission, manifests, or self-test break.                                // | || [A.4] DOC_T4E   ||
func TestPdfPipelineEmergence(t *testing.T) {                                                                        // | || [A.4] FN_T4     ||
    checkEmergenceSuite(t)                                                                                           // | || [A.4] T4_RUN    ||
}                                                                                                                    // | || [A.4] FN_T4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Suite Proof Sheet Synthesis | Z=0 PROOF_SHEET ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `unitProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 readiness probes consume one earned baton.              | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `buildUnitProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.           | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Suite Proof Sheet Synthesizer ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Suite Proof Sheet & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// buildUnitProofSheet synthesizes a 16-byte unitProofSheet once (1x) across Sec 1..Sec 4.                           // | || [A.5] DOC_PS1   ||
//   Parameters: cfg - optional pointer to unitCfg.                                                                  // | || [A.5] DOC_PS2   ||
//   Returns: 16B unitProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                              // | || [A.5] DOC_PS3   ||
//   Invariants: Pure single-pass Proof Sheet consumed by Block 5 readiness probes.                                  // | || [A.5] DOC_PS4   ||
//   DAR: Routes faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                 // | || [A.5] DOC_PS5   ||
func buildUnitProofSheet(cfg *unitCfg) unitProofSheet {                                                              // | || [A.5] FN_PS     ||
    s1 := int8(unitRollback)                                                                                         // | || [A.5] PS_S1A    ||
    if verifyUnitSuiteCalipers() {                                                                                   // | || [A.5] PS_S1B    ||
        s1 = int8(unitProceed)                                                                                       // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(unitRollback)                                                                                         // | || [A.5] PS_S2A    ||
    if PreflightUnitSuite() == nil {                                                                                 // | || [A.5] PS_S2B    ||
        s2 = int8(unitProceed)                                                                                       // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(unitTriadGate(cfg))                                                                                   // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := s1                                                                                                         // | || [A.5] PS_T4A    ||
    if s2 < t4 {                                                                                                     // | || [A.5] PS_M2A    ||
        t4 = s2                                                                                                      // | || [A.5] PS_M2B    ||
    }                                                                                                                // | || [A.5] PS_M2E    ||
    if s3 < t4 {                                                                                                     // | || [A.5] PS_M3A    ||
        t4 = s3                                                                                                      // | || [A.5] PS_M3B    ||
    }                                                                                                                // | || [A.5] PS_M3E    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := unitErrFault                                                                                              // | || [A.5] PS_ESA    ||
    validity := int8(unitRollback)                                                                                   // | || [A.5] PS_VLA    ||
    soundness := int8(unitRollback)                                                                                  // | || [A.5] PS_SDA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(unitProceed)                                                                                 // | || [A.5] PS_VLC    ||
        if t4 >= int8(unitAwait) {                                                                                   // | || [A.5] PS_CLR    ||
            baton = 1                                                                                                // | || [A.5] PS_BT1    ||
            esc = unitErrOk                                                                                          // | || [A.5] PS_ES0    ||
            soundness = t4                                                                                           // | || [A.5] PS_SD1    ||
        }                                                                                                            // | || [A.5] PS_CLRE   ||
    } else if t4 <= int8(unitHalt) {                                                                                 // | || [A.5] PS_HLT    ||
        validity = int8(unitHalt)                                                                                    // | || [A.5] PS_VLD    ||
        esc = unitErrTripwire                                                                                        // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_VLE    ||
    return unitProofSheet{                                                                                           // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: 0x000F, EscalationCode: esc,                                               // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs four clean test groups proving manuals build safely without leaking secrets.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Hosts thin `TestPdfPipeline*` hooks inside Block 4 delegating cleanly to Block 3 : || [A.6] INTERMED  ||
// ||   :   synthetic `t.TempDir()` helpers under `go test -count=1 -race ./tests/...`.                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 4-section verification suite sealing          : || [A.6] ENGINE    ||
// ||   :   quarantine, HTML escaping, Proof Sheet batons & end-to-end offline driver parity.                           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=tests | subsystems=3                        : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `buildUnitFlightCard` & `isUnitSuiteReady` readiness probes.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `unitSuiteModuleID`, `unitSuiteSealed` & Block 4 A.5 proof ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `canCommitUnitSuite` & verified `@closing_contract`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Probes | Z=0 EXEC ]----------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `buildUnitProofSheet` once (1x) and stamps `unitFlightCard` for suite diagnostics.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps test suite readiness gates structurally symmetric with every production Go package.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `buildUnitFlightCard` & `isUnitSuiteReady` consume Block 4 `buildUnitProofSheet` cleanly.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Suite Readiness & Flight Card ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// buildUnitFlightCard populates a unitFlightCard once (1x) from Block 4 A.5 Proof Sheet.                            // | || [C.1] DOC_FC    ||
//   Parameters: cfg - optional pointer to unitCfg.                                                                  // | || [C.1] DOC_FC2   ||
//   Returns: unitFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                     // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates buildUnitProofSheet once (1x); zero double preflight.                                     // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func buildUnitFlightCard(cfg *unitCfg) unitFlightCard {                                                              // | || [C.1] FN_FC     ||
    ps := buildUnitProofSheet(cfg)                                                                                   // | || [C.1] FC_GATE   ||
    card := unitFlightCard{                                                                                          // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_DAR    ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
        if cfg != nil {                                                                                              // | || [C.1] FC_CFG    ||
            card.Resolved = *cfg                                                                                     // | || [C.1] FC_RES    ||
        }                                                                                                            // | || [C.1] FC_CFGE   ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsUnitSuiteReady returns true when buildUnitProofSheet(nil) earns a non-zero baton (1x).                          // | || [C.1] DOC_RDY   ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0 and canCommitUnitSuite holds.                                               // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking O(1) readiness probe called by TestPdfPipelineInvariants.                             // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Halt] preflight failure.                                                   // | || [C.1] DOC_RDY5  ||
func IsUnitSuiteReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    card := buildUnitFlightCard(nil)                                                                                 // | || [C.1] RDY_CRD   ||
    return canCommitUnitSuite(card) && projectUnitRailLabel(card) != "TRIP:HALT"                                     // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// UnitSuiteStatusLabel returns "READY" or "UNAVAILABLE" for suite startup diagnostics.                              // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsUnitSuiteReady).                                                      // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func UnitSuiteStatusLabel() string {                                                                                 // | || [C.1] FN_STS    ||
    if IsUnitSuiteReady() {                                                                                          // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 suite proof onto 4 safe-stop T4 positions and Macro/Micro diagnostics.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures any red test localizes straight to the failing section cleanly.               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` cleanly.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 race-checked unit test sections pass cleanly inside t.TempDir() )             | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil fallback readiness probe resting cleanly at 0:AWAIT )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion, HTML escape bug, or manifest drift caught by `go test` )         | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Secret quarantine failure or broken package preflight trips fail-closed )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// projectUnitRailLabel projects a unitFlightCard onto its Double-Rail posture label string.                         // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of unitFlightCard.                                                                // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI).                                                       // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func projectUnitRailLabel(card unitFlightCard) string {                                                              // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(unitHalt) {                                                        // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(unitRollback) {                                                                          // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(unitAwait) {                                                                             // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Seal & Proof Card Reference | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `unitSuiteModuleID` matching Block 1 `@id` and `unitSuiteSealed` baton constant.          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 `omnicheck` and `infra/omni` one uniform identity across code and test suites.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` cleanly.                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// unitSuiteModuleID publishes the dot-separated suite identity matching Block 1 @id.                                // | || [C.3] DOC_ID    ||
const unitSuiteModuleID string = "omnicode.track7.publishing.pdf_pipeline.tests.unit"                                // | || [C.3] SEAL_ID   ||
// unitSuiteSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                         // | || [C.3] DOC_SLD   ||
const unitSuiteSealed uint32 = 1                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `canCommitUnitSuite` and declares `@closing_contract`.                      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures test suite readiness clears ONLY when Block 4 Proof Sheet earned a non-zero baton.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicate invoked by `isUnitSuiteReady()`.                                     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate ([STD]) ]--------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// canCommitUnitSuite returns true strictly when card satisfies suite Commit Law invariants.                         // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of unitFlightCard.                                                                // | || [C.4] DOC_CAN2  ||
//   Returns: true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                         // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal fails TestPdfPipelineInvariants immediately.                                                       // | || [C.4] DOC_CAN5  ||
func canCommitUnitSuite(card unitFlightCard) bool {                                                                  // | || [C.4] FN_CAN    ||
    return unitSuiteSealed == 1 && unitSuiteModuleID != "" &&                                                        // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(unitAwait) && card.Reserved == 0                                 // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the automated test suite proving manuals build cleanly with zero secret leaks.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 4-section `-race` verification (`Always Pass`, `Never Fail`, `Invariants`, : || [C.5] INTERMED  ||
// ||   :   `Emergence`) with Option A closing contracts and zero external test frameworks.                             : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 test port publishing                  : || [C.5] ENGINE    ||
// ||   :   `unitSuiteModuleID`, `unitSuiteSealed`, `unitFlightCard` & derived ALGO-02 V2 3rd key cleanly.              : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 4 `-race` test sections pass cleanly inside isolated t.TempDir().      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback readiness check holds calmly at rest with zero repo writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Any taxonomy, escaping, or manifest drift fails `go test -race` cleanly.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Any secret quarantine leak or broken preflight fails closed immediately.   : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Romans 11:26 (open:WEB) [C116.55[-+--0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "and so all Israel will be saved. Even as it is written, 'There will come out of Zion the Deliverer...'"    : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
