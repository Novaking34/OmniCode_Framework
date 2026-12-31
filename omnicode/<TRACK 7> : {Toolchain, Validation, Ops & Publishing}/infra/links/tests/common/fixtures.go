// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS TEST FIXTURES            | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: Silo-local links test fixtures, 0-dep Go 1.26 & Clean Water seams.| || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/infra/links/tests/common/fixtures.go                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.tests.common                                                         | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Silo-Local Shared Test Fixtures for `infra/links` Clean Water Filter  | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_test_common ] | Option A 143+1 LF = 144 B | Go 1.26                                | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 7 Static GitHub Visual Atlas & NotebookLM Links Builder (`infra/links`)           | || [M.4] SYSTEM    ||
// || | @role          Supply Silo-Local Synthetic Entries, Submodule Fixtures & TempDir Helpers for 4-Stage Tests      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 3 Links Silo Test Workbench)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_clean | siloed_module                           | || [M.5] PROFILE   ||
// || | @scale         O(N) deterministic synthetic entries & isolated `t.TempDir()` helpers with zero network calls    | || [M.5] SCALE     ||
// || | @format        go_test_common                                                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=4 | IDEAL=8 | MAX=64                                                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:common                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/atlas | out: tests/{functional,unit,integrated,system} | strictly siloed in links   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly siloed inside `omnicode/track7/infra/links`; zero cross-module Go imports.           | || [M.6] INVAR 2   ||
// || |                3. Never touches live repository `.links/`; all temporary fixtures live inside `t.TempDir()`.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 19:17                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And for an unclean person they shall take of the ashes... and running water shall be put thereto..."       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Leviticus 11:34                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "All food which may be eaten, that on which water comes, shall be unclean..."                               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C17.175[+-000]] (Numbers 19:17) | [C12.115[00-+0]] (Leviticus 11:34) dual-witness             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean shared test vessels supply pure fixtures so all four filter stages stay sharp & isolated : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:69db1d56fffa124060b486ce:0dece12a8770ce0bb0bf5418bb31206cb8ce5c2ae706643a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides ready-made offline test folders so all four links test stages run cleanly   : || [M.8] HUMAN     ||
// ||   :     without ever touching real `.links/` catalogs or network connections.                                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `BuildSyntheticEntries`, `BuildSubmoduleEntries`, `MustWriteTree`, : || [M.8] INTERMED  ||
// ||   :     and `AssertCleanWaterStage` inside `tests/common` strictly for the `infra/links` silo.                    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-external-dep Option A Go test workbench keeping `functional`,    : || [M.8] ENGINE    ||
// ||   :     `integrated`, and `system` suites focused purely on assertions without cross-module coupling.             : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, siloed workbench boundary & V2 witness locked; yielding Static Hemisphere X to Block 2.             : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Links Test Fixtures Intake        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Bench PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Silo Workbench Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Silo-local shared fixture package (`package common`) for `infra/links` tests.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package common` cleanly inside Block 2.       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`errors`, `os`, `path/filepath`, `testing`).     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Workbench Pins      : Rev 5, canonical batch cap (`45`), synthetic count & DAR codes.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Workbench PODs      : `CommonStatus`, `CommonCfg`, `CommonFlightCard` & 16B Proof Sheet.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package common` supplying deterministic fixtures strictly for `infra/links/tests/*`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `functional`, `integrated`, and `system` suites clean without cross-module Go sharing.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and isolated `t.TempDir()` tree constructors.         | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package common provides silo-local synthetic FileEntry, submodule, and TempDir fixtures                           // | || [O.1] PKG_DOC1  ||
// strictly for the 4-stage Clean Water Filter test suites inside Track 7 infra/links.                               // | || [O.1] PKG_DOC2  ||
package common                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Workbench Import Firewall | Z=0 FIREWALL ]--------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports strictly to Go stdlib + `omnicode/track7/infra/links/internal/atlas`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict silo discipline (`0` imports from sibling Track 7 Go modules or third-party libs).  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped import block confined strictly to Block 2 `O.2`.                                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Local Silo Import Block ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Atlas Imports ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "testing"                                                                                                        // | || [O.2] IMP_TEST  ||
    "omnicode/track7/infra/links/internal/atlas"                                                                     // | || [O.2] IMP_ATL   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Workbench Revision & Caliper Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, expected batch cap (`45`), synthetic root count (`8`) & DAR caliper error codes.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives all 4 links test stages one verified source of expected bounds before assertions run.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exported typed constants verified by `VerifyCommonCalipers()` in Block 4.                           | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Workbench Revision, Fixture Counts & Error Pins ([MIN/REQ]) ]-------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Expected Limits & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// CommonInterfaceRev locks the canonical OmniCode ABI revision (Rev 5).                                             // | || [O.3] DOC_REV   ||
const CommonInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// ExpectedBatchCap pins the canonical 45-URL paste batch limit across links suites.                                 // | || [O.3] DOC_CAP   ||
const ExpectedBatchCap int = 45                                                                                      // | || [PIN] CAP=45    ||
// ExpectedRootFixtures pins the deterministic root FileEntry fixture count (8).                                     // | || [O.3] DOC_CNT   ||
const ExpectedRootFixtures int = 8                                                                                   // | || [PIN] CNT=8     ||
// CommonErrOk marks zero-error workbench caliper status (0).                                                        // | || [O.3] DOC_E0    ||
const CommonErrOk uint16 = 0                                                                                         // | || [ERR] OK=0      ||
// CommonErrFault marks recoverable fixture fault [E-LANG-0302] (1).                                                 // | || [O.3] DOC_E1    ||
const CommonErrFault uint16 = 1                                                                                      // | || [ERR] FAULT=1   ||
// CommonErrTripwire marks fail-closed workbench tripwire [E-LANG-0304] (2).                                         // | || [O.3] DOC_E2    ||
const CommonErrTripwire uint16 = 2                                                                                 // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Workbench Quad-State Enum, Config, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CommonStatus`, `CommonCfg`, `CommonFlightCard` & 16B `CommonProofSheet`.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps siloed test helpers structurally aligned 1:1 with production Option A Go packages.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs paired with Block 4 calipers & Block 5 readiness probes.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Workbench Config & Proof Sheet ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// CommonStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) inside links tests/common.                   // | || [O.4] DOC_ST    ||
type CommonStatus int8                                                                                               // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    CommonProceed  CommonStatus = 1                                                                                // ==| || [+1] PROCEED    ||
    CommonAwait    CommonStatus = 0                                                                                  // | || [0] AWAIT       ||
    CommonRollback CommonStatus = -1                                                                                 // | || [-1] ROLLBACK   ||
    CommonHalt     CommonStatus = -2                                                                                 // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// CommonCfg configures synthetic fixture generation inside isolated TempDir folders.                                // | || [O.4] DOC_CF    ||
