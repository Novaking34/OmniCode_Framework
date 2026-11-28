// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | TRACK 7 WORKSPACE & ALIAS RESOLVER (Option A 143+1 LF = 144 B Go)     | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | TRACK 7 AUTONOMIC WORKSPACE ROOT, TRACK & DECOUPLED ALIAS RESOLVER (0-DEP GO 1.26) ]========+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/workspace/workspace.go | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track7.infra.omni.workspace                                                             | ||                 ||
// || | @group         track7.infra.omni                                                                                | ||                 ||
// || | @layer         Track 7 Layer 3 - Toolchain Workspace Discovery & Alias Nerve                                    | ||                 ||
// || | @archetype     operational | zero_dep_go_package                                                                | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | ||                 ||
// || | @role          Discover `omnicode/` Root, Track Directories, Host Compilers & Ephemeral `.aliases/` Symlinks    | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | ||                 ||
// || | @scale         O(D + T) over ancestor directory depth and local Track entries                                   | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:workspace zero_deps:true cgo:false                                  | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: OS filesystem & PATH | out: internal/runner + tests/unit                                     | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | ||                 ||
// || |                2. Strictly Go stdlib-only (zero external modules, zero CGO_ENABLED=1).                          | ||                 ||
// || |                3. Ephemeral `.aliases/` symlinks stay strictly inside gitignored `target/.aliases/`.            | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 58:12                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And they that shall be of thee shall build the old waste places: thou shalt raise up the foundations of    : ||                 ||
// ||   :   many generations; and thou shalt be called, The repairer of the breach, The restorer of paths to dwell in." : ||                 ||
// ||   :   [C77.87[0--+-]]                                                                                             : ||                 ||
// ||   : @scripture_web Deuteronomy 19:14                                                                              : || [WEB +1] LIGHT  ||
// ||   :   "You shall not remove your neighbor's landmark, which they of old time have set, in your inheritance which  : ||                 ||
// ||   :   you shall inherit, in the land that Yahweh your God gives you to possess it." [C22.74[-++-+]]               : ||                 ||
// ||   :   Coordinates: [C77.87[0--+-]] (Isaiah 58:12) | [C22.74[-++-+]] (Deuteronomy 19:14) dual-witness anchor       : ||                 ||
// ||   : @principle     Isolated aliases restore clean build paths without moving Track landmarks.                     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:35d43762e680fbc99091891e:cb200334e1d8fd3733704e0da599ba3d0c99b3cb0422292e      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Finds your OmniCode folder automatically from any terminal directory and creates     : || [M.8] HUMAN     ||
// ||   :     temporary colon-free shortcut links inside `target/.aliases/` so Ninja keeps cached builds fast.          : ||                 ||
// ||   :   For Systems Programmers & Architects: Implements non-coupling decoupled symlink aliases inside gitignored   : || [M.8] ENGINE    ||
// ||   :     `target/.aliases/`, validates safe names, and probes host compilers cleanly.                              : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PACKAGE IMPORTS, PINS & TYPES | [Z:+1] THRESHOLD   || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Imports | O.2 Status Constants | O.3 Pins | O.4 Corridor | O.5 Types | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// Package workspace discovers OmniCode roots, Tracks, tools, and ephemeral target aliases.                          // | || [O.1] DOC_PKG   ||
package workspace                                                                                                    // | || [O.1] PKG_DECL  ||
                                                                                                                     // | || [O.1] SPACER    ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.1] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "sort"                                                                                                           // | || [O.1] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.1] STD_CONV  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: T4 Status Sentinels & Error Definitions | Z=0 SENTINELS ]----------------------------------------------+ || [O.2] ERRORS    ||
// StatusCode models the Quad-State T4 operational ladder across workspace checks.                                   // | || [O.2] DOC_SC    ||
type StatusCode int8                                                                                                 // | || [O.2] TYPE_SC   ||
                                                                                                                     // | || [O.2] SPACER    ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    StatusHalt     StatusCode = -2                                                                                   // | || [O.2] HALT      ||
    StatusRollback StatusCode = -1                                                                                   // | || [O.2] ROLLBACK  ||
    StatusAwait    StatusCode = 0                                                                                    // | || [O.2] AWAIT     ||
    StatusProceed  StatusCode = 1                                                                                    // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] CONST_E   ||
                                                                                                                     // | || [O.2] SPACER_E  ||
var (                                                                                                                // | || [O.2] ERR_OPEN  ||
    ErrWorkspaceNotFound = errors.New("omnicode workspace root not found")                                           // | || [O.2] ERR_ROOT  ||
    ErrInvalidAlias      = errors.New("invalid colon-free alias identifier")                                         // | || [O.2] ERR_ALIAS ||
    ErrAliasUnsafe       = errors.New("alias path violates gitignored target containment")                           // | || [O.2] ERR_CONT  ||
)                                                                                                                    // | || [O.2] ERR_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    WorkspaceInterfaceRev uint32 = 5                                                                                 // | || [O.3] REV5      ||
    WorkspaceWordMinBits  uint32 = 16                                                                                // | || [O.3] BITS_MIN  ||
    WorkspaceWordMaxBits  uint32 = 64                                                                                // | || [O.3] BITS_MAX  ||
    WorkspaceTritMinLanes uint32 = 8                                                                                 // | || [O.3] TRIT_MIN  ||
    WorkspaceTritMaxLanes uint32 = 32                                                                                // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_B     ||
    WorkspaceFallbackMinCap uint32 = 16                                                                              // | || [O.4] MIN=16    ||
    WorkspaceIdealCap       uint32 = 64                                                                              // | || [O.4] IDEAL=64  ||
    WorkspaceMaxCap         uint32 = 256                                                                             // | || [O.4] MAX=256   ||
    WorkspaceBufferCap      uint32 = 64                                                                              // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Domain Types & Tool Probe Records | Z=0 TYPES ]--------------------------------------------------------+ || [O.5] TYPES     ||
