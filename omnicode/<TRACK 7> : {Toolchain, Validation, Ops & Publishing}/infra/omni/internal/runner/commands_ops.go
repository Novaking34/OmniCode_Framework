// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Ops & Pipeline Handlers        | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, chassis, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Tri-Audience Purpose  : Everyday Builder, Intermediate Dev & Senior/CPI-SI 0-dep Go guarantees.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/runner/commands_ops.go | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.runner.commands_ops                                                   | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Ops, Publishing, Links & Airlock Conductor                           | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <conductor> [ go_runner_commands_ops ] | Option A 143+1 LF = 144 B                      | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Dispatch 20 Track 7 Ops, Scaffold, Systemd/YAML/Modelfile, Wi-Fi & Open-Source-Era Verbs         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(1) deterministic command routing across 20 Track 7 ops/scaffold/wifi/era conduits              | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:runner commands:ops cgo:false zero_deps:true                        | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: runner.go + presets + workspace | out: validator/omniscaffold, infra/*, .[open-source-era]   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Zero external modules and zero legacy root `scripts/*` paths; all routes anchor in Track 7.   | || [M.6] INVAR 2   ||
// || |                3. Every ops conduit honors `--dry-run` cleanly without mutating disk or remote Drive/Git state. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 20:20                                                                                  : || [KJV 0] ANCHOR  ||
// ||   :   "And the rest of the acts of Hezekiah, and all his might, and how he made a pool, and a conduit, and        : || [KJV 0] TXT     ||
// ||   :   brought water into the city, are they not written in the book of the chronicles of the kings of Judah?"     : || [KJV 0] TXT+    ||
// ||   :   [C41.155[0++-+]]                                                                                            : || [KJV 0] COORD   ||
// ||   : @scripture_web 1 Chronicles 17:4                                                                              : || [WEB +1] LIGHT  ||
// ||   :   "Go and tell David my servant, Thus says Yahweh, You shall not build me a house to dwell in:"               : || [WEB +1] TXT    ||
// ||   :   [C44.177[+-0+-]]                                                                                            : || [WEB +1] COORD  ||
// ||   : @principle     Cleanly routed conduits bring every Track 7 bridge, PDF, cloud, and test verb into order.      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:51a881ffa96caa5d4ac81e46:3d3f2e8996310b4a4a915b88e619e61ce2a96e473488c82c      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Replaces ad-hoc scripts with clean `omni` commands for CTest-T7, links, bridge, PDF, : || [M.8] HUMAN     ||
// ||   :     Mode B, cloud, airlock, TUI, `omniscaffold`, systemd/YAML/Modelfile audits, Wi-Fi guard & Era workbench.  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Routes 20 Track 7 ops/scaffold/wifi/era verbs cleanly with `--dry-run`,        : || [M.8] INTERMED  ||
// ||   :     `CGO_ENABLED=0`, `GOPROXY=off`, and zero interactive sudo prompts across local and remote sandboxes.      : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Isolates all 20 Track 7 ops/publishing/era handlers in a sibling Go   : || [M.8] ENGINE    ||
// ||   :     file anchored strictly under `<TRACK 7>/` and `omnicode/.[open-source-era]/` with 0 external deps.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true     : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 0-dep Track 7 ops conduits & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TRACK 7 OPS IMPORTS & PINS       | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Conduit Pins | O.3 Geometry Pins | O.4 Corridor | O.5..6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Track 7 Ops Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package runner` file routing 20 Track 7 ops, scaffold, Wi-Fi & Era verbs.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go 1.26 stdlib + internal `presets` & `workspace` packages only.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Conduit Subpaths   : Track 7 paths for `omniscaffold`, `systemd`, `links`, `bridge`, `era`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5, 20 ops commands & bit/trit ladder constants.             | || [O.0] ITEM_3    ||
// || | - [O.4]    Elastic Corridor         : MIN=16 / IDEAL=64 / MAX=256 bounds matching `runner.go` & `commands_ext`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package runner` with pure Go stdlib errors, fmt, os, path, strconv, strings & internal pkgs. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-external-dependency & `CGO_ENABLED=0` static binary guarantees across all ops verbs. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only Go standard library packages and sibling internal packages from `infra/omni`.          | || [O.1] DOC_HOW   ||
package runner                                                                                                       // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "strconv"                                                                                                        // | || [O.1] STD_SCV   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "omnicode/track7/infra/omni/internal/presets"                                                                    // | || [O.1] INT_PRE   ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Canonical Track 7 Conduit Relative Paths | Z=0 SENTINELS ]---------------------------------------------+ || [O.2] CONSTS    ||
// || | DOC: WHAT - Pins Track 7 relative paths for `omniscaffold`, `systemd`, `links`, `bridge`, `pdf`, `era` & scripts| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates every legacy root `scripts/*` string so all conduits stay anchored inside Track 7.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares immutable `const` subpath literals joined cleanly with `td.AbsPath` in Block 3 handlers.   | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] C_BEG     ||
    opsRelLinksDir      string = "infra/links"                                                                       // | || [O.2] REL_LNK   ||
    opsRelBridgeDir     string = "infra/bridge"                                                                      // | || [O.2] REL_BRG   ||
    opsRelPDFDir        string = "publishing/pdf_pipeline"                                                           // | || [O.2] REL_PDF   ||
    opsRelScriptsDir    string = "infra/scripts"                                                                     // | || [O.2] REL_SCR   ||
    opsRelScaffoldDir   string = "validator/omniscaffold"                                                            // | || [O.2] REL_SCF   ||
    opsRelSystemdDir    string = "infra/systemd"                                                                     // | || [O.2] REL_SYS   ||
    opsRelEraDir        string = ".[open-source-era]"                                                                // | || [O.2] REL_ERA   ||
    opsRelWorkflowsDir  string = ".github/workflows"                                                                 // | || [O.2] REL_WFL   ||
    opsScriptModeB      string = "verify_omnicheck_mode_b.sh"                                                        // | || [O.2] SCR_MB    ||
    opsScriptCloud      string = "agy_cloud_setup.sh"                                                                // | || [O.2] SCR_CLD   ||
    opsScriptPickup     string = "cpi_si_airlock_pickup.sh"                                                          // | || [O.2] SCR_PKP   ||
    opsScriptTUI        string = "cpi_si_tui.sh"                                                                     // | || [O.2] SCR_TUI   ||
    opsScriptWifiGuard  string = "cpi_si_wifi_guard.sh"                                                              // | || [O.2] SCR_WFG   ||
)                                                                                                                    // | || [O.2] C_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & Ops Command Count Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, 20 Track 7 ops/scaffold/wifi/era verbs & bit/trit symmetry constants for Block 4.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyCommandsOpsCalipers()` exact compile-time anchors matching `commands_ext.go`.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants verified before any ops subprocess executes.                     | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    OpsInterfaceRev   uint32 = 5                                                                                     // | || [O.3] REV5      ||
    OpsCommandCount   uint32 = 20                                                                                    // | || [O.3] CMDS_20   ||
    OpsWordMinBits    uint32 = 16                                                                                    // | || [O.3] BIT_MIN   ||
    OpsTritMinLanes   uint32 = 8                                                                                     // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64 & MAX=256 capacity corridor constants for Block 4 triad bounds checks.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps sibling package audit bounds uniform with `runner.go` and `commands_ext.go`.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins read directly by Block 4 `CommandsOpsTriadGate()`.                     | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    OpsFallbackMinCap uint32 = 16                                                                                    // | || [O.4] MIN=16    ||
    OpsIdealCap       uint32 = 64                                                                                    // | || [O.4] IDEAL=64  ||
    OpsMaxCap         uint32 = 256                                                                                   // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Pins all Track 7 ops, scaffold, Wi-Fi & Era paths upfront so every `omni` verb aligns. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates Track 7 relative paths (`validator/omniscaffold`, `infra/*`, `era`)     : || [O.5] INTERMED  ||