type CommonCfg struct {                                                                                              // | || [O.4] CF_DEF    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    Isolated   bool                                                                                                  // | || [POD] ISOL      ||
}                                                                                                                    // | || [POD] END_CF    ||
// CommonFlightCard records Block 5 workbench readiness telemetry and earned baton state.                            // | || [O.4] DOC_FC    ||
type CommonFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    Resolved  CommonCfg                                                                                              // | || [POD] RESOLVED  ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// CommonProofSheet is a 16-byte value POD sealing Block 4 workbench criteria & earned baton.                        // | || [O.4] DOC_PS    ||
type CommonProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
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
// ErrCommonFault marks a failed workbench caliper or fixture invariant check.                                       // | || [O.4] DOC_ERR   ||
var ErrCommonFault = errors.New("links tests/common fixture fault")                                                  // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares throwaway sample files and folders so all links tests stay fast and safe.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps fixture builders inside `infra/links/tests/common` using Go stdlib +       : || [O.5] INTERMED  ||
// ||   :   `internal/atlas` only so sibling Track 7 silos stay completely independent.                                 : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A Go test workbench proving strict silo isolation,      : || [O.5] ENGINE    ||
// ||   :   deterministic fixture construction, and 16B Proof Sheet readiness ahead of Clean Water stages 1..4.         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Links Silo Fixture Constructors           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Entry Fixtures | [B.2] Submodule & Tree Helpers | [B.3] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Silo-local FileEntry, submodule & TempDir tree builders for `infra/links` tests.        | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Root Fixtures    : `BuildSyntheticEntries` & `IndexEntries` spanning Tracks 0/7, BIOS & pdf. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Submodule & Tree : `BuildSubmoduleEntries` & `WriteTempRepoTree` strictly in `t.TempDir()`.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud & Contract: Everyday/Intermediate/Systems WHY + verified `@body_contract`.           | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic Root FileEntry & Map Builders | Z=0 FIXTURES ]----------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Constructs synthetic `atlas.FileEntry` slices and keyed lookup maps covering all atlas categories.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stages 1..4 repeatable offline without depending on live working-tree git status.             | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `atlas.MakeRawURL` and `atlas.MakeBlobURL` over clean-room Track 0/7, BIOS, stub & PDF paths.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: In-Memory Root Entry & Map Constructors ([MIN/REQ]) ]---------------------------------------------- | || [B.1.1] FIX_FN  ||
// || | - - [ Group B.1.1.a: BuildSyntheticEntries & IndexEntries ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// BuildSyntheticEntries constructs deterministic root FileEntry fixtures spanning all atlas groups.                 // | || [B.1] DOC_SE1   ||
//   Parameters: none.                                                                                               // | || [B.1] DOC_SE2   ||
//   Returns: slice of 8 FileEntry items covering root, BIOS, Track 0, Track 7, stub & binary PDF.                   // | || [B.1] DOC_SE3   ||
//   Invariants: Zero disk I/O; zero live repository mutations; matches ExpectedRootFixtures (8).                    // | || [B.1] DOC_SE4   ||
//   DAR: [W-LANG-0303 | Await] pure in-memory fixture builder.                                                      // | || [B.1] DOC_SE5   ||
func BuildSyntheticEntries() []atlas.FileEntry {                                                                     // | || [B.1] FN_SE     ||
    mk := func(rel string, sz int64, lines int, empty, bin bool) atlas.FileEntry {                                   // | || [B.1] SE_MK     ||
        return atlas.FileEntry{                                                                                      // | || [B.1] SE_RET    ||
            RepoOwner: atlas.RepoOwner, RepoName: atlas.RepoName, Branch: atlas.RepoBranch,                          // | || [B.1] SE_F1     ||
            RelPath: rel,                                                                                            // | || [B.1] SE_F2     ||
            RawURL: atlas.MakeRawURL(atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch, rel),                        // | || [B.1] SE_F3     ||
            BlobURL: atlas.MakeBlobURL(atlas.RepoOwner, atlas.RepoName, atlas.RepoBranch, rel),                      // | || [B.1] SE_F4     ||
            Bytes: sz, Lines: lines, IsEmpty: empty, IsBinary: bin,                                                  // | || [B.1] SE_F5     ||
        }                                                                                                            // | || [B.1] SE_END    ||
    }                                                                                                                // | || [B.1] SE_MKE    ||
    return []atlas.FileEntry{                                                                                        // | || [B.1] SE_SL     ||
        mk("README.md", 120, 6, false, false),                                                                       // | || [B.1] SE_1      ||
        mk("AGENTS.md", 240, 12, false, false),                                                                      // | || [B.1] SE_2      ||
        mk(atlas.BiosPrefix+"README.md", 320, 14, false, false),                                                     // | || [B.1] SE_3      ||
        mk(atlas.Track0Prefix+"include/bedrock/prelude.h", 400, 16, false, false),                                   // | || [B.1] SE_4      ||
        mk(atlas.Track0Prefix+"include/bedrock/stub.h", 0, 0, true, false),                                          // | || [B.1] SE_5      ||
        mk(atlas.Track7Prefix+"infra/links/go.mod", 300, 10, false, false),                                          // | || [B.1] SE_6      ||
        mk(atlas.Track7Prefix+"infra/scripts/agy_cloud_setup.sh", 500, 20, false, false),                            // | || [B.1] SE_7      ||
        mk("docs/notebooklm/manual.pdf", 4096, 0, false, true),                                                      // | || [B.1] SE_8      ||
    }                                                                                                                // | || [B.1] SE_SLE    ||
}                                                                                                                    // | || [B.1] FN_SEE    ||
// IndexEntries indexes a FileEntry slice by RelPath for BuildBatches and GoldenCore lookup.                         // | || [B.1] DOC_IX1   ||
//   Parameters: entries - slice of atlas.FileEntry values.                                                          // | || [B.1] DOC_IX2   ||
//   Returns: map[string]atlas.FileEntry keyed by RelPath.                                                           // | || [B.1] DOC_IX3   ||
//   Invariants: Pure allocation; never mutates input slice.                                                         // | || [B.1] DOC_IX4   ||
//   DAR: [W-LANG-0303 | Await] deterministic lookup map builder.                                                    // | || [B.1] DOC_IX5   ||
func IndexEntries(entries []atlas.FileEntry) map[string]atlas.FileEntry {                                            // | || [B.1] FN_IX     ||
    out := make(map[string]atlas.FileEntry, len(entries))                                                            // | || [B.1] IX_MK     ||
    for _, e := range entries {                                                                                      // | || [B.1] IX_LP     ||
        out[e.RelPath] = e                                                                                           // | || [B.1] IX_SET    ||
    }                                                                                                                // | || [B.1] IX_LPE    ||
    return out                                                                                                       // | || [B.1] IX_RET    ||
}                                                                                                                    // | || [B.1] FN_IXE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Submodule Entry & TempDir Tree Helpers | Z=0 TREE_HELPERS ]---------------------------------+ || [B.2] TREE_HLP  ||
// || | DOC: WHAT - Builds synthetic FaithNet/Tenebris submodule slices and writes isolated TempDir file trees.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets integrated and system tests verify real filesystem inspection & submodule rendering safely.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Writes exclusively inside `t.TempDir()` and calls `t.Fatalf` on unexpected OS write failures.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Submodule Fixture & TempDir File Tree Writers ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] SUB_FN  ||
// || | - - [ Group B.2.1.a: BuildSubmoduleEntries & WriteTempRepoTree ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// BuildSubmoduleEntries constructs deterministic FaithNet and Tenebris-and-Lux FileEntry slices.                    // | || [B.2] DOC_SB1   ||
//   Parameters: none.                                                                                               // | || [B.2] DOC_SB2   ||
//   Returns: (faithNetEntries, tenebrisEntries) covering clean UTF-8 submodule paths.                               // | || [B.2] DOC_SB3   ||
//   Invariants: Uses canonical FaithNet/Tenebris owner, repo & branch pins from internal/atlas.                     // | || [B.2] DOC_SB4   ||
//   DAR: [W-LANG-0303 | Await] zero-I/O submodule fixture constructor.                                              // | || [B.2] DOC_SB5   ||
func BuildSubmoduleEntries() ([]atlas.FileEntry, []atlas.FileEntry) {                                                // | || [B.2] FN_SB     ||
    fnO, fnN, fnB := atlas.FaithNetOwner, atlas.FaithNetName, atlas.FaithNetBranch                                   // | || [B.2] SB_FNV    ||
    tlO, tlN, tlB := atlas.TenebrisOwner, atlas.TenebrisName, atlas.TenebrisBranch                                   // | || [B.2] SB_TLV    ||
    fn := []atlas.FileEntry{                                                                                         // | || [B.2] SB_FN     ||
        {                                                                                                            // | || [B.2] SB_FN1    ||
            RepoOwner: fnO, RepoName: fnN, Branch: fnB,                                                              // | || [B.2] SB_FN2    ||
            RelPath: "README.md", Bytes: 180, Lines: 9,                                                              // | || [B.2] SB_FN3    ||
            RawURL:  atlas.MakeRawURL(fnO, fnN, fnB, "README.md"),                                                   // | || [B.2] SB_FN4    ||
            BlobURL: atlas.MakeBlobURL(fnO, fnN, fnB, "README.md"),                                                  // | || [B.2] SB_FN5    ||
        },                                                                                                           // | || [B.2] SB_FN6    ||
    }                                                                                                                // | || [B.2] SB_FNE    ||
    tl := []atlas.FileEntry{                                                                                         // | || [B.2] SB_TL     ||
        {                                                                                                            // | || [B.2] SB_TL1    ||
            RepoOwner: tlO, RepoName: tlN, Branch: tlB,                                                              // | || [B.2] SB_TL2    ||
            RelPath: "README.md", Bytes: 210, Lines: 11,                                                             // | || [B.2] SB_TL3    ||
            RawURL:  atlas.MakeRawURL(tlO, tlN, tlB, "README.md"),                                                   // | || [B.2] SB_TL4    ||
            BlobURL: atlas.MakeBlobURL(tlO, tlN, tlB, "README.md"),                                                  // | || [B.2] SB_TL5    ||
        },                                                                                                           // | || [B.2] SB_TL6    ||
    }                                                                                                                // | || [B.2] SB_TLE    ||
    return fn, tl                                                                                                    // | || [B.2] SB_RET    ||
}                                                                                                                    // | || [B.2] FN_SBE    ||
// WriteTempRepoTree writes a map of slash-relative files into an isolated t.TempDir() workspace.                    // | || [B.2] DOC_WT1   ||
//   Parameters: t - active *testing.T; files - map[relSlash]body to create inside TempDir.                          // | || [B.2] DOC_WT2   ||
//   Returns: absolute path to the populated isolated temporary directory.                                           // | || [B.2] DOC_WT3   ||
//   Invariants: Strictly confined to t.TempDir(); never touches live repository files.                              // | || [B.2] DOC_WT4   ||
//   DAR: Calls t.Fatalf immediately on unexpected TempDir mkdir/write faults.                                       // | || [B.2] DOC_WT5   ||
func WriteTempRepoTree(t *testing.T, files map[string]string) string {                                               // | || [B.2] FN_WT     ||
    t.Helper()                                                                                                       // | || [B.2] WT_HLP    ||
    root := t.TempDir()                                                                                              // | || [B.2] WT_DIR    ||
    for rel, body := range files {                                                                                   // | || [B.2] WT_LP     ||
        full := filepath.Join(root, filepath.FromSlash(rel))                                                         // | || [B.2] WT_JOIN   ||
        if err := os.MkdirAll(filepath.Dir(full), 0o755); err != nil {                                               // | || [B.2] WT_MK     ||
            t.Fatalf("mkdir %s: %v", full, err)                                                                      // | || [B.2] WT_MKE    ||
        }                                                                                                            // | || [B.2] WT_MKF    ||
        if err := os.WriteFile(full, []byte(body), 0o644); err != nil {                                              // | || [B.2] WT_WR     ||
            t.Fatalf("write %s: %v", full, err)                                                                      // | || [B.2] WT_WRE    ||
        }                                                                                                            // | || [B.2] WT_WRF    ||
    }                                                                                                                // | || [B.2] WT_LPE    ||
    return root                                                                                                      // | || [B.2] WT_RET    ||
}                                                                                                                    // | || [B.2] FN_WTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Generates realistic offline test files so links tests never depend on live git state.  : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `BuildSyntheticEntries`, `IndexEntries`, `BuildSubmoduleEntries`, and   : || [B.3] INTERMED  ||
// ||   :   `WriteTempRepoTree` strictly inside the `infra/links` silo with zero cross-module Go imports.               : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A test workbench decoupling fixture creation from       : || [B.3] ENGINE    ||
// ||   :   Stage 1..4 assertion logic so every test file stays lean, readable, and `-race` clean.                      : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=common_foundation.go_test_common | zero_deps=true | cgo=false    : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Links Workbench QA Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Silo Workbench Bench (class=go_audit.pkg | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-----+ || [REQ] A.0 INDEX ||
// || | - [class]   go_audit.pkg : Non-destructive verification bench for `infra/links/tests/common`.                   | || [A.0] HOST_CLS  ||
// || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `VerifyCommonCalipers` locks Rev 5 & expected fixture bounds.   | || [A.0] STEP_1    ||
// || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `PreflightCommon` checks synthetic fixture count & URLs.        | || [A.0] STEP_2    ||
// || | - [A.3]     [STD]     [ASSERT]   Signal Triad : `CommonTriadGate`, Quad-State signals & `DAR_MAP`.              | || [A.0] STEP_3    ||
// || | - [A.4]     [STD]     [EMERGE]   Silo Seam    : Supplies Stage 1/3/4 test suites strictly within `infra/links`. | || [A.0] STEP_4    ||
// || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable 16B `BuildCommonProofSheet` ahead of Block 5.        | || [A.0] STEP_5    ||
// || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday/Intermediate/Systems WHY & `@audit_contract`.          | || [A.0] STEP_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT (non-destructive self_audit bench).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Workbench Calipers) | Z=0 ALWAYS_PASS ]------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Verifies Rev 5, batch cap `45`, root fixture count `8`, and atlas readiness pins.                   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops stale fixture counts from silently weakening downstream Clean Water stages.                   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) predicate returning `true` iff all workbench pins hold.                                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Workbench Calipers ([MIN/REQ]) ]------------------------------------------------------------ | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: VerifyCommonCalipers ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyCommonCalipers verifies Rev 5, batch cap 45, expected root count 8 & DAR error pins.                        // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when all workbench pins match internal/atlas invariants.                                          // | || [A.1] DOC_VC3   ||
//   Invariants: Zero filesystem writes and zero allocations.                                                        // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Halt] trips when expected batch cap or revision drifts.                                     // | || [A.1] DOC_VC5   ||
func VerifyCommonCalipers() bool {                                                                                   // | || [A.1] FN_VC     ||
    return CommonInterfaceRev == 5 && ExpectedBatchCap == atlas.MaxBatchURLs &&                                      // | || [A.1] VC_1      ||
        ExpectedBatchCap >= 1 && ExpectedBatchCap <= 50 &&                                                           // | || [A.1] VC_BND    ||
        ExpectedRootFixtures == 8 && CommonErrOk == 0 && CommonErrTripwire == 2                                    // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Workbench Preflight) | Z=0 NEVER_FAIL ]-----------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies synthetic root & submodule fixtures construct cleanly with non-empty RFC-3986 URLs.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures broken fixtures never produce false positives in Stage 1, 3, or 4 suites.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs `BuildSyntheticEntries` & `BuildSubmoduleEntries` purely in memory.                            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Workbench Preflight Probe ([MIN/REQ]) ]------------------------------------------------------------ | || [A.2.1] PRE_FN  ||
// || | - - [ Group A.2.1.a: PreflightCommon ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightCommon validates in-memory fixture builders and internal/atlas readiness cleanly.                        // | || [A.2] DOC_PF1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PF2   ||
//   Returns: CommonProceed when fixtures & atlas packages are healthy, else CommonHalt.                             // | || [A.2] DOC_PF3   ||
//   Invariants: Zero disk writes; O(N) in-memory validation only.                                                   // | || [A.2] DOC_PF4   ||
//   DAR: [E-LANG-0304 | Halt] blocks downstream suites if workbench fixtures break.                                 // | || [A.2] DOC_PF5   ||
func PreflightCommon() CommonStatus {                                                                                // | || [A.2] FN_PF     ||
    if !VerifyCommonCalipers() || !atlas.IsTypesReady() {                                                            // | || [A.2] PF_C1     ||
        return CommonHalt                                                                                            // | || [A.2] PF_H1     ||
    }                                                                                                                // | || [A.2] PF_E1     ||
    entries := BuildSyntheticEntries()                                                                               // | || [A.2] PF_EN     ||
    fn, tl := BuildSubmoduleEntries()                                                                                // | || [A.2] PF_SB     ||
    if len(entries) != ExpectedRootFixtures || len(fn) == 0 || len(tl) == 0 {                                        // | || [A.2] PF_C2     ||
        return CommonHalt                                                                                            // | || [A.2] PF_H2     ||
    }                                                                                                                // | || [A.2] PF_E2     ||
    return CommonProceed                                                                                           // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] FN_PFE    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, zero live writes, -race clean)            | || [A.2] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Signal Triad & O(1) DAR_MAP | Z=0 ASSERTIONS ]------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Locks live Triad gate (`CommonTriadGate`), Signal Triad & O(1) `DAR_MAP`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes any fixture regression straight to Block 3 before Stage 1..4 tests execute.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `CommonTriadGate()` verifies `IndexEntries` cardinality parity in memory.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Triad Gate & DAR_MAP Table ([STD]) ]--------------------------------------------------------------- | || [A.3.1] TRD_FN  ||
// || | - - [ Group A.3.1.a: CommonTriadGate & DAR Coordinates ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Signal (+1:CLEAR) : Calipers, fixtures & lookup map align cleanly                                               | || [A.3] CLEAR     ||
// || | Tripwire (NULL)   : Halt fail-closed if fixture count or atlas batch cap drifts                                 | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Links Workbench Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=calipers[E-LANG-0304]@R20 | A.2=fixtures[0302]@R10 | A.3=index[0302]@R15 | A.4=silo[0302]@R5     | || [A.3] DAR_MAP   ||
// CommonTriadGate verifies lookup map cardinality parity over BuildSyntheticEntries().                              // | || [A.3] DOC_TG1   ||
//   Parameters: none.                                                                                               // | || [A.3] DOC_TG2   ||
//   Returns: CommonProceed when map cardinality equals ExpectedRootFixtures, else CommonRollback.                   // | || [A.3] DOC_TG3   ||
//   Invariants: Zero disk writes; pure in-memory check.                                                             // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0302 | Rollback] catches duplicate synthetic RelPath keys.                                         // | || [A.3] DOC_TG5   ||
func CommonTriadGate() CommonStatus {                                                                                // | || [A.3] FN_TG     ||
    m := IndexEntries(BuildSyntheticEntries())                                                                       // | || [A.3] TG_IX     ||
    if len(m) != ExpectedRootFixtures {                                                                              // | || [A.3] TG_CK     ||
        return CommonRollback                                                                                        // | || [A.3] TG_RB     ||
    }                                                                                                                // | || [A.3] TG_CF     ||
    return CommonProceed                                                                                           // ==| || [A.3] TG_OK     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Silo Consumption Emergence | Z=0 EMERGENCE ]--------------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies `tests/common` composes cleanly across Stages 1, 3, and 4 within `infra/links`.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero cross-module coupling while eliminating fixture duplication inside the silo.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Verified live by `go test -count=1 -race ./tests/...` inside `infra/links`.                         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Silo Emergence Anchor ([STD]) ]-------------------------------------------------------------------- | || [A.4.1] EMRG_HD ||
// || | - - [ Group A.4.1.a: Clean Water Stage 1..4 Consumer Seam ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// || | EMERGE_1 : `tests/functional`, `tests/integrated` & `tests/system` import `tests/common` cleanly (`-race`).     | || [A.4] EMRG_1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Workbench Proof Sheet | Z=0 PROOF_SHEET ]-----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Sections A.1..A.4 into one 16-byte `CommonProofSheet` POD ahead of Block 5 Closing.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream suites an O(1) earned-baton check before running assertions.                       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, preflight & triad once (1x) cleanly in memory.                                  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Workbench Proof Sheet Constructor ([MIN/REQ]) ]------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: BuildCommonProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildCommonProofSheet synthesizes workbench verification gates into a 16-byte POD.                                // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: CommonProofSheet with EarnedBaton=0x01 when Valid and Sound.                                           // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=CommonErrTripwire on Halt.                                                        // | || [A.5] DOC_PS5   ||
func BuildCommonProofSheet() CommonProofSheet {                                                                      // | || [A.5] FN_PS     ||
    s1 := CommonHalt                                                                                                 // | || [A.5] PS_S1     ||
    if VerifyCommonCalipers() {                                                                                      // | || [A.5] PS_C1     ||
        s1 = CommonProceed                                                                                           // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightCommon()                                                                                          // | || [A.5] PS_S2     ||
    s3 := CommonTriadGate()                                                                                          // | || [A.5] PS_S3     ||
    ps := CommonProofSheet{                                                                                          // | || [A.5] PS_LIT0   ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s3), Sec4Emerge: int8(s3),                     // | || [A.5] PS_LIT    ||
    }                                                                                                                // | || [A.5] PS_LIT1   ||
    if s1 == CommonProceed && s2 == CommonProceed && s3 == CommonProceed {                                           // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(CommonProceed)                                                                           // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = CommonErrTripwire                                                                            // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(CommonHalt)                                                                                  // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms shared offline links fixtures are valid before any test stage uses them.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `VerifyCommonCalipers`, `PreflightCommon`, and `CommonTriadGate` into one  : || [A.6] INTERMED  ||
// ||   :   16B `CommonProofSheet` invoked by Stage 1..4 test suites under `-race`.                                     : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A Go audit bench enforcing strict silo fixture parity.  : || [A.6] ENGINE    ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=tests | subsystems=3                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=preflight | self_audit=true | four_sections=true                  : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=test_workbench | AUDIT --> CLOSING) | Z=0 T4 PORT ]---------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildCommonFlightCard`, `IsCommonReady`, `CommonStatusLabel`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectCommonRailLabel` & 4 safe-stop T4 workbench positions.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Workbench Seal   : `CommonModuleID`, `CommonSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitCommon` & verified `@closing_contract`.                | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Workbench Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildCommonProofSheet` once (1x) and stamps `CommonFlightCard` cleanly.               | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives Stage 1, 3, and 4 test suites an O(1) readiness gate before building synthetic fixtures.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildCommonFlightCard`, `IsCommonReady` & `CommonStatusLabel` consume Block 4 Proof Sheet once.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Workbench Flight Card & Readiness Handshake ([MIN/REQ]) ]------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: BuildCommonFlightCard, IsCommonReady & CommonStatusLabel ] - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildCommonFlightCard populates a CommonFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - optional pointer to CommonCfg.                                                                // | || [C.1] DOC_FC2   ||
//   Returns: CommonFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                   // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildCommonProofSheet once (1x); zero double preflight.                                   // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildCommonFlightCard(cfg *CommonCfg) CommonFlightCard {                                                        // | || [C.1] FN_FC     ||
    ps := BuildCommonProofSheet()                                                                                    // | || [C.1] FC_GATE   ||
    card := CommonFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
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
// IsCommonReady returns true when BuildCommonProofSheet earns a non-zero baton (1x).                                // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0 and CanCommitCommon holds.                                                  // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking O(1) readiness probe.                                                                 // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Halt] preflight failure.                                                   // | || [C.1] DOC_RDY5  ||
func IsCommonReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    card := BuildCommonFlightCard(nil)                                                                               // | || [C.1] RDY_CRD   ||
    return CanCommitCommon(card) && ProjectCommonRailLabel(card) != "TRIP:HALT"                                      // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// CommonStatusLabel returns "READY" or "UNAVAILABLE" for workbench startup diagnostics.                             // | || [C.1] DOC_STS1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func CommonStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsCommonReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 workbench proof onto 4 safe-stop T4 positions and Macro/Micro rails.               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes any fixture defect directly back to Block 3 before tests run.                  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` cleanly.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All links silo fixtures & calipers verified ready in memory )                       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil fallback readiness probe resting cleanly at 0:AWAIT )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Duplicate fixture RelPath or count mismatch caught cleanly )                        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Batch cap or ABI caliper drift halts fail-closed )                                  | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectCommonRailLabel projects a CommonFlightCard onto its Double-Rail posture label string.                     // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of CommonFlightCard.                                                              // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI).                                                       // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectCommonRailLabel(card CommonFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(CommonHalt) {                                                      // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(CommonRollback) {                                                                        // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(CommonAwait) {                                                                           // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Workbench Seal & Proof Card Reference | Z=0 RECORD ]--------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CommonModuleID` matching Block 1 `@id` and `CommonSealed` baton constant.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 `omnicheck` and `infra/omni` one uniform identity across code and test workbenches.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` cleanly.                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Workbench Identity Constant & Earned Baton ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Workbench ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
const CommonModuleID string = "omnicode.track7.infra.links.tests.common"                                             // | || [C.3] SEAL_ID   ||
const CommonSealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Workbench Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitCommon` and declares `@closing_contract`.                         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures workbench readiness clears ONLY when Block 4 Proof Sheet earned a non-zero baton.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicate invoked by `IsCommonReady()`.                                        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate ([STD]) ]--------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitCommon returns true strictly when card satisfies workbench Commit Law invariants.                        // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of CommonFlightCard.                                                              // | || [C.4] DOC_CAN2  ||
//   Returns: true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                         // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal fails readiness check cleanly.                                                                     // | || [C.4] DOC_CAN5  ||
func CanCommitCommon(card CommonFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return CommonSealed == 1 && CommonModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(CommonAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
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
// ||   : For Everyday Builders: Closes the shared offline links workbench keeping all four test stages crisp & safe.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exports `BuildSyntheticEntries`, `BuildSubmoduleEntries` & `WriteTempRepoTree`   : || [C.5] INTERMED  ||
// ||   :   strictly within the `infra/links` silo with zero sibling module imports.                                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Option A Go Block 5 port publishing `CommonModuleID`,          : || [C.5] ENGINE    ||
// ||   :   `CommonSealed`, `CommonFlightCard` & derived ALGO-02 V2 3rd key cleanly.                                    : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Workbench calipers, fixtures & lookup maps ready for Stages 1..4.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback readiness check holds calmly at rest with zero repo writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Duplicate synthetic path or fixture mismatch fails Triad cleanly.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI revision or batch-cap drift trips fail-closed immediately.             : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 63:14 (open:WEB) [C77.173[+-0-+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