// TrackDir describes a discovered Track directory inside the OmniCode workspace.                                    // | || [O.5] DOC_TD    ||
type TrackDir struct {                                                                                               // | || [O.5] TYPE_TD   ||
    Number  int                                                                                                      // | || [O.5] TD_NUM    ||
    ID      string                                                                                                   // | || [O.5] TD_ID     ||
    Alias   string                                                                                                   // | || [O.5] TD_ALIAS  ||
    Name    string                                                                                                   // | || [O.5] TD_NAME   ||
    DirName string                                                                                                   // | || [O.5] TD_DIR    ||
    AbsPath string                                                                                                   // | || [O.5] TD_ABS    ||
}                                                                                                                    // | || [O.5] TD_END    ||
                                                                                                                     // | || [O.5] SP_1      ||
// AliasStatus describes one ephemeral symlink state inside target/.aliases.                                         // | || [O.5] DOC_AS    ||
type AliasStatus struct {                                                                                            // | || [O.5] TYPE_AS   ||
    Alias      string                                                                                                // | || [O.5] AS_NAME   ||
    LinkPath   string                                                                                                // | || [O.5] AS_LINK   ||
    TargetPath string                                                                                                // | || [O.5] AS_TGT    ||
    Exists     bool                                                                                                  // | || [O.5] AS_EX     ||
    Valid      bool                                                                                                  // | || [O.5] AS_VAL    ||
}                                                                                                                    // | || [O.5] AS_END    ||
                                                                                                                     // | || [O.5] SP_2      ||
// HostTools summarizes external compiler and build tool paths resolved on PATH.                                     // | || [O.5] DOC_HT    ||
type HostTools struct {                                                                                              // | || [O.5] TYPE_HT   ||
    Go      string                                                                                                   // | || [O.5] HT_GO     ||
    Cargo   string                                                                                                   // | || [O.5] HT_CARGO  ||
    CMake   string                                                                                                   // | || [O.5] HT_CMAKE  ||
    Ninja   string                                                                                                   // | || [O.5] HT_NINJA  ||
    Sccache string                                                                                                   // | || [O.5] HT_SCC    ||
    Mold    string                                                                                                   // | || [O.5] HT_MOLD   ||
    GCC     string                                                                                                   // | || [O.5] HT_GCC    ||
    GXX     string                                                                                                   // | || [O.5] HT_GXX    ||
    Clang   string                                                                                                   // | || [O.5] HT_CLANG  ||
}                                                                                                                    // | || [O.5] HT_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5b: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, constants, and data structs upfront before code runs.        : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Isolates Static Hemisphere X contracts ahead of Block 3 logic.          : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture archetype=go_opening | wx_safe=true | zero_deps=true | cgo=false                              : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144                                          : || [O.6] POSTURE+  ||
// ||   : Equilibrium Confirmed: All pure Go stdlib imports, T4 sentinels, and domain structs locked at intake t = 0.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Workspace, Track & Alias Engine       | [Z:+1] BODY        || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Discovery | [B.2] Alias Engine | [B.3] Tool Probes | [B.4] WHY & Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Discovery      : `isWorkspaceCandidate`, `DiscoverRoot`, `DiscoverTracks`, `parseTrackDir`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Alias Engine   : `AliasesRoot`, `ValidateAliasName`, `EnsureAlias`, `InspectAliases`, Clean. | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Tool Probes    : `ProbeHostTools` inspecting PATH non-destructively via `exec.LookPath`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract : Body implementation notes + `@body_contract` yielding cleanly to Block 4.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Workspace Root & Track Directory Discovery | Z=0 DISCOVERY ]----------------------------------+ || [B.1] DISCOVERY ||
func isWorkspaceCandidate(dir string) bool {                                                                         // | || [B.1] FN_CAND   ||
    cargoCfg := filepath.Join(dir, ".cargo", "config.toml")                                                          // | || [B.1] CARGO_CHK ||
    if info, err := os.Stat(cargoCfg); err != nil || info.IsDir() {                                                  // | || [B.1] STAT_CFG  ||
        return false                                                                                                 // | || [B.1] NO_CFG    ||
    }                                                                                                                // | || [B.1] END_CFG   ||
    tracks, err := DiscoverTracks(dir)                                                                               // | || [B.1] TRK_CHK   ||
    return err == nil && len(tracks) > 0                                                                             // | || [B.1] CAND_OK   ||
}                                                                                                                    // | || [B.1] CAND_END  ||
                                                                                                                     // | || [B.1] SP_B1A    ||
