// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Go Stdlib Intake, Pins & PODs     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Prov | O.4 Types/Card | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Go Library Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 library package (`internal/*.go` / `substrate/*.go`).              | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package omnitemplate` (zero orphan lines).    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go standard library imports (zero CGO, zero external URLs). | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Provenance   : Rev 5, width ladder, MIN/IDEAL/MAX envelope & 2-bit provenance tags. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     T4, Card & Proof    : `TemplateStatus`, `TemplateCfg`, `FlightCard` & `TemplateProofSheet` | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package omnitemplate` with GoDoc attached cleanly inside Block 2 (zero orphan preamble).  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments so Go compiler and doc tools parse package metadata reliably.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A indentation (`0` hard tabs) and plain `//` GoDoc lines before rails.          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package omnitemplate demonstrates Option A v0.2.0 Go 1.26 5-Block framing,                                        // | || [O.1] PKG_DOC1  ||
// immutable ABI/envelope pins, 2-bit provenance & zero-external-dep stdlib posture.                                 // | || [O.1] PKG_DOC2  ||
package omnitemplate                                                                                                 // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go's built-in standard library (`errors`, `runtime`).              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates third-party supply-chain drift and keeps `CGO_ENABLED=0` static binaries reproducible.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Forbids `import "C"` and dotted remote module paths across every Track 4/7 Go package.              | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library Import Block ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only Import List ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "runtime"                                                                                                        // | || [O.2] IMP_RT    ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Ladder, Envelope & Provenance Pins | Z=0 PINS ]------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, 16b..64b/8t..32t width ladder, MIN/IDEAL/MAX corridor, host OS/Arch & 2-bit prov tags. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates static compile-time axioms cleanly from Block 3 logic and Block 4 caliper checks.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyTemplateCalipers()` in Block 4.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Host & Provenance Constants ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Width Ladder, Envelope & Provenance Bits ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
// TemplateInterfaceRev locks the canonical OmniCode ABI revision across Go packages.                                // | || [O.3] DOC_REV   ||
const TemplateInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
// TemplateWordMinBits locks the survival minimum binary word width (16 bits).                                       // | || [O.3] DOC_WMIN  ||
const TemplateWordMinBits uint32 = 16                                                                                // | || [PIN] W_MIN=16  ||
// TemplateWordMaxBits locks the ceiling binary word width (64 bits).                                                // | || [O.3] DOC_WMAX  ||
const TemplateWordMaxBits uint32 = 64                                                                                // | || [PIN] W_MAX=64  ||
// TemplateTritMinLanes locks the survival minimum dual-rail trit count (8 trits = 16 bits).                         // | || [O.3] DOC_TMIN  ||
const TemplateTritMinLanes uint32 = 8                                                                                // | || [PIN] T_MIN=8   ||
// TemplateTritMaxLanes locks the ceiling dual-rail trit count (32 trits = 64 bits).                                 // | || [O.3] DOC_TMAX  ||
const TemplateTritMaxLanes uint32 = 32                                                                               // | || [PIN] T_MAX=32  ||
// TemplateFallbackMinCap is the bare-minimum rescue capacity floor (16).                                            // | || [O.3] DOC_MINC  ||
const TemplateFallbackMinCap uint32 = 16                                                                             // | || [PIN] MIN_CAP   ||
// TemplateIdealCap is the default balanced workstation capacity target (64).                                        // | || [O.3] DOC_IDLC  ||
const TemplateIdealCap uint32 = 64                                                                                   // | || [DFLT] IDEAL=64 ||
// TemplateMaxCap is the inclusive upper capacity ceiling (256).                                                     // | || [O.3] DOC_MAXC  ||
const TemplateMaxCap uint32 = 256                                                                                    // | || [PIN] MAX_CAP   ||
// TemplateBufferCap selects the active default capacity bounded to TemplateIdealCap.                                // | || [O.3] DOC_BUFC  ||
const TemplateBufferCap uint32 = TemplateIdealCap                                                                    // | || [DFLT] BUF_CAP  ||
// TemplateElasticTier selects MIN (0) vs IDEAL (1) fallback capacity behavior.                                      // | || [O.3] DOC_TIER  ||
const TemplateElasticTier uint8 = 1                                                                                  // | || [DFLT] TIER=1   ||
// TemplateHostOS reports the target operating system name supplied by Go runtime.                                   // | || [O.3] DOC_HOS   ||
const TemplateHostOS string = runtime.GOOS                                                                           // | || [HOST] OS       ||
// TemplateHostArch reports the target CPU architecture name supplied by Go runtime.                                 // | || [O.3] DOC_HARCH ||
const TemplateHostArch string = runtime.GOARCH                                                                       // | || [HOST] ARCH     ||
// TemplateProvFallback marks a field populated from elastic fallback defaults (0b01).                               // | || [O.3] DOC_PFB   ||
const TemplateProvFallback uint8 = 1                                                                                 // | || [PROV] FALLBACK ||
// TemplateProvExplicit marks a field supplied explicitly by the caller (0b10).                                      // | || [O.3] DOC_PEX   ||
const TemplateProvExplicit uint8 = 2                                                                                 // | || [PROV] EXPLICIT ||
// TemplateProvOverride marks a field resolved via external config override (0b11).                                  // | || [O.3] DOC_POV   ||
const TemplateProvOverride uint8 = 3                                                                               // ==| || [PROV] OVERRIDE ||
// TemplateErrOk marks a clean zero-error Track 7 diagnostic code (0).                                               // | || [O.3] DOC_E0    ||
const TemplateErrOk uint16 = 0                                                                                       // | || [ERR] OK=0      ||
// TemplateErrFault marks a recoverable validation or bounds fault [E-LANG-0302] (1).                                // | || [O.3] DOC_E1    ||
const TemplateErrFault uint16 = 1                                                                                    // | || [ERR] FAULT=1   ||
// TemplateErrTripwire marks a fail-closed preflight tripwire halt [E-LANG-0304] (2).                                // | || [O.3] DOC_E2    ||
const TemplateErrTripwire uint16 = 2                                                                               // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Domain Ontology, Quad-State T4 Type & Flight Card Struct | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TemplateStatus`, `TemplateCfg`, `TemplateFlightCard`, `DefaultTemplateCfg` & fault error.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Plain value structs mirror C/Rust POD contracts without heap indirection or hidden global state.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Signed `int8` T4 states (`+1/0/-1/-2`) pair 1:1 with Macro CPI- / Micro -SI flight-card telemetry.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Config Struct & Flight Card ([STD]) ]--------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Flight Card ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// TemplateStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) in Go.                                     // | || [O.4] DOC_ST    ||
type TemplateStatus int8                                                                                             // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // StatusProceed (+1:PROCEED) indicates nominal bounds and validation passed cleanly.                            // | || [O.4] ST_D1     ||
    StatusProceed TemplateStatus = 1                                                                               // ==| || [+1] PROCEED    ||
    // StatusAwait (0:AWAIT) indicates safe fallback or standing equilibrium is active.                              // | || [O.4] ST_D2     ||
    StatusAwait TemplateStatus = 0                                                                                   // | || [0] AWAIT       ||
    // StatusRollback (-1:ROLLBACK) indicates out-of-range input or recoverable fault caught.                        // | || [O.4] ST_D3     ||
    StatusRollback TemplateStatus = -1                                                                               // | || [-1] ROLLBACK   ||
    // StatusHalt (NULL:HALT) indicates an invariant tripwire tripped fail-closed (-2).                              // | || [O.4] ST_D4     ||
    StatusHalt TemplateStatus = -2                                                                                   // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// TemplateCfg holds ABI version and capacity settings in a plain value struct.                                      // | || [O.4] DOC_CF    ||