// ||   :   and 20 ops command pins cleanly before Block 3 handlers execute any subprocess or `--dry-run` plan.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Locks 0-dep stdlib imports, 20 ops subcommand counts & Track 7 relative : || [O.5] ENGINE    ||
// ||   :   conduit paths inside Static Hemisphere X before any Go/Rust/Bash tool executes in Block 3.                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: All 20 Track 7 ops/scaffold/wifi/era conduit paths & imports locked ahead of Block 3.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Track 7 Ops, Scaffold, Wi-Fi & Era Conduits | [Z:+1] BODY  || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] CTest/Links/Bridge/PDF | [B.2] Scripts/Scaffold/Audits/WiFi/Era | [B.3] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Track 7 Ops Flow (class=go_body.pkg | B.0->B.1..B.3) | Z=0 NAVIGATION MAP ]-------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Build & Data Conduits : `track7Pair`, `cmdCTestT7`, `cmdLinks`, `cmdBridge` & `cmdPDF`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Script, Scaffold, Ops : Mode-B/Cloud/Pickup/TUI + 12 Scaffold/Systemd/YAML/MF/WiFi/Era verbs.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract        : Zero root `scripts/*` guarantees yielding cleanly to Block 4.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Track 7 CTest, Links, Drive WAL Bridge & PDF Pipeline Conduits | Z=0 DATA_OPS ]---------------+ || [B.1] DATA_OPS  ||
// || | DOC: WHAT - Runs Track 7 10-probe CTest, `infra/links`, `infra/bridge` & `publishing/pdf_pipeline` Go modules.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies every Go operational module inside Track 7 behind `omni` with `--dry-run` safety.           | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Resolves Track 7 via `track7Pair()`, computes `repoRoot`, and runs `CGO_ENABLED=0 go run/test`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Track 7 Pair Resolver & 10-Probe CTest (`track7Pair`, `cmdCTestT7`) ]------------------------------ | || [B.1.1] CTT7    ||
func (c *Context) track7Pair() (presets.TrackSpec, workspace.TrackDir, error) {                                      // | || [B.1.1] FN_T7P  ||
    ts, ok := presets.ResolveTrack(c.Manifest, "t7")                                                                 // | || [B.1.1] RES_T7  ||
    td, hasDir := c.Tracks["t7"]                                                                                     // | || [B.1.1] GET_TD  ||
    if !ok || !hasDir {                                                                                              // | || [B.1.1] CHK_T7  ||
        return presets.TrackSpec{}, workspace.TrackDir{}, errors.New("track 7 unavailable")                          // | || [B.1.1] ERR_T7  ||
    }                                                                                                                // | || [B.1.1] END_T7  ||
    return ts, td, nil                                                                                               // | || [B.1.1] RET_T7  ||
}                                                                                                                    // | || [B.1.1] END_T7P ||
func (c *Context) cmdCTestT7() error {                                                                               // | || [B.1.1] FN_CT7  ||
    ts, td, err := c.track7Pair()                                                                                    // | || [B.1.1] GET_P   ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_P   ||
        return err                                                                                                   // | || [B.1.1] RET_P   ||
    }                                                                                                                // | || [B.1.1] END_P   ||
    if err := c.runCMakeBuild(ts, td); err != nil {                                                                  // | || [B.1.1] DO_BLD  ||
        return err                                                                                                   // | || [B.1.1] RET_BLD ||
    }                                                                                                                // | || [B.1.1] END_BLD ||
    cp, err := c.selectCMakePreset(ts)                                                                               // | || [B.1.1] GET_CP  ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_CP  ||
        return err                                                                                                   // | || [B.1.1] RET_CP  ||
    }                                                                                                                // | || [B.1.1] END_CP  ||
    buildDir := filepath.Join(c.Root, cp.BuildDir)                                                                   // | || [B.1.1] BD_DIR  ||
    h := ProbeHostHeadroom(c.Opts.Jobs)                                                                              // | || [B.1.1] PRB_H   ||
    args := []string{                                                                                                // | || [B.1.1] CT_A0   ||
        "--test-dir", buildDir, "-j", strconv.Itoa(h.CTestJobs), "--output-on-failure",                              // | || [B.1.1] CT_A1   ||
    }                                                                                                                // | || [B.1.1] CT_AE   ||
    lbl := strings.TrimSpace(c.Opts.Label)                                                                           // | || [B.1.1] LBL_OPT ||
    if lbl == "" && c.Opts.SubArg != "" && c.Opts.SubArg != "list" && c.Opts.SubArg != "all" {                       // | || [B.1.1] CHK_SUB ||
        lbl = c.Opts.SubArg                                                                                          // | || [B.1.1] LBL_SUB ||
    }                                                                                                                // | || [B.1.1] END_SUB ||
    if lbl != "" {                                                                                                   // | || [B.1.1] IF_LBL  ||
        args = append(args, "-L", lbl)                                                                               // | || [B.1.1] ADD_LBL ||
    }                                                                                                                // | || [B.1.1] END_LBL ||
    return c.runCmd(c.Root, nil, "ctest", args...)                                                                   // | || [B.1.1] RUN_CT  ||
}                                                                                                                    // | || [B.1.1] END_CT7 ||
// || | ---[ B.1.2: Links Atlas, Drive WAL Bridge & PDF Pipeline (`cmdLinks`, `cmdBridge`, `cmdPDF`) ]----------------- | || [B.1.2] GO_OPS  ||
func (c *Context) cmdLinks() error {                                                                                 // | || [B.1.2] FN_LNK  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.1.2] GET_TD  ||
    if err != nil {                                                                                                  // | || [B.1.2] CHK_TD  ||
        return err                                                                                                   // | || [B.1.2] RET_TD  ||
    }                                                                                                                // | || [B.1.2] END_TD  ||
    modDir := filepath.Join(td.AbsPath, opsRelLinksDir)                                                              // | || [B.1.2] MOD_D   ||
    repoRoot := filepath.Dir(c.Root)                                                                                 // | || [B.1.2] REPO_R  ||
    goEnv := []string{"CGO_ENABLED=0", "GOPROXY=off"}                                                                // | || [B.1.2] GO_ENV  ||
    switch c.Opts.SubArg {                                                                                           // | || [B.1.2] SW_LNK  ||
    case "", "list", "check":                                                                                        // | || [B.1.2] L_CHK   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_links",                                              // | || [B.1.2] R_LCHK1 ||
            "--check", "--repo-root", repoRoot)                                                                      // | || [B.1.2] R_LCHK2 ||
    case "sync":                                                                                                     // | || [B.1.2] L_SYN   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_links", "--repo-root", repoRoot)                     // | || [B.1.2] R_LSYN  ||
    case "test":                                                                                                     // | || [B.1.2] L_TST   ||
        if err := c.runCmd(modDir, goEnv, "go", "run",                                                               // | || [B.1.2] R_LST1  ||
            "./cmd/sync_links", "--self-test"); err != nil {                                                         // | || [B.1.2] R_LST2  ||
            return err                                                                                               // | || [B.1.2] E_LST   ||
        }                                                                                                            // | || [B.1.2] X_LST   ||
        return c.runCmd(modDir, []string{"GOPROXY=off"}, "go", "test",                                               // | || [B.1.2] R_LTST1 ||
            "-count=1", "-race", "./tests/...")                                                                      // | || [B.1.2] R_LTST2 ||
    default:                                                                                                         // | || [B.1.2] L_DEF   ||
        return fmt.Errorf("unknown links subcommand %q (expected check, sync, test)", c.Opts.SubArg)                 // | || [B.1.2] E_LDEF  ||
    }                                                                                                                // | || [B.1.2] END_SWL ||
}                                                                                                                    // | || [B.1.2] END_LNK ||
func (c *Context) cmdBridge() error {                                                                                // | || [B.1.2] FN_BRG  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.1.2] GET_BTD ||
    if err != nil {                                                                                                  // | || [B.1.2] CHK_BTD ||
        return err                                                                                                   // | || [B.1.2] RET_BTD ||
    }                                                                                                                // | || [B.1.2] END_BTD ||
    modDir := filepath.Join(td.AbsPath, opsRelBridgeDir)                                                             // | || [B.1.2] B_MOD   ||
    repoRoot := filepath.Dir(c.Root)                                                                                 // | || [B.1.2] B_REPO  ||
    goEnv := []string{"CGO_ENABLED=0", "GOPROXY=off"}                                                                // | || [B.1.2] B_ENV   ||
    switch c.Opts.SubArg {                                                                                           // | || [B.1.2] SW_BRG  ||
    case "", "list", "status":                                                                                       // | || [B.1.2] B_STS   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_drive_bridge",                                       // | || [B.1.2] R_BS1   ||
            "--repo-root", repoRoot, "--status")                                                                     // | || [B.1.2] R_BS2   ||
    case "sync":                                                                                                     // | || [B.1.2] B_SYN   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_drive_bridge",                                       // | || [B.1.2] R_BY1   ||
            "--repo-root", repoRoot, "--sync")                                                                       // | || [B.1.2] R_BY2   ||
    case "pull":                                                                                                     // | || [B.1.2] B_PUL   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_drive_bridge",                                       // | || [B.1.2] R_BP1   ||
            "--repo-root", repoRoot, "--pull-inbox")                                                                 // | || [B.1.2] R_BP2   ||
    case "outbox":                                                                                                   // | || [B.1.2] B_OUT   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/sync_drive_bridge",                                       // | || [B.1.2] R_BO1   ||
            "--repo-root", repoRoot, "--push-outbox")                                                                // | || [B.1.2] R_BO2   ||
    case "test":                                                                                                     // | || [B.1.2] B_TST   ||
        if err := c.runCmd(modDir, goEnv, "go", "run",                                                               // | || [B.1.2] R_BST1  ||
            "./cmd/sync_drive_bridge", "--self-test"); err != nil {                                                  // | || [B.1.2] R_BST2  ||
            return err                                                                                               // | || [B.1.2] E_BST   ||
        }                                                                                                            // | || [B.1.2] X_BST   ||
        return c.runCmd(modDir, []string{"GOPROXY=off"}, "go", "test",                                               // | || [B.1.2] R_BTST1 ||
            "-count=1", "-race", "./tests/...")                                                                      // | || [B.1.2] R_BTST2 ||
    default:                                                                                                         // | || [B.1.2] B_DEF   ||
        return fmt.Errorf(                                                                                           // | || [B.1.2] E_BDEF1 ||
            "unknown bridge subcommand %q (expected status, sync, pull, outbox, test)",                              // | || [B.1.2] E_BDEF2 ||
            c.Opts.SubArg)                                                                                           // | || [B.1.2] E_BDEF3 ||
    }                                                                                                                // | || [B.1.2] END_SWB ||
}                                                                                                                    // | || [B.1.2] END_BRG ||
func (c *Context) cmdPDF() error {                                                                                   // | || [B.1.2] FN_PDF  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.1.2] GET_PTD ||
    if err != nil {                                                                                                  // | || [B.1.2] CHK_PTD ||
        return err                                                                                                   // | || [B.1.2] RET_PTD ||
    }                                                                                                                // | || [B.1.2] END_PTD ||
    modDir := filepath.Join(td.AbsPath, opsRelPDFDir)                                                                // | || [B.1.2] P_MOD   ||
    repoRoot := filepath.Dir(c.Root)                                                                                 // | || [B.1.2] P_REPO  ||
    goEnv := []string{"CGO_ENABLED=0", "GOPROXY=off"}                                                                // | || [B.1.2] P_ENV   ||
    switch c.Opts.SubArg {                                                                                           // | || [B.1.2] SW_PDF  ||
    case "", "list", "audit":                                                                                        // | || [B.1.2] P_AUD   ||
        if err := c.runCmd(modDir, goEnv, "go", "run",                                                               // | || [B.1.2] R_PST1  ||
            "./cmd/pdf_pipeline", "--self-test"); err != nil {                                                       // | || [B.1.2] R_PST2  ||
            return err                                                                                               // | || [B.1.2] E_PST   ||
        }                                                                                                            // | || [B.1.2] X_PST   ||
        return c.runCmd(modDir, []string{"GOPROXY=off"}, "go", "test",                                               // | || [B.1.2] R_PTST1 ||
            "-count=1", "-race", "./tests/...")                                                                      // | || [B.1.2] R_PTST2 ||
    case "status":                                                                                                   // | || [B.1.2] P_STS   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/pdf_pipeline",                                            // | || [B.1.2] R_PSTS1 ||
            "--status", "--repo-root", repoRoot)                                                                     // | || [B.1.2] R_PSTS2 ||
    case "export":                                                                                                   // | || [B.1.2] P_EXP   ||
        return c.runCmd(modDir, goEnv, "go", "run", "./cmd/pdf_pipeline", "--repo-root", repoRoot)                   // | || [B.1.2] R_PEXP  ||
    default:                                                                                                         // | || [B.1.2] P_DEF   ||
        return fmt.Errorf(                                                                                           // | || [B.1.2] E_PDEF1 ||
            "unknown pdf subcommand %q (expected audit, status, export)", c.Opts.SubArg)                             // | || [B.1.2] E_PDEF2 ||
    }                                                                                                                // | || [B.1.2] END_SWP ||
}                                                                                                                    // | || [B.1.2] END_PDF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Track 7 Script Ops Conduits (Mode-B, Cloud, Airlock Pickup & TUI) | Z=0 SCRIPT_OPS ]--------+ || [B.2] SCR_OPS   ||
// || | DOC: WHAT - Dispatches the 4 relocated Track 7 Bash scripts (`mode-b`, `cloud`, `airlock-pickup`, `tui`).       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps root repository clean (`0` root `scripts/`) while exposing uniform `omni` & `make` verbs.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Resolves `<TRACK 7>/infra/scripts/<name>.sh` and runs `bash` from repo root cleanly.                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Mode-B, Cloud Setup, Airlock Pickup & TUI Handlers ]----------------------------------------------- | || [B.2.1] SH_OPS  ||
func (c *Context) track7ScriptPath(name string) (string, string, error) {                                            // | || [B.2.1] FN_SP   ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.1] GET_TD  ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_TD  ||
        return "", "", err                                                                                           // | || [B.2.1] RET_TD  ||
    }                                                                                                                // | || [B.2.1] END_TD  ||
    return filepath.Join(td.AbsPath, opsRelScriptsDir, name), filepath.Dir(c.Root), nil                              // | || [B.2.1] RET_SP  ||
}                                                                                                                    // | || [B.2.1] END_SP  ||
func (c *Context) cmdModeB() error {                                                                                 // | || [B.2.1] FN_MB   ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptModeB)                                                         // | || [B.2.1] GET_MB  ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_MB  ||
        return err                                                                                                   // | || [B.2.1] RET_MB  ||
    }                                                                                                                // | || [B.2.1] END_MB  ||
    return c.runCmd(repoRoot, nil, "bash", scr)                                                                      // | || [B.2.1] RUN_MB  ||
}                                                                                                                    // | || [B.2.1] END_CMB ||
func (c *Context) cmdCloud() error {                                                                                 // | || [B.2.1] FN_CLD  ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptCloud)                                                         // | || [B.2.1] GET_CLD ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_CLD ||
        return err                                                                                                   // | || [B.2.1] RET_CLD ||
    }                                                                                                                // | || [B.2.1] END_CLD ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.1] SW_CLD  ||
    case "", "list", "status":                                                                                       // | || [B.2.1] CL_STS  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--status")                                                      // | || [B.2.1] R_CSTS  ||
    case "audit":                                                                                                    // | || [B.2.1] CL_AUD  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--audit-only")                                                  // | || [B.2.1] R_CAUD  ||
    case "calibrate":                                                                                                // | || [B.2.1] CL_CAL  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--calibrate")                                                   // | || [B.2.1] R_CCAL  ||
    default:                                                                                                         // | || [B.2.1] CL_DEF  ||
        return fmt.Errorf(                                                                                           // | || [B.2.1] E_CDE1  ||
            "unknown cloud subcommand %q (expected status, audit, calibrate)", c.Opts.SubArg)                        // | || [B.2.1] E_CDE2  ||
    }                                                                                                                // | || [B.2.1] END_SWC ||
}                                                                                                                    // | || [B.2.1] END_CC  ||
func (c *Context) cmdAirlockPickup() error {                                                                         // | || [B.2.1] FN_PKP  ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptPickup)                                                        // | || [B.2.1] GET_PKP ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_PKP ||
        return err                                                                                                   // | || [B.2.1] RET_PKP ||
    }                                                                                                                // | || [B.2.1] END_PKP ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.1] SW_PKP  ||
    case "", "list", "status":                                                                                       // | || [B.2.1] PK_STS  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--status")                                                      // | || [B.2.1] R_PSTS  ||
    case "pickup":                                                                                                   // | || [B.2.1] PK_PKP  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--pickup")                                                      // | || [B.2.1] R_PPKP  ||
    case "tunnel":                                                                                                   // | || [B.2.1] PK_TUN  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--tunnel")                                                      // | || [B.2.1] R_PTUN  ||
    case "install-systemd":                                                                                          // | || [B.2.1] PK_SYS  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--install-systemd")                                             // | || [B.2.1] R_PSYS  ||
    default:                                                                                                         // | || [B.2.1] PK_DEF  ||
        return fmt.Errorf(                                                                                           // | || [B.2.1] E_PK1   ||
            "unknown airlock-pickup subcommand %q (status|pickup|tunnel|install-systemd)",                           // | || [B.2.1] E_PK2   ||
            c.Opts.SubArg)                                                                                           // | || [B.2.1] E_PK3   ||
    }                                                                                                                // | || [B.2.1] END_SWP ||
}                                                                                                                    // | || [B.2.1] END_PKP ||
func (c *Context) cmdTUI() error {                                                                                   // | || [B.2.1] FN_TUI  ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptTUI)                                                           // | || [B.2.1] GET_TUI ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_TUI ||
        return err                                                                                                   // | || [B.2.1] RET_TUI ||
    }                                                                                                                // | || [B.2.1] END_TUI ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.1] SW_TUI  ||
    case "", "list", "status":                                                                                       // | || [B.2.1] TU_STS  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--status")                                                      // | || [B.2.1] R_TSTS  ||
    case "self-audit":                                                                                               // | || [B.2.1] TU_AUD  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--self-audit")                                                  // | || [B.2.1] R_TAUD  ||
    default:                                                                                                         // | || [B.2.1] TU_DEF  ||
        return fmt.Errorf("unknown tui subcommand %q (expected status, self-audit)", c.Opts.SubArg)                  // | || [B.2.1] E_TDEF  ||
    }                                                                                                                // | || [B.2.1] END_SWT ||
}                                                                                                                    // | || [B.2.1] END_TUI ||
// || | ---[ B.2.2: Omniscaffold, Wing-7B Audits, Wi-Fi Guard & Open-Source-Era Conduits (12 Verbs) ]------------------ | || [B.2.2] NEW_12  ||
func (c *Context) omniscaffoldPath() string {                                                                        // | || [B.2.2] FN_OSB  ||
    rel := c.Manifest.Workspace.OmniscaffoldBin                                                                      // | || [B.2.2] OS_REL  ||
    if strings.TrimSpace(rel) == "" {                                                                                // | || [B.2.2] OS_EMP  ||
        rel = "target/release/omniscaffold"                                                                          // | || [B.2.2] OS_DEF  ||
    }                                                                                                                // | || [B.2.2] OS_EE   ||
    return filepath.Join(c.Root, rel)                                                                                // | || [B.2.2] RET_OSB ||
}                                                                                                                    // | || [B.2.2] END_OSB ||
func (c *Context) ensureOmniscaffoldBuilt(td workspace.TrackDir) error {                                             // | || [B.2.2] FN_EOS  ||
    if c.Opts.DryRun {                                                                                               // | || [B.2.2] EOS_DRY ||
        return nil                                                                                                   // | || [B.2.2] EOS_DRR ||
    }                                                                                                                // | || [B.2.2] EOS_ED  ||
    if _, err := os.Stat(c.omniscaffoldPath()); err == nil {                                                         // | || [B.2.2] EOS_ST  ||
        return nil                                                                                                   // | || [B.2.2] EOS_OK  ||
    }                                                                                                                // | || [B.2.2] EOS_ES  ||
    man := filepath.Join(td.AbsPath, opsRelScaffoldDir, "Cargo.toml")                                                // | || [B.2.2] EOS_MN  ||
    return c.runCmd(td.AbsPath, nil, "cargo", "build",                                                               // | || [B.2.2] EOS_BLD ||
        "--manifest-path", man, "--release", "--bins")                                                               // | || [B.2.2] EOS_BL2 ||
}                                                                                                                    // | || [B.2.2] END_EOS ||
func (c *Context) cmdScaffold() error {                                                                              // | || [B.2.2] FN_SCF  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.2] SCF_TD  ||
    if err != nil {                                                                                                  // | || [B.2.2] SCF_ETD ||
        return err                                                                                                   // | || [B.2.2] SCF_RTD ||
    }                                                                                                                // | || [B.2.2] SCF_XTD ||
    if err := c.ensureOmniscaffoldBuilt(td); err != nil {                                                            // | || [B.2.2] SCF_BLD ||
        return err                                                                                                   // | || [B.2.2] SCF_EBD ||
    }                                                                                                                // | || [B.2.2] SCF_XBD ||
    args := append([]string{}, c.Opts.ExtraArgs...)                                                                  // | || [B.2.2] SCF_ARG ||
    if len(args) == 0 {                                                                                              // | || [B.2.2] SCF_EMP ||
        args = []string{"--help"}                                                                                    // | || [B.2.2] SCF_HLP ||
    }                                                                                                                // | || [B.2.2] SCF_EE  ||
    return c.runCmd(c.Root, nil, c.omniscaffoldPath(), args...)                                                      // | || [B.2.2] SCF_RUN ||
}                                                                                                                    // | || [B.2.2] END_SCF ||
func (c *Context) cmdScaffoldList() error {                                                                          // | || [B.2.2] FN_SFL  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.2] SFL_TD  ||
    if err != nil {                                                                                                  // | || [B.2.2] SFL_ETD ||
        return err                                                                                                   // | || [B.2.2] SFL_RTD ||
    }                                                                                                                // | || [B.2.2] SFL_XTD ||
    if err := c.ensureOmniscaffoldBuilt(td); err != nil {                                                            // | || [B.2.2] SFL_BLD ||
        return err                                                                                                   // | || [B.2.2] SFL_EBD ||
    }                                                                                                                // | || [B.2.2] SFL_XBD ||
    args := []string{"list"}                                                                                         // | || [B.2.2] SFL_ARG ||
    if c.Opts.SubArg != "" && c.Opts.SubArg != "list" && c.Opts.SubArg != "all" {                                    // | || [B.2.2] SFL_FAM ||
        args = append(args, "--family", c.Opts.SubArg)                                                               // | || [B.2.2] SFL_ADD ||
    }                                                                                                                // | || [B.2.2] SFL_EF  ||
    return c.runCmd(c.Root, nil, c.omniscaffoldPath(), args...)                                                      // | || [B.2.2] SFL_RUN ||
}                                                                                                                    // | || [B.2.2] END_SFL ||
func (c *Context) cmdScaffoldAudit() error {                                                                         // | || [B.2.2] FN_SFA  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.2] SFA_TD  ||
    if err != nil {                                                                                                  // | || [B.2.2] SFA_ETD ||
        return err                                                                                                   // | || [B.2.2] SFA_RTD ||
    }                                                                                                                // | || [B.2.2] SFA_XTD ||
    if err := c.ensureOmniscaffoldBuilt(td); err != nil {                                                            // | || [B.2.2] SFA_BLD ||
        return err                                                                                                   // | || [B.2.2] SFA_EBD ||
    }                                                                                                                // | || [B.2.2] SFA_XBD ||
    if err := c.runCmd(c.Root, nil, c.omniscaffoldPath(), "self-audit"); err != nil {                                // | || [B.2.2] SFA_SA  ||
        return err                                                                                                   // | || [B.2.2] SFA_ESA ||
    }                                                                                                                // | || [B.2.2] SFA_XSA ||
    if err := c.runCmd(c.Root, nil, c.omniscaffoldPath(), "verify-templates"); err != nil {                          // | || [B.2.2] SFA_VT  ||
        return err                                                                                                   // | || [B.2.2] SFA_EVT ||
    }                                                                                                                // | || [B.2.2] SFA_XVT ||
    scfDir := filepath.Join(td.AbsPath, opsRelScaffoldDir)                                                           // | || [B.2.2] SFA_DIR ||
    args := []string{"rust"}                                                                                         // | || [B.2.2] SFA_RS0 ||
    if c.Opts.Verbose {                                                                                              // | || [B.2.2] SFA_VRB ||
        args = append(args, "-v")                                                                                    // | || [B.2.2] SFA_AV  ||
    }                                                                                                                // | || [B.2.2] SFA_EV  ||
    args = append(args, scfDir)                                                                                      // | || [B.2.2] SFA_RS1 ||
    return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                         // | || [B.2.2] SFA_RUN ||
}                                                                                                                    // | || [B.2.2] END_SFA ||
func (c *Context) cmdScaffoldTest() error {                                                                          // | || [B.2.2] FN_SFT  ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.2] SFT_TD  ||
    if err != nil {                                                                                                  // | || [B.2.2] SFT_ETD ||
        return err                                                                                                   // | || [B.2.2] SFT_RTD ||
    }                                                                                                                // | || [B.2.2] SFT_XTD ||
    man := filepath.Join(td.AbsPath, opsRelScaffoldDir, "Cargo.toml")                                                // | || [B.2.2] SFT_MAN ||
    return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", man)                                        // | || [B.2.2] SFT_RUN ||
}                                                                                                                    // | || [B.2.2] END_SFT ||
func (c *Context) cmdSystemdAudit() error {                                                                          // | || [B.2.2] FN_SYSA ||
    _, td, err := c.track7Pair()                                                                                     // | || [B.2.2] SYS_TD  ||
    if err != nil {                                                                                                  // | || [B.2.2] SYS_ETD ||
        return err                                                                                                   // | || [B.2.2] SYS_RTD ||
    }                                                                                                                // | || [B.2.2] SYS_XTD ||
    sysDir := filepath.Join(td.AbsPath, opsRelSystemdDir)                                                            // | || [B.2.2] SYS_DIR ||
    args := []string{"systemd"}                                                                                      // | || [B.2.2] SYS_A0  ||
    if c.Opts.Verbose {                                                                                              // | || [B.2.2] SYS_VRB ||
        args = append(args, "-v")                                                                                    // | || [B.2.2] SYS_AV  ||
    }                                                                                                                // | || [B.2.2] SYS_EV  ||
    args = append(args, sysDir)                                                                                      // | || [B.2.2] SYS_A1  ||
    return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                         // | || [B.2.2] SYS_RUN ||
}                                                                                                                    // | || [B.2.2] END_SYS ||
func (c *Context) cmdYAMLAudit() error {                                                                             // | || [B.2.2] FN_YML  ||
    wflDir := filepath.Join(filepath.Dir(c.Root), opsRelWorkflowsDir)                                                // | || [B.2.2] YML_DIR ||
    args := []string{"yaml"}                                                                                         // | || [B.2.2] YML_A0  ||
    if c.Opts.Verbose {                                                                                              // | || [B.2.2] YML_VRB ||
        args = append(args, "-v")                                                                                    // | || [B.2.2] YML_AV  ||
    }                                                                                                                // | || [B.2.2] YML_EV  ||
    args = append(args, wflDir)                                                                                      // | || [B.2.2] YML_A1  ||
    return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                         // | || [B.2.2] YML_RUN ||
}                                                                                                                    // | || [B.2.2] END_YML ||
func (c *Context) cmdModelfileAudit() error {                                                                        // | || [B.2.2] FN_MFA  ||
    mfDir := filepath.Join(c.Root, opsRelEraDir, "modelfiles")                                                       // | || [B.2.2] MFA_DIR ||
    args := []string{"modelfile"}                                                                                    // | || [B.2.2] MFA_A0  ||
    if c.Opts.Verbose {                                                                                              // | || [B.2.2] MFA_VRB ||
        args = append(args, "-v")                                                                                    // | || [B.2.2] MFA_AV  ||
    }                                                                                                                // | || [B.2.2] MFA_EV  ||
    args = append(args, mfDir)                                                                                       // | || [B.2.2] MFA_A1  ||
    return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                         // | || [B.2.2] MFA_RUN ||
}                                                                                                                    // | || [B.2.2] END_MFA ||
func (c *Context) cmdWifiStatus() error {                                                                            // | || [B.2.2] FN_WFS  ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptWifiGuard)                                                     // | || [B.2.2] WFS_SP  ||
    if err != nil {                                                                                                  // | || [B.2.2] WFS_ESP ||
        return err                                                                                                   // | || [B.2.2] WFS_RSP ||
    }                                                                                                                // | || [B.2.2] WFS_XSP ||
    return c.runCmd(repoRoot, nil, "bash", scr, "--status")                                                          // | || [B.2.2] WFS_RUN ||
}                                                                                                                    // | || [B.2.2] END_WFS ||
func (c *Context) cmdWifiGuard() error {                                                                             // | || [B.2.2] FN_WFG  ||
    scr, repoRoot, err := c.track7ScriptPath(opsScriptWifiGuard)                                                     // | || [B.2.2] WFG_SP  ||
    if err != nil {                                                                                                  // | || [B.2.2] WFG_ESP ||
        return err                                                                                                   // | || [B.2.2] WFG_RSP ||
    }                                                                                                                // | || [B.2.2] WFG_XSP ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.2] SW_WFG  ||
    case "", "list", "check":                                                                                        // | || [B.2.2] WF_CHK  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--check")                                                       // | || [B.2.2] R_WFCK  ||
    case "status":                                                                                                   // | || [B.2.2] WF_STS  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--status")                                                      // | || [B.2.2] R_WFST  ||
    case "dry-run":                                                                                                  // | || [B.2.2] WF_DRY  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--dry-run")                                                     // | || [B.2.2] R_WFDR  ||
    case "self-test", "self-audit", "audit":                                                                         // | || [B.2.2] WF_AUD  ||
        return c.runCmd(repoRoot, nil, "bash", scr, "--self-audit")                                                  // | || [B.2.2] R_WFAU  ||
    default:                                                                                                         // | || [B.2.2] WF_DEF  ||
        return fmt.Errorf(                                                                                           // | || [B.2.2] E_WFD1  ||
            "unknown wifi-guard subcommand %q (expected status, check, dry-run, self-audit)",                        // | || [B.2.2] E_WFD2  ||
            c.Opts.SubArg)                                                                                           // | || [B.2.2] E_WFD3  ||
    }                                                                                                                // | || [B.2.2] END_SWW ||
}                                                                                                                    // | || [B.2.2] END_WFG ||
func (c *Context) cmdEraStatus() error {                                                                             // | || [B.2.2] FN_ERS  ||
    runSh := filepath.Join(c.Root, opsRelEraDir, "runners", "run.sh")                                                // | || [B.2.2] ERS_SH  ||
    return c.runCmd(c.Root, nil, "bash", runSh, "status")                                                            // | || [B.2.2] ERS_RUN ||
}                                                                                                                    // | || [B.2.2] END_ERS ||
func (c *Context) cmdEraDoctor() error {                                                                             // | || [B.2.2] FN_ERD  ||
    runSh := filepath.Join(c.Root, opsRelEraDir, "runners", "run.sh")                                                // | || [B.2.2] ERD_SH  ||
    return c.runCmd(c.Root, nil, "bash", runSh, "doctor")                                                            // | || [B.2.2] ERD_RUN ||
}                                                                                                                    // | || [B.2.2] END_ERD ||
func (c *Context) cmdEraTUI() error {                                                                                // | || [B.2.2] FN_ERT  ||
    tuiSh := filepath.Join(c.Root, opsRelEraDir, "runners", "tui.sh")                                                // | || [B.2.2] ERT_SH  ||
    args := []string{tuiSh}                                                                                          // | || [B.2.2] ERT_A0  ||
    if len(c.Opts.ExtraArgs) > 0 {                                                                                   // | || [B.2.2] ERT_EXT ||
        args = append(args, c.Opts.ExtraArgs...)                                                                     // | || [B.2.2] ERT_ADD ||
    } else {                                                                                                         // | || [B.2.2] ERT_DEF ||
        args = append(args, "--status")                                                                              // | || [B.2.2] ERT_STS ||
    }                                                                                                                // | || [B.2.2] ERT_EX  ||
    return c.runCmd(c.Root, nil, "bash", args...)                                                                    // | || [B.2.2] ERT_RUN ||
}                                                                                                                    // | || [B.2.2] END_ERT ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns Track 7 CTest, links, Drive bridge, PDF packs, Mode B, cloud, airlock, TUI,      : || [B.3] HUMAN     ||
// ||   :   scaffolds, systemd/YAML/Modelfile audits, Wi-Fi guard & Era checks into short `omni` verbs cleanly.         : || [B.3] HUMAN+    ||
// ||   : For Intermediate Developers: Dispatches `go run`/`go test -race` across `infra/{links,bridge}` & `publishing/`: || [B.3] INTERMED  ||
// ||   :   plus `omniscaffold`, `omnicheck`, and `bash` across `infra/scripts/*.sh` & `.[open-source-era]/runners/`.   : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Routes all 20 Track 7 ops/scaffold/wifi/era conduits through `Context`  : || [B.3] ENGINE    ||
// ||   :   honoring `--dry-run`, `CGO_ENABLED=0`, `GOPROXY=off`, and zero interactive sudo inside Option A walls.      : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | commands=20           : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4                            : || [B.3] CONTR_2   ||
// ||   : Track 7 ops conduit handlers sealed inside 143+1 cols; yielding cleanly to Block 4 Cell-Level DAR Bench.      : || [B.3] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Track 7 Ops Bench      | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Track 7 Ops Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyCommandsOpsCalipers()` locks Rev 5, 20 ops commands & corridor bounds. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `ProbeOpsSubcommandRoutes()` verifies zero root `scripts/*` path leaks.       | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightCommandsOps()` locks calipers, path routes & non-empty subpaths.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `CommandsOpsTriadGate()` + `DAR_MAP 1..4` recovery coordinates.               | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Rev 5, 20 ops commands, bit/trit symmetry & MIN..IDEAL..MAX corridor bounds.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures static pins cannot drift out of sync with `runner.go` and `commands_ext.go`.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyCommandsOpsCalipers()` with zero I/O.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyCommandsOpsCalipers`) ]------------------------ | || [A.1.1] CALIPER ||
// VerifyCommandsOpsCalipers checks immutable Rev 5, ops command count, and corridor bounds.                         // | || [A.1.1] DOC_CAL ||
func VerifyCommandsOpsCalipers() bool {                                                                              // | || [A.1.1] FN_CAL  ||
    return OpsInterfaceRev == 5 &&                                                                                   // | || [A.1.1] REV_PIN ||
        OpsCommandCount == 20 &&                                                                                     // | || [A.1.1] CMD_PIN ||
        (OpsWordMinBits/2) == OpsTritMinLanes &&                                                                     // | || [A.1.1] LAD_PIN ||
        OpsFallbackMinCap > 0 &&                                                                                     // | || [A.1.1] MIN_NZ  ||
        OpsFallbackMinCap <= OpsIdealCap &&                                                                          // | || [A.1.1] MID_PIN ||
        OpsIdealCap <= OpsMaxCap                                                                                   // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Zero Root-Script Escape Probe) | Z=0 NEVER_FAIL ]-------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Validates all Track 7 conduit subpaths stay relative, non-empty & free of `..` or root `scripts/`.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees retired root `scripts/*` paths can never silently re-enter Track 7 command dispatch.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks every Block 2 O.2 subpath literal purely in memory inside `ProbeOpsSubcommandRoutes()`.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial Path Containment Verification (`ProbeOpsSubcommandRoutes`) ]--------------------------- | || [A.2.1] RTE_PRB ||
// ProbeOpsSubcommandRoutes verifies Track 7 conduit paths stay strictly relative and contained.                     // | || [A.2.1] DOC_PRB ||
func ProbeOpsSubcommandRoutes() error {                                                                              // | || [A.2.1] FN_PRB  ||
    dirs := []string{                                                                                                // | || [A.2.1] SL_DIRS ||
        opsRelLinksDir, opsRelBridgeDir, opsRelPDFDir, opsRelScriptsDir,                                             // | || [A.2.1] SL_DIR1 ||
        opsRelScaffoldDir, opsRelSystemdDir, opsRelEraDir, opsRelWorkflowsDir,                                       // | || [A.2.1] SL_DIR2 ||
    }                                                                                                                // | || [A.2.1] SL_DIRE ||
    for _, d := range dirs {                                                                                         // | || [A.2.1] LP_DIR  ||
        if d == "" || strings.HasPrefix(d, "/") ||                                                                   // | || [A.2.1] CHK_D1  ||
            strings.Contains(d, "..") || strings.HasPrefix(d, "scripts/") {                                          // | || [A.2.1] CHK_D2  ||
            return fmt.Errorf("commands_ops validation failed: invalid conduit dir %q", d)                           // | || [A.2.1] ERR_DIR ||
        }                                                                                                            // | || [A.2.1] END_DIR ||
    }                                                                                                                // | || [A.2.1] END_LPD ||
    scripts := []string{                                                                                             // | || [A.2.1] SL_SCR  ||
        opsScriptModeB, opsScriptCloud, opsScriptPickup, opsScriptTUI, opsScriptWifiGuard,                           // | || [A.2.1] SL_SCR1 ||
    }                                                                                                                // | || [A.2.1] SL_SCRE ||
    for _, s := range scripts {                                                                                      // | || [A.2.1] LP_SCR  ||
        if s == "" || !strings.HasSuffix(s, ".sh") || strings.Contains(s, "/") {                                     // | || [A.2.1] CHK_SCR ||
            return fmt.Errorf("commands_ops validation failed: invalid script name %q", s)                           // | || [A.2.1] ERR_SCR ||
        }                                                                                                            // | || [A.2.1] END_SCR ||
    }                                                                                                                // | || [A.2.1] END_LPS ||
    return nil                                                                                                     // ==| || [A.2.1] PRB_OK  ||
}                                                                                                                    // | || [A.2.1] END_PRB ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Composite Ops Preflight) | Z=0 ASSERTIONS ]----------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Asserts ops calipers and conduit route containment hold prior to CLI subcommand dispatch.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps any corrupted conduit subpath or drifted count before any subprocess launches.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `VerifyCommandsOpsCalipers()` + `ProbeOpsSubcommandRoutes()` in `PreflightCommandsOps()`.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightCommandsOps`) ]--------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightCommandsOps runs non-destructive caliper and conduit route containment assertions.                       // | || [A.3.1] DOC_PF  ||
func PreflightCommandsOps() error {                                                                                  // | || [A.3.1] FN_PF   ||
    if !VerifyCommandsOpsCalipers() {                                                                                // | || [A.3.1] CHK_CAL ||
        return errors.New("commands_ops preflight failed: static calipers drifted")                                  // | || [A.3.1] ERR_CAL ||
    }                                                                                                                // | || [A.3.1] END_CAL ||
    return ProbeOpsSubcommandRoutes()                                                                              // ==| || [A.3.1] PF_OK   ||
}                                                                                                                    // | || [A.3.1] END_PF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exposes `CommandsOpsTriadGate()` routing +1 / 0 / -1 / NULL and maps `DAR_MAP 1..4` fault coords.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers and Block 5 readiness probes one unified quad-state gate with zero side effects.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Checks `PreflightCommandsOps()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`CommandsOpsTriadGate`) ]-------------------------------------------- | || [A.4.1] TRIAD_FN||
// CommandsOpsTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                           // | || [A.4.1] DOC_TG  ||
func CommandsOpsTriadGate(capVal uint32) StatusCode {                                                                // | || [A.4.1] FN_TG   ||
    if PreflightCommandsOps() != nil {                                                                               // | || [A.4.1] GATE_W  ||
        return StatusHalt                                                                                            // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < OpsFallbackMinCap || capVal > OpsMaxCap {                                                            // | || [A.4.1] CHK_BND ||
        return StatusRollback                                                                                        // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == OpsFallbackMinCap {                                                                                 // | || [A.4.1] CHK_AW  ||
        return StatusAwait                                                                                           // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return StatusProceed                                                                                           // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=ops_calipers | fix=restore O.3..O.4 Rev 5, 20 ops commands & corridor pins         | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=conduit_routes | fix=keep O.2 subpaths anchored cleanly inside Track 7             | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=ops_preflight | fix=repair O.2..O.4 pins before calling `runner.Execute`           | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=triad_bounds | fix=pass capacity inside [OpsFallbackMinCap ..= OpsMaxCap]          | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` verification/validation verdicts into a unified Block 4 Proof Sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, route containment & `-race` tests.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms all Track 7 ops and publishing paths stay intact before any tool runs.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs static Rev 5 calipers with `ProbeOpsSubcommandRoutes()` to prevent any     : || [A.6] INTERMED  ||
// ||   :   retired root `scripts/*` path from silently re-entering `omni` subcommand routing under `go test -race`.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under `go test -race` and locked   : || [A.6] ENGINE    ||
// ||   :   by `CommandsOpsTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.            : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_qa_bench | verify=calipers | validate=go_test_race          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ four_sections=true | self_audit=true | signal_triad=true | t4_tripwires=true | dar_cell=true : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING        | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | C.1 Readiness | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Witness & 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 PORT ]--------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]     : Readiness probes `IsCommandsOpsReady()` & `CommandsOpsStatus()` ("READY"/"UNAVAILABLE").   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / Makefile consumers.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `CommandsOpsModuleID` identity constant.                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING_MINT` until ALGO-02 mint).                     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsCommandsOpsReady()` and `CommandsOpsStatus()` gated directly by Block 4 preflight.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets unit suites and startup diagnostics confirm ops conduit invariants without side effects.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `PreflightCommandsOps()` cleanly and returns boolean readiness or canonical status string.    | || [C.1] DOC_HOW   ||
// IsCommandsOpsReady returns true when PreflightCommandsOps clears all invariants.                                  // | || [C.1] DOC_RDY   ||
func IsCommandsOpsReady() bool {                                                                                     // | || [C.1] FN_RDY    ||
    return PreflightCommandsOps() == nil                                                                             // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// CommandsOpsStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                 // | || [C.1] DOC_STS   ||
func CommandsOpsStatus() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsCommandsOpsReady() {                                                                                        // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `commands_ops.go`.                        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous error states across ops, `omniscaffold`, audits, Wi-Fi guard & Era TUI runs.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `ExitProceed`, `ExitRollback`, and `ExitUsage`.         | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( All 20 Track 7 ops, scaffold, audit, Wi-Fi & Era conduits pass with zero drift )     | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( `--dry-run` plan emitted cleanly or MIN-cap standby with zero disk/remote mutation ) | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing Go suite, scaffold/audit check, or unknown ops verb exits cleanly code 1 )   | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Static caliper or Track 7 conduit escape tripwire locks dispatch closed )            | || [C.2.1] POS_4   ||
// || | - batons   : runner.go | cmd/omni/main.go | tests/{functional,unit,system} | omnicode/Makefile | root Makefile  | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `CommandsOpsModuleID`.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 unit tests and audits.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | commands=20 | deps=0  | || [C.3] CARD      ||
// CommandsOpsModuleID publishes the canonical dot-separated module identity.                                        // | || [C.3] DOC_ID    ||
const CommandsOpsModuleID string = "omnicode.track7.infra.omni.runner.commands_ops"                                  // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps Track 7 ops, `omniscaffold`, audits, Wi-Fi guard & Era verbs clear and safe.     : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `IsCommandsOpsReady()` and `CommandsOpsStatus()` for health checks.      : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsCommandsOpsReady`, `CommandsOpsStatus` & 20 `Context` verbs.: || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All 20 Track 7 ops, scaffold, audit, Wi-Fi & Era conduits pass cleanly with zero drift.      : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run and MIN-cap fallback rest cleanly without mutating `.links/`, Drive, or systemd units. : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Failing self-test, Go race suite, scaffold check, or invalid verb exits cleanly code 1.     : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken ops calipers or conduit escape tripwire locks dispatch closed before execution.          : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal` from 2 Kings 20:20 + 1 Chronicles 17:4.             | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Psalms 105:27 (open:WEB) [C64.85[0--00]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "They performed miracles among them, and wonders in the land of Ham."                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