// DiscoverRoot locates the `omnicode/` workspace root walking upward from startDir.                                 // | || [B.1] DOC_ROOT  ||
func DiscoverRoot(startDir string) (string, error) {                                                                 // | || [B.1] FN_ROOT   ||
    if strings.TrimSpace(startDir) == "" {                                                                           // | || [B.1] DEF_CWD   ||
        cwd, err := os.Getwd()                                                                                       // | || [B.1] GET_CWD   ||
        if err != nil {                                                                                              // | || [B.1] CWD_ERR   ||
            return "", err                                                                                           // | || [B.1] RET_CERR  ||
        }                                                                                                            // | || [B.1] END_CERR  ||
        startDir = cwd                                                                                               // | || [B.1] SET_START ||
    }                                                                                                                // | || [B.1] END_DEF   ||
    cur, err := filepath.Abs(startDir)                                                                               // | || [B.1] ABS_START ||
    if err != nil {                                                                                                  // | || [B.1] ABS_ERR   ||
        return "", err                                                                                               // | || [B.1] RET_AERR  ||
    }                                                                                                                // | || [B.1] END_AERR  ||
    for {                                                                                                            // | || [B.1] WALK_LP   ||
        if isWorkspaceCandidate(cur) {                                                                               // | || [B.1] HIT_CUR   ||
            return cur, nil                                                                                          // | || [B.1] RET_CUR   ||
        }                                                                                                            // | || [B.1] END_HC    ||
        nested := filepath.Join(cur, "omnicode")                                                                     // | || [B.1] NEST_PATH ||
        if isWorkspaceCandidate(nested) {                                                                            // | || [B.1] HIT_NEST  ||
            return nested, nil                                                                                       // | || [B.1] RET_NEST  ||
        }                                                                                                            // | || [B.1] END_HN    ||
        parent := filepath.Dir(cur)                                                                                  // | || [B.1] STEP_UP   ||
        if parent == cur {                                                                                           // | || [B.1] AT_TOP    ||
            break                                                                                                    // | || [B.1] BRK_TOP   ||
        }                                                                                                            // | || [B.1] END_TOP   ||
        cur = parent                                                                                                 // | || [B.1] NEXT_ANC  ||
    }                                                                                                                // | || [B.1] WALK_END  ||
    return "", ErrWorkspaceNotFound                                                                                  // | || [B.1] MISS_ROOT ||
}                                                                                                                    // | || [B.1] ROOT_END  ||
                                                                                                                     // | || [B.1] SP_B1B    ||
func parseTrackDirName(entry string, wsRoot string) (TrackDir, bool) {                                               // | || [B.1] FN_PARSE  ||
    const prefix = "<TRACK "                                                                                         // | || [B.1] T_PREFIX  ||
    if !strings.HasPrefix(entry, prefix) {                                                                           // | || [B.1] CHK_PRE   ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_PRE    ||
    }                                                                                                                // | || [B.1] END_PRE   ||
    rest := entry[len(prefix):]                                                                                      // | || [B.1] TRIM_PRE  ||
    closeIdx := strings.IndexByte(rest, '>')                                                                         // | || [B.1] FIND_GT   ||
    if closeIdx <= 0 {                                                                                               // | || [B.1] BAD_GT    ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_GT     ||
    }                                                                                                                // | || [B.1] END_GT    ||
    num, err := strconv.Atoi(strings.TrimSpace(rest[:closeIdx]))                                                     // | || [B.1] ATOI_NUM  ||
    if err != nil || num < 0 {                                                                                       // | || [B.1] BAD_NUM   ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_NUM    ||
    }                                                                                                                // | || [B.1] END_NUM   ||
    humanName := entry                                                                                               // | || [B.1] DEF_NAME  ||
    if lBrace := strings.IndexByte(rest, '{'); lBrace >= 0 {                                                         // | || [B.1] FIND_LB   ||
        if rBrace := strings.LastIndexByte(rest, '}'); rBrace > lBrace {                                             // | || [B.1] FIND_RB   ||
            humanName = rest[lBrace+1 : rBrace]                                                                      // | || [B.1] EXT_NAME  ||
        }                                                                                                            // | || [B.1] END_RB    ||
    }                                                                                                                // | || [B.1] END_LB    ||
    return TrackDir{                                                                                                 // | || [B.1] RET_TD    ||
        Number:  num,                                                                                                // | || [B.1] SET_NUM   ||
        ID:      fmt.Sprintf("t%d", num),                                                                            // | || [B.1] SET_ID    ||
        Alias:   fmt.Sprintf("track%d", num),                                                                        // | || [B.1] SET_AL    ||
        Name:    humanName,                                                                                          // | || [B.1] SET_NM    ||
        DirName: entry,                                                                                              // | || [B.1] SET_DIR   ||
        AbsPath: filepath.Join(wsRoot, entry),                                                                       // | || [B.1] SET_ABS   ||
    }, true                                                                                                          // | || [B.1] TD_TRUE   ||
}                                                                                                                    // | || [B.1] PARSE_END ||
                                                                                                                     // | || [B.1] SP_B1C    ||
