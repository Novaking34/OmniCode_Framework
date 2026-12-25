// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Zero-Dep Go Module Manifest       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Module Path | O.2 Go Version | O.3 Zero-Dep Wall | O.4 Posture | O.5..O.6       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Module Manifest Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.gomod : Sovereign zero-external-dep `go.mod` manifest (`0` require, `0` replace, Go 1.26).| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Identity : Canonical `module omnicode.local/...` path (zero remote download host).  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Go Toolchain Pin: Minimum `go 1.26` floor enforced by Track 7 `language_policies.toml`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Zero-Dep Wall   : Forbids `require`, `replace`, `retract` & `go.sum` supply-chain drift.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Build Posture   : Locks offline `CGO_ENABLED=0` static build & `0` hard-tab framing.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience/Gt : Everyday/Intermediate/Systems model + verified `@intake_posture`.        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Canonical Go Module Path Anchor | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] MODULE    ||
// || | DOC: WHAT - Declares the canonical local Go module namespace (`module omnicode.local/trackN/omnitemplate`).     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps internal package imports offline-resolvable without requiring GitHub or proxy lookups.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Single active `module` directive placed inside Block 2 so zero active statements leak into Block 1. | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Module Path Declaration ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.1.1] MOD_DECL||
// || | - - [ Group O.1.1.a: Offline Module Namespace ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
module omnicode.local/trackN/omnitemplate                                                                            // | || [O.1] MOD_PATH  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Minimum Go Toolchain Floor | Z=0 TOOLCHAIN ]-----------------------------------------------------------+ || [O.2] GO_VER    ||
// || | DOC: WHAT - Pins the minimum Go compiler release (`go 1.26`) enforced across every OmniCode Go module.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Aligns Track 4 FaithNet, Track 7 `infra/omni`, and `.agents/tools/cpi-si` on one stdlib floor.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Verified natively by `omnicheck go` against `go_min_version = "1.26"` in `language_policies.toml`.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Active Go Version Directive ([MIN/REQ]) ]---------------------------------------------------------- | || [O.2.1] VER_PIN ||
// || | - - [ Group O.2.1.a: Toolchain Version Floor ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
go 1.26                                                                                                            // ==| || [PIN] GO_1_26   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Zero-External-Dependency Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [REQ] O.3 WALL  ||
// || | DOC: WHAT - Certifies that zero third-party `require` or `replace` directives exist anywhere in this manifest.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees offline builds, deterministic static binaries, and zero external CVE surface.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pure comment firewall enforced statically by `audit_go_mod_content_scoped` (`go_max_external=0`).   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Zero-External-Dep Policy Summary ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] ZERO_DEP||
// || | - - [ Group O.3.1.a: Stdlib-Only Supply-Chain Lock ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// || | policy.external_deps : 0 (stdlib-only; `go.sum` MUST NOT be generated or committed)                             | || [O.3] NO_DEPS   ||
// || | policy.directives    : `module` + `go 1.26` ONLY (zero `require`, zero `replace`, zero `exclude`)               | || [O.3] NO_REQ    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Offline Static Build & Hygiene Posture | Z=0 POSTURE ]-------------------------------------------------+ || [O.4] POSTURE   ||
// || | DOC: WHAT - Locks `CGO_ENABLED=0`, `GOPROXY=off`, 7-bit ASCII, Unix LF, and 4-space (`0` hard-tab) framing.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents accidental C toolchain coupling or hidden network downloads during `go build`/`go test`.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Honored across local workstations, Antigravity Remote sandboxes, and offline air-gapped builds.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Reproducible Offline Build Constraints ([STD]) ]--------------------------------------------------- | || [O.4.1] OFFLINE ||
// || | - - [ Group O.4.1.a: CGO, Proxy & Framing Boundaries ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// || | build.env            : CGO_ENABLED=0 | GOPROXY=off | GOSUMDB=off                                                | || [O.4] ENV_PIN   ||
// || | framing.hygiene      : 7-bit ASCII | Unix LF | 0 hard tabs | Option A 143+1 LF = 144 B                          | || [O.4] HYG_PIN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Names this Go project and locks Go 1.26 without downloading a single outside library.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Places `module` and `go 1.26` cleanly inside Block 2 while forbidding `require`  : || [O.5] INTERMED  ||
// ||   :   and `replace` clauses so every build stays 100% stdlib-only and offline-safe.                               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-tab, zero-dep `go.mod` intake manifest verified natively by        : || [O.5] ENGINE    ||
// ||   :   `omnicheck go` (`is_go_mod_target`) across both BlockUnit templates and WholeFile `go.mod` manifests.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.gomod | wx_safe=true | zero_deps=true | cgo=false | python=false             : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=4                                       : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
