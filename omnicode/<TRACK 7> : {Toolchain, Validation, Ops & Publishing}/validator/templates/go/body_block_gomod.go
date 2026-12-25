// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Go Module Package Topology & Seams        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Package Tree | [B.2] Stdlib Budget | [B.3] Seams | [B.4] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Module Topology (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [class] go_body.gomod : Pure manifest documentation of internal packages & zero-dep Go stdlib boundaries.     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Package Layout  : Maps `cmd/` entrypoints, `internal/common/` leaf, and sibling packages.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Stdlib Budget   : Declares allowed Go 1.26 stdlib slices (`os`, `flag`, `context`, `sync`).  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Track Seams     : Pins upstream rules/schemas and downstream binary / `-race` test targets.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY: Pure data-contract manifest boundary with zero `require`/`replace` drift.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Internal Downward-DAG Package Layout | Z=0 TOPOLOGY ]-----------------------------------------+ || [B.1] TOPOLOGY  ||
// || | DOC: WHAT - Documents the exact downward-DAG package layout anchored by this `go.mod` module root.              | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents circular Go package imports and keeps shared utilities inside `internal/common/`.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Comment-only manifest contract so `go.mod` stays valid to the Go toolchain with zero syntax clutter.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Downward Package Layers ([MIN/REQ]) ]-------------------------------------------------------------- | || [B.1.1] PKGS    ||
// || | - - [ Group B.1.1.a: Foundation, Internal Engines & CLI Entrypoints ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// || | layer.foundation : internal/common/ (T4 verdicts, bounded exec timeouts, path hygiene, SHA-256 helpers)         | || [B.1] LAYER_0   ||
// || | layer.engines    : internal/<domain>/ (pure Go packages depending strictly downward on internal/common)         | || [B.1] LAYER_1   ||
// || | layer.binaries   : cmd/<tool>/main.go (thin flag.NewFlagSet CLI entrypoints calling internal engines)           | || [B.1] LAYER_2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Go 1.26 Standard Library Surface Budget | Z=0 STDLIB ]--------------------------------------+ || [B.2] STDLIB    ||
// || | DOC: WHAT - Inventories the approved Go standard-library packages used across this module (`0` external deps).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Makes every OS, process, and crypto touchpoint reviewable from one manifest before inspecting code. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Enforced alongside `go list -deps ./...` in Block 4 so zero third-party packages sneak into imports.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Approved Standard Library Categories ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] BUDGET  ||
// || | - - [ Group B.2.1.a: Core, Process & Testing Stdlib Packages ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// || | stdlib.core      : context, crypto/sha256, encoding/json, errors, flag, fmt, io, os, path/filepath, strings     | || [B.2] STD_CORE  ||
// || | stdlib.runtime   : os/exec, runtime, sort, sync, syscall, time, testing                                         | || [B.2] STD_RT    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Cross-Track Build & Verification Seams | Z=0 SEAMS ]------------------------------------------+ || [B.3] SEAMS     ||
// || | DOC: WHAT - Declares upstream Track rules/schemas consumed and downstream binaries/tests produced by this mod.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps root `Makefile`, `omnicode/Makefile`, and `omnicheck` aligned on exact Go module boundaries.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure descriptive manifest entries paired with live `go vet` / `go build` / `-race` gates in Block 4.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Upstream Inputs & Downstream Build Outputs ([STD]) ]----------------------------------------------- | || [B.3.1] IO_SEAMS||
// || | - - [ Group B.3.1.a: Module Seam Wiring ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
// || | seam.upstream    : Track 7 validator/rules/language_policies/language_policies.toml (`go_min_version=1.26`)     | || [B.3] SEAM_UP   ||
// || | seam.downstream  : CGO_ENABLED=0 static CLI binaries + 4-section `go test -count=1 -race ./...` suites          | || [B.3] SEAM_DN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Shows every folder inside this Go project and confirms zero third-party packages.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Documents the downward package hierarchy, stdlib budget, and Track seams inside  : || [B.4] INTERMED  ||
// ||   :   pure `//` comments so `go.mod` remains 100% valid to `go vet`, `go build`, and `go test`.                   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.gomod` data contract locking acyclic package layers   : || [B.4] ENGINE    ||
// ||   :   and `CGO_ENABLED=0` stdlib posture ahead of Block 4 verification gates.                                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.gomod | archetype=data_contract | subsystems=3 | zero_deps=true | cgo=false      : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=3 | groups=3          : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