// DiscoverTracks scans wsRoot for `<TRACK N> : {...}` directories ordered by track number.                          // | || [B.1] DOC_TRKS  ||
func DiscoverTracks(wsRoot string) ([]TrackDir, error) {                                                             // | || [B.1] FN_TRKS   ||
    entries, err := os.ReadDir(wsRoot)                                                                               // | || [B.1] READ_WS   ||
    if err != nil {                                                                                                  // | || [B.1] RD_ERR    ||
        return nil, err                                                                                              // | || [B.1] RET_RDERR ||
    }                                                                                                                // | || [B.1] END_RDE   ||
    var tracks []TrackDir                                                                                            // | || [B.1] SLICE_T   ||
    for _, ent := range entries {                                                                                    // | || [B.1] LOOP_ENT  ||
        if !ent.IsDir() {                                                                                            // | || [B.1] SKIP_FILE ||
            continue                                                                                                 // | || [B.1] CONT_ENT  ||
        }                                                                                                            // | || [B.1] END_DIR   ||
        if td, ok := parseTrackDirName(ent.Name(), wsRoot); ok {                                                     // | || [B.1] PARSE_ENT ||
            tracks = append(tracks, td)                                                                              // | || [B.1] ADD_TRK   ||
        }                                                                                                            // | || [B.1] END_PAR   ||
    }                                                                                                                // | || [B.1] LOOP_END  ||
    sort.Slice(tracks, func(i, j int) bool { return tracks[i].Number < tracks[j].Number })                           // | || [B.1] SORT_TRK  ||
    return tracks, nil                                                                                               // | || [B.1] RET_TRKS  ||
}                                                                                                                    // | || [B.1] TRKS_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Decoupled Ephemeral Alias Symlink Engine (`target/.aliases/`) | Z=0 ALIAS ]-----------------+ || [B.2] ALIAS_ENG ||
// AliasesRoot returns the gitignored `<wsRoot>/target/.aliases` directory path.                                     // | || [B.2] DOC_AROOT ||
func AliasesRoot(wsRoot string) string {                                                                             // | || [B.2] FN_AROOT  ||
    return filepath.Join(wsRoot, "target", ".aliases")                                                               // | || [B.2] RET_AROOT ||
}                                                                                                                    // | || [B.2] AROOT_END ||
                                                                                                                     // | || [B.2] SP_B2A    ||
// ValidateAliasName rejects empty strings, colons, separators, and traversal tokens.                                // | || [B.2] DOC_VAN   ||
func ValidateAliasName(aliasName string) error {                                                                     // | || [B.2] FN_VAN    ||
    if aliasName == "" || aliasName == "." || aliasName == ".." {                                                    // | || [B.2] CHK_EMP   ||
        return ErrInvalidAlias                                                                                       // | || [B.2] RET_EMP   ||
    }                                                                                                                // | || [B.2] END_EMP   ||
    if strings.ContainsAny(aliasName, ":/\\ \t\r\n") || strings.Contains(aliasName, "..") {                          // | || [B.2] CHK_BAD   ||
        return ErrInvalidAlias                                                                                       // | || [B.2] RET_BAD   ||
    }                                                                                                                // | || [B.2] END_BAD   ||
    return nil                                                                                                       // | || [B.2] VAN_OK    ||
}                                                                                                                    // | || [B.2] VAN_END   ||
                                                                                                                     // | || [B.2] SP_B2B    ||
func isContainedChild(rootDir string, childPath string) bool {                                                       // | || [B.2] FN_CONT   ||
    absRoot, err1 := filepath.Abs(rootDir)                                                                           // | || [B.2] ABS_R     ||
    absChild, err2 := filepath.Abs(childPath)                                                                        // | || [B.2] ABS_C     ||
    if err1 != nil || err2 != nil {                                                                                  // | || [B.2] CHK_ABSE  ||
        return false                                                                                                 // | || [B.2] RET_ABSE  ||
    }                                                                                                                // | || [B.2] END_ABSE  ||
    rel, err := filepath.Rel(absRoot, absChild)                                                                      // | || [B.2] REL_RC    ||
    sep := ".." + string(filepath.Separator)                                                                         // | || [B.2] SEP_PRE   ||
    if err != nil || rel == "." || rel == ".." || strings.HasPrefix(rel, sep) {                                      // | || [B.2] CHK_REL   ||
        return false                                                                                                 // | || [B.2] RET_REL   ||
    }                                                                                                                // | || [B.2] END_REL   ||
    return true                                                                                                      // | || [B.2] CONT_OK   ||
}                                                                                                                    // | || [B.2] CONT_END  ||
                                                                                                                     // | || [B.2] SP_B2C    ||