type TemplateCfg struct {                                                                                            // | || [O.4] CF_DEF    ||
    // VersionTag identifies the ABI revision (expected: TemplateInterfaceRev).                                      // | || [O.4] CF_FD1    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    // Flags holds the requested capacity or mode flags within MIN..MAX.                                             // | || [O.4] CF_FD2    ||
    Flags uint32                                                                                                     // | || [POD] FLAGS     ||
}                                                                                                                    // | || [POD] END_CF    ||
// TemplateFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry.                               // | || [O.4] DOC_FC    ||
// Populated once (1x) by Block 5 C.1 from Block 4 A.5 BuildTemplateProofSheet and gated                             // | || [O.4] DOC_FC2   ||
// by Block 5 C.4 CanCommitTemplate before any resolved config commits downstream.                                   // | || [O.4] DOC_FC3   ||
type TemplateFlightCard struct {                                                                                     // | || [O.4] FC_DEF    ||
    // Resolved holds the validated normalized configuration emitted by Block 3.                                     // | || [O.4] FC_F1     ||
    Resolved TemplateCfg                                                                                             // | || [POD] RESOLVED  ||
    // BatonMask records earned readiness bits (`0x01` when Block 4 triad clears).                                   // | || [O.4] FC_F2     ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    // DarCode stores 0 on clean pass or a non-zero fault class when rolled back/halted.                             // | || [O.4] FC_F3     ||
    DarCode uint32                                                                                                   // | || [POD] DAR       ||
    // MacroCPI tracks outer ground clarity (`+1`, `0`, `-1`, `-2`).                                                 // | || [O.4] FC_F4     ||
    MacroCPI int8                                                                                                    // | || [POD] MACRO     ||
    // MicroSI tracks inner package verdict (`+1`, `0`, `-1`, `-2`).                                                 // | || [O.4] FC_F5     ||
    MicroSI int8                                                                                                     // | || [POD] MICRO     ||
    // Provenance records whether inputs came from fallback (1) or explicit caller (2).                              // | || [O.4] FC_F6     ||
    Provenance uint8                                                                                                 // | || [POD] PROV      ||
    // Reserved stays 0 to preserve explicit struct alignment symmetry across targets.                               // | || [O.4] FC_F7     ||
    Reserved uint8                                                                                                   // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// TemplateProofSheet is a 16-byte value POD sealing Block 4 criteria & earned ladder baton.                         // | || [O.4] DOC_PS1   ||
// Synthesized once (1x) by BuildTemplateProofSheet in Block 4 A.5; EarnedBaton is non-zero                          // | || [O.4] DOC_PS2   ||
// strictly when Validity > 0 and T4Verdict >= StatusAwait (0).                                                      // | || [O.4] DOC_PS3   ||
type TemplateProofSheet struct {                                                                                     // | || [O.4] PS_DEF    ||
    // EarnedBaton is non-zero strictly when Validity > 0 and T4Verdict >= 0 (bytes 0..3).                           // | || [O.4] PS_F1     ||
    EarnedBaton uint32                                                                                               // | || [POD] PS_BATON  ||
    // CriteriaMask holds the 4-bit section pass bitmask (0x000F clean; bytes 4..5).                                 // | || [O.4] PS_F2     ||
    CriteriaMask uint16                                                                                              // | || [POD] PS_MASK   ||
    // EscalationCode maps faults to TemplateErrOk/Fault/Tripwire [E-LANG-0302..0304] (6..7).                        // | || [O.4] PS_F3     ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    // Sec1Verify records Section 1 Always-Pass caliper verdict (+1/-1/-2; byte 8).                                  // | || [O.4] PS_F4     ||
    Sec1Verify int8                                                                                                  // | || [POD] PS_SEC1   ||
    // Sec2Validate records Section 2 Never-Fail preflight verdict (+1/-1; byte 9).                                  // | || [O.4] PS_F5     ||
    Sec2Validate int8                                                                                                // | || [POD] PS_SEC2   ||
    // Sec3Triad records Section 3 Triad-Gate live verdict (+1/0/-1/-2; byte 10).                                    // | || [O.4] PS_F6     ||
    Sec3Triad int8                                                                                                   // | || [POD] PS_SEC3   ||
    // Sec4Emerge records Section 4 Emergence readiness verdict (+1/-1; byte 11).                                    // | || [O.4] PS_F7     ||
    Sec4Emerge int8                                                                                                  // | || [POD] PS_SEC4   ||
    // Validity records structural validity (+1 valid, -1 invalid, -2 halt; byte 12).                                // | || [O.4] PS_F8     ||
    Validity int8                                                                                                    // | || [POD] PS_VALID  ||
    // Soundness records runtime soundness (+1 full, 0 await, -1 fault; byte 13).                                    // | || [O.4] PS_F9     ||
    Soundness int8                                                                                                   // | || [POD] PS_SOUND  ||
    // T4Verdict holds the monotone meet across all four sections (+1/0/-1/-2; byte 14).                             // | || [O.4] PS_F10    ||
    T4Verdict int8                                                                                                   // | || [POD] PS_T4     ||
    // Reserved stays 0 to preserve explicit 16-byte alignment symmetry (byte 15).                                   // | || [O.4] PS_F11    ||
    Reserved uint8                                                                                                   // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// DefaultTemplateCfg returns a nominal TemplateCfg seeded with O.3 defaults.                                        // | || [O.4] DOC_DF    ||
//   Parameters: none (reads immutable Block 2 O.3 constants).                                                       // | || [O.4] DOC_DF2   ||
//   Returns: TemplateCfg with VersionTag=TemplateInterfaceRev and Flags=TemplateBufferCap.                          // | || [O.4] DOC_DF3   ||
//   Invariants: Pure zero-allocation value constructor; never panics.                                               // | || [O.4] DOC_DF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] if mutated outside MIN..MAX corridor.                             // | || [O.4] DOC_DF5   ||
func DefaultTemplateCfg() TemplateCfg {                                                                              // | || [O.4] FN_DF     ||
    return TemplateCfg{VersionTag: TemplateInterfaceRev, Flags: TemplateBufferCap}                                   // | || [O.4] DF_RET    ||
}                                                                                                                    // | || [O.4] DF_END    ||
// ErrTemplateFault marks a generic validation fault when returning standard Go errors.                              // | || [O.4] DOC_ERR   ||
var ErrTemplateFault = errors.New("template validation failed")                                                      // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Completes all package imports, safe limits & settings upfront before work starts.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks stdlib-only imports, provenance tags, T4 states, and Flight Card structs   : || [O.5] INTERMED  ||
// ||   :   cleanly inside Block 2 before Block 3 pure functions operate on caller configs.                             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 intake (`CGO_ENABLED=0`, 4-space Option A)    : || [O.5] ENGINE    ||
// ||   :   aligned 1:1 with C/Rust T4 discriminants (`+1/0/-1/-2`) and 2-bit provenance semantics.                     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=template_schema | subsections=4 | groups=4                                       : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