// EnsureAlias maintains an idempotent colon-free symlink inside gitignored target/.aliases/.                        // | || [B.2] DOC_ENS   ||
func EnsureAlias(wsRoot string, aliasName string, targetDir string) (string, error) {                                // | || [B.2] FN_ENS    ||
    if err := ValidateAliasName(aliasName); err != nil {                                                             // | || [B.2] CHK_VAN   ||
        return "", err                                                                                               // | || [B.2] RET_VAN   ||
    }                                                                                                                // | || [B.2] END_VAN   ||
    absTarget, err := filepath.Abs(targetDir)                                                                        // | || [B.2] ABS_TGT   ||
    if err != nil {                                                                                                  // | || [B.2] ERR_ATGT  ||
        return "", err                                                                                               // | || [B.2] RET_ATGT  ||
    }                                                                                                                // | || [B.2] END_ATGT  ||
    info, err := os.Stat(absTarget)                                                                                  // | || [B.2] STAT_TGT  ||
    if err != nil || !info.IsDir() {                                                                                 // | || [B.2] CHK_TDIR  ||
        return "", fmt.Errorf("alias target is not an existing directory: %s", absTarget)                            // | || [B.2] ERR_TDIR  ||
    }                                                                                                                // | || [B.2] END_TDIR  ||
    evalTarget, err := filepath.EvalSymlinks(absTarget)                                                              // | || [B.2] EVAL_TGT  ||
    if err != nil {                                                                                                  // | || [B.2] EV_FALL   ||
        evalTarget = absTarget                                                                                       // | || [B.2] SET_EV    ||
    }                                                                                                                // | || [B.2] END_EV    ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_AD    ||
    if err := os.MkdirAll(aliasesDir, 0o755); err != nil {                                                           // | || [B.2] MK_AD     ||
        return "", err                                                                                               // | || [B.2] ERR_MKAD  ||
    }                                                                                                                // | || [B.2] END_MKAD  ||
    linkPath := filepath.Join(aliasesDir, aliasName)                                                                 // | || [B.2] LNK_PATH  ||
    if !isContainedChild(aliasesDir, linkPath) {                                                                     // | || [B.2] CHK_CONT  ||
        return "", ErrAliasUnsafe                                                                                    // | || [B.2] RET_SAFE  ||
    }                                                                                                                // | || [B.2] END_SAFE  ||
    if st, err := os.Lstat(linkPath); err == nil {                                                                   // | || [B.2] LSTAT_LN  ||
        if st.Mode()&os.ModeSymlink == 0 {                                                                           // | || [B.2] NOT_SYM   ||
            return "", fmt.Errorf("refusing to overwrite non-symlink alias entry: %s", linkPath)                     // | || [B.2] ERR_NSYM  ||
        }                                                                                                            // | || [B.2] END_NSYM  ||
        if resolved, err := filepath.EvalSymlinks(linkPath); err == nil && resolved == evalTarget {                  // | || [B.2] IDEM_CHK  ||
            return linkPath, nil                                                                                     // | || [B.2] IDEM_HIT  ||
        }                                                                                                            // | || [B.2] END_IDEM  ||
        if err := os.Remove(linkPath); err != nil {                                                                  // | || [B.2] RM_STALE  ||
            return "", err                                                                                           // | || [B.2] ERR_RMST  ||
        }                                                                                                            // | || [B.2] END_RMST  ||
    }                                                                                                                // | || [B.2] END_LST   ||
    relTarget, err := filepath.Rel(aliasesDir, absTarget)                                                            // | || [B.2] REL_TGT   ||
    if err != nil {                                                                                                  // | || [B.2] REL_FALL  ||
        relTarget = absTarget                                                                                        // | || [B.2] ABS_FALL  ||
    }                                                                                                                // | || [B.2] END_RFALL ||
    if err := os.Symlink(relTarget, linkPath); err != nil {                                                          // | || [B.2] DO_SYM    ||
        return "", err                                                                                               // | || [B.2] ERR_SYM   ||
    }                                                                                                                // | || [B.2] END_SYM   ||
    return linkPath, nil                                                                                             // | || [B.2] ENS_OK    ||
}                                                                                                                    // | || [B.2] ENS_END   ||
                                                                                                                     // | || [B.2] SP_B2D    ||
// InspectAliases lists current symlink aliases inside target/.aliases without mutating disk.                        // | || [B.2] DOC_INSP  ||
func InspectAliases(wsRoot string) ([]AliasStatus, error) {                                                          // | || [B.2] FN_INSP   ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_ADIR  ||
    entries, err := os.ReadDir(aliasesDir)                                                                           // | || [B.2] RD_ADIR   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_NOAD  ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.2] NO_ADIR   ||
            return nil, nil                                                                                          // | || [B.2] EMPTY_AS  ||
        }                                                                                                            // | || [B.2] END_NOAD  ||
        return nil, err                                                                                              // | || [B.2] ERR_ADIR  ||
    }                                                                                                                // | || [B.2] END_RDER  ||
    var out []AliasStatus                                                                                            // | || [B.2] OUT_AS    ||
    for _, ent := range entries {                                                                                    // | || [B.2] LOOP_AS   ||
        lp := filepath.Join(aliasesDir, ent.Name())                                                                  // | || [B.2] AS_LP     ||
        rawTgt, _ := os.Readlink(lp)                                                                                 // | || [B.2] RDLNK     ||
        resolved, evalErr := filepath.EvalSymlinks(lp)                                                               // | || [B.2] EV_LP     ||
        info, statErr := os.Stat(lp)                                                                                 // | || [B.2] STAT_LP   ||
        valid := evalErr == nil && statErr == nil && info.IsDir()                                                    // | || [B.2] VAL_LP    ||
        tgt := rawTgt                                                                                                // | || [B.2] SET_TP    ||
        if valid {                                                                                                   // | || [B.2] IF_VAL    ||
            tgt = resolved                                                                                           // | || [B.2] SET_RES   ||
        }                                                                                                            // | || [B.2] END_VAL   ||
        out = append(out, AliasStatus{                                                                               // | || [B.2] APP_AS    ||
            Alias:      ent.Name(),                                                                                  // | || [B.2] AS_F1     ||
            LinkPath:   lp,                                                                                          // | || [B.2] AS_F2     ||
            TargetPath: tgt,                                                                                         // | || [B.2] AS_F3     ||
            Exists:     true,                                                                                        // | || [B.2] AS_F4     ||
            Valid:      valid,                                                                                       // | || [B.2] AS_F5     ||
        })                                                                                                           // | || [B.2] APP_END   ||
    }                                                                                                                // | || [B.2] LOOP_ASE  ||
    sort.Slice(out, func(i, j int) bool { return out[i].Alias < out[j].Alias })                                      // | || [B.2] SORT_AS   ||
    return out, nil                                                                                                  // | || [B.2] RET_AS    ||
}                                                                                                                    // | || [B.2] INSP_END  ||
                                                                                                                     // | || [B.2] SP_B2E    ||
// CleanAliases removes symlink entries strictly inside `<wsRoot>/target/.aliases`.                                  // | || [B.2] DOC_CLN   ||
func CleanAliases(wsRoot string) (int, error) {                                                                      // | || [B.2] FN_CLN    ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_CAD   ||
    entries, err := os.ReadDir(aliasesDir)                                                                           // | || [B.2] RD_CAD    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_NCAD  ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.2] NO_CAD    ||
            return 0, nil                                                                                            // | || [B.2] ZERO_CAD  ||
        }                                                                                                            // | || [B.2] END_NCAD  ||
        return 0, err                                                                                                // | || [B.2] ERR_CAD   ||
    }                                                                                                                // | || [B.2] END_RCAD  ||
    removed := 0                                                                                                     // | || [B.2] CNT_RM    ||
    for _, ent := range entries {                                                                                    // | || [B.2] LOOP_RM   ||
        lp := filepath.Join(aliasesDir, ent.Name())                                                                  // | || [B.2] RM_LP     ||
        if !isContainedChild(aliasesDir, lp) {                                                                       // | || [B.2] GUARD_RM  ||
            return removed, ErrAliasUnsafe                                                                           // | || [B.2] RET_GRD   ||
        }                                                                                                            // | || [B.2] END_GRD   ||
        st, err := os.Lstat(lp)                                                                                      // | || [B.2] LST_RM    ||
        if err != nil || st.Mode()&os.ModeSymlink == 0 {                                                             // | || [B.2] SKIP_DIR  ||
            continue                                                                                                 // | || [B.2] CONT_RM   ||
        }                                                                                                            // | || [B.2] END_SKIP  ||
        if err := os.Remove(lp); err != nil {                                                                        // | || [B.2] DO_RM     ||
            return removed, err                                                                                      // | || [B.2] ERR_DORM  ||
        }                                                                                                            // | || [B.2] END_DORM  ||
        removed++                                                                                                    // | || [B.2] INC_RM    ||
    }                                                                                                                // | || [B.2] LOOP_RME  ||
    return removed, nil                                                                                              // | || [B.2] RET_RM    ||
}                                                                                                                    // | || [B.2] CLN_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: <Triangle> Non-Destructive Host Toolchain Probes | Z=0 PROBES ]----------------------------------------+ || [B.3] PROBES    ||
func lookupBin(name string) string {                                                                                 // | || [B.3] FN_LOOK   ||
    if p, err := exec.LookPath(name); err == nil {                                                                   // | || [B.3] HIT_BIN   ||
        return p                                                                                                     // | || [B.3] RET_BIN   ||
    }                                                                                                                // | || [B.3] END_HIT   ||
    return ""                                                                                                        // | || [B.3] MISS_BIN  ||
}                                                                                                                    // | || [B.3] LOOK_END  ||
                                                                                                                     // | || [B.3] SP_B3A    ||
// ProbeHostTools locates host Go, Rust, CMake, Ninja, sccache, mold, and C/C++ compilers.                           // | || [B.3] DOC_PHT   ||
func ProbeHostTools() HostTools {                                                                                    // | || [B.3] FN_PHT    ||
    return HostTools{                                                                                                // | || [B.3] RET_HT    ||
        Go:      lookupBin("go"),                                                                                    // | || [B.3] SET_GO    ||
        Cargo:   lookupBin("cargo"),                                                                                 // | || [B.3] SET_CRG   ||
        CMake:   lookupBin("cmake"),                                                                                 // | || [B.3] SET_CMK   ||
        Ninja:   lookupBin("ninja"),                                                                                 // | || [B.3] SET_NIN   ||
        Sccache: lookupBin("sccache"),                                                                               // | || [B.3] SET_SCC   ||
        Mold:    lookupBin("mold"),                                                                                  // | || [B.3] SET_MLD   ||
        GCC:     lookupBin("gcc"),                                                                                   // | || [B.3] SET_GCC   ||
        GXX:     lookupBin("g++"),                                                                                   // | || [B.3] SET_GXX   ||
        Clang:   lookupBin("clang"),                                                                                 // | || [B.3] SET_CLG   ||
    }                                                                                                                // | || [B.3] END_HT    ||
}                                                                                                                    // | || [B.3] PHT_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Finds workspace folders and maintains safe colon-free build links in one module.       : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Keeps all alias mutations idempotent and symlink-only inside gitignored : || [B.4] ENGINE    ||
// ||   :   `target/.aliases/`, decoupling Ninja paths without modifying tracked source directories.                    : ||                 ||
// ||   : @body_contract archetype=operational|cgo=false|zero_deps=true|no_leak=true                                    : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cell-Level DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Const Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Test Bench Spec    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Calipers        : `VerifyWorkspaceCalipers()` checks Rev 5, trit/bit ladder & MIN..MAX.      | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Self-Audit      : `WorkspaceBoundsProbe()` + `PreflightWorkspace()` pure memory audit.       | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Signal Triad    : `WorkspaceTriadGate()` returns +1:PROCEED | 0:AWAIT | -1:ROLLBACK | HALT.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Test Spec       : `tests/unit/omni_test.go` (`go test -race`) & `@audit_contract`.           | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification | Z=0 CALIBERS ]-----------------------------------------+ || [A.1] PINS      ||
// VerifyWorkspaceCalipers checks immutable O.3..O.4 revision, bit/trit symmetry, and bounds.                        // | || [A.1] DOC_CAL   ||
func VerifyWorkspaceCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return WorkspaceInterfaceRev == 5 &&                                                                             // | || [A.1] REV_PIN   ||
        (WorkspaceWordMinBits/2) == WorkspaceTritMinLanes &&                                                         // | || [A.1] LAD_MIN   ||
        (WorkspaceTritMaxLanes*2) == WorkspaceWordMaxBits &&                                                         // | || [A.1] LAD_MAX   ||
        WorkspaceFallbackMinCap > 0 &&                                                                               // | || [A.1] ENV_NZ    ||
        WorkspaceFallbackMinCap <= WorkspaceIdealCap &&                                                              // | || [A.1] ENV_MID   ||
        WorkspaceIdealCap <= WorkspaceMaxCap &&                                                                      // | || [A.1] ENV_HI    ||
        WorkspaceBufferCap >= WorkspaceFallbackMinCap &&                                                             // | || [A.1] CORR_MIN  ||
        WorkspaceBufferCap <= WorkspaceMaxCap                                                                      // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive In-Memory Workspace Self-Audit | Z=0 RUNTIME PROBE ]------------------------+ || [A.2] AUDIT     ||
// WorkspaceBoundsProbe checks capVal against [WorkspaceFallbackMinCap ..= WorkspaceMaxCap].                         // | || [A.2] DOC_BP    ||
func WorkspaceBoundsProbe(capVal uint32) StatusCode {                                                                // | || [A.2] FN_BP     ||
    if capVal < WorkspaceFallbackMinCap || capVal > WorkspaceMaxCap {                                                // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BP_END    ||
                                                                                                                     // | || [A.2] SP_A2     ||
// PreflightWorkspace validates calipers, track-name parsing, and alias sanitization in memory.                      // | || [A.2] DOC_PF    ||
func PreflightWorkspace() error {                                                                                    // | || [A.2] FN_PF     ||
    if !VerifyWorkspaceCalipers() {                                                                                  // | || [A.2] CAL_CHK   ||
        return errors.New("workspace preflight failed: static caliper bounds drifted")                               // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_END   ||
    td, ok := parseTrackDirName("<TRACK 0> : {Silicon, Boot & Hardware Probes}", "/tmp/ws")                          // | || [A.2] PAR_OK    ||
    if !ok || td.ID != "t0" || td.Alias != "track0" {                                                                // | || [A.2] CHK_PAR   ||
        return errors.New("workspace preflight failed: track dir parser drifted")                                    // | || [A.2] ERR_PAR   ||
    }                                                                                                                // | || [A.2] END_PAR   ||
    if ValidateAliasName("track0") != nil || ValidateAliasName("bad:0") == nil ||                                    // | || [A.2] CHK_VAN   ||
        ValidateAliasName("../escape") == nil {                                                                      // | || [A.2] CHK_TRV   ||
        return errors.New("workspace preflight failed: alias sanitizer drifted")                                     // | || [A.2] ERR_VAN   ||
    }                                                                                                                // | || [A.2] END_VAN   ||
    return nil                                                                                                     // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// WorkspaceTriadGate gates Block 5 execution through preflight tripwires and corridor bounds.                       // | || [A.3] DOC_TG    ||
func WorkspaceTriadGate(capVal uint32) StatusCode {                                                                  // | || [A.3] FN_TG     ||
    if PreflightWorkspace() != nil {                                                                                 // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] RET_HALT  ||
    }                                                                                                                // | || [A.3] END_WIRE  ||
    if WorkspaceBoundsProbe(capVal) != StatusProceed {                                                               // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] RET_RBK   ||
    }                                                                                                                // | || [A.3] END_THW   ||
    if capVal == WorkspaceFallbackMinCap {                                                                           // | || [A.3] AWAIT_CHK ||
        return StatusAwait                                                                                           // | || [A.3] RET_AWAIT ||
    }                                                                                                                // | || [A.3] END_AW    ||
    return StatusProceed                                                                                           // ==| || [A.3] RET_PRO   ||
}                                                                                                                    // | || [A.3] TG_END    ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on valid input or Await (0) on nominal fallback state.       : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects out-of-corridor capacity or bad input cleanly with Rollback (-1).         : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : Static caliper or Preflight failure traps closed cleanly with Halt (-2).          : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Spec & @audit_contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms path discovery and alias safety in memory without creating stray files.       : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Gates Workspace operations behind non-destructive preflight checks.     : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=go_qa_bench|verify=calipers|validate=go_test_race                                   : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ non_destructive=true|no_leak=true                                                            : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, READINESS & 3RD KEY | AUDIT --> CLOSING         | [Z:+1] CLOSE           || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] Readiness | [C.3] T4 Switch | [C.4] Seal | [C.5] 3rd Key            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]---------------------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Workspace Snapshot : `DiscoverWorkspaceSnapshot()` gated by `WorkspaceTriadGate`.                | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness Probe & Status  : `IsWorkspaceReady()`, `WorkspaceStatus()` ("READY" / "UNAVAILABLE").        | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch      : +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & downstream consumers.      | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Seal & WHY      : `WorkspaceModuleID` + Dual WHY + honest `@closing_contract`.                | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key           : Derived `@scripture_third_key` sealed inside Sanctuary.                     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Audited Workspace Snapshot Execution Port | Z=0 EXEC ]------------------------------------------+ || [C.1] EXEC      ||
// DiscoverWorkspaceSnapshot validates preflight gates before returning workspace root and tracks.                   // | || [C.1] DOC_EX    ||
func DiscoverWorkspaceSnapshot(startDir string) (string, []TrackDir, error) {                                        // | || [C.1] FN_EX     ||
    st := WorkspaceTriadGate(WorkspaceIdealCap)                                                                      // | || [C.1] EX_GATE   ||
    if st != StatusProceed && st != StatusAwait {                                                                    // | || [C.1] CHK_ST    ||
        return "", nil, ErrWorkspaceNotFound                                                                         // | || [C.1] RET_STERR ||
    }                                                                                                                // | || [C.1] END_CHK   ||
    root, err := DiscoverRoot(startDir)                                                                              // | || [C.1] CALL_ROOT ||
    if err != nil {                                                                                                  // | || [C.1] CHK_RERR  ||
        return "", nil, err                                                                                          // | || [C.1] RET_RERR  ||
    }                                                                                                                // | || [C.1] END_RERR  ||
    tracks, err := DiscoverTracks(root)                                                                              // | || [C.1] CALL_TRK  ||
    return root, tracks, err                                                                                         // | || [C.1] RET_SNAP  ||
}                                                                                                                    // | || [C.1] EX_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsWorkspaceReady returns true when PreflightWorkspace() passes without errors.                                    // | || [C.2] DOC_RDY   ||
func IsWorkspaceReady() bool {                                                                                       // | || [C.2] FN_RDY    ||
    return PreflightWorkspace() == nil                                                                               // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] RDY_END   ||
                                                                                                                     // | || [C.2] SP_C2     ||
// WorkspaceStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                   // | || [C.2] DOC_STS   ||
func WorkspaceStatus() string {                                                                                      // | || [C.2] FN_STS    ||
    if IsWorkspaceReady() {                                                                                          // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Root & Track dirs discovered; decoupled alias validated inside target/.aliases/ )   | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Healthy MIN-cap fallback waiting on host tool discovery )                           | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Invalid colon/traversal alias name or missing workspace root caught )               | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper drift or unsafe alias containment fault traps closed )               | || [C.3] POS_4     ||
// || | - batons   : internal/runner | cmd/omni | tests/unit/omni_test.go                                               | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// WorkspaceModuleID publishes the canonical dot-separated workspace package ID.                                     // | || [C.4] DOC_ID    ||
const WorkspaceModuleID string = "omnicode.track7.infra.omni.workspace"                                              // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Exposes readiness checks and snapshots safely once Block 4 passes self-audit.          : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Publishes `IsWorkspaceReady`, `WorkspaceStatus`, ID & zero-dep guarantees: || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Jeremiah 50:37 (open:WEB) [C83.38[-00-+]]                                                : || [C.5] THIRD_REF ||
// ||   :   "A sword is on their horses, and on their chariots, and on all the mixed people                             : || [C.5] THIRD_TXT ||
// ||   :   who are in the midst of her; and they shall become as women: a sword is on her                              : || [C.5] THIRD_TX2 ||
// ||   :   treasures, and they shall be robbed."                                                                       : || [C.5] THIRD_TX3 ||
// ||   :   Triadic origin: [C77.87[0--+-]] + [C22.75[-++0-]] -> [C83.38[-00-+]]                                        : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
