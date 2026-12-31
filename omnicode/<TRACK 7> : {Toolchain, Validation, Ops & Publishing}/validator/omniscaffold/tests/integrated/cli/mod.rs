// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-3 Integrated: cli/ (`0x02`)        | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-3 CLI integration probe & laws.      | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/integrated/cli/mod.rs                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.integrated.cli                                      | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-3 Integration Probe (`cli->stamp->inspect->audit`, `0x02`)     | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Probe Seams ([MIN/REQ]) ]----------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold` Tier-3 CLI Workflow Integration)             | || [M.4] SYSTEM    ||
// || | @role          Prove End-to-End CLI `list -> show -> stamp -> inspect -> self-audit` + Era MCP Flags (`0x02`)   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-3 Integration Probe)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(V) multi-command CLI roundtrip inside RAII temp workdir with quarantine & JSON checks          | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (verb) | IDEAL=8 (CLI verbs) | MAX=0x02 Stage-3 Bit                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/integrated/main.rs | tests: cli + stamp + blocks + lib::run_self_audit             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Proves Era MCP `stamp --family <f> --block 1` and `--out .env` `exit 2` quarantine refusal.   | || [M.6] INVAR 2   ||
// || |                3. Emits `ScaffoldFilterReceipt` (`earned_baton = 0x02`) cleanly into `integrated/main.rs`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 4:2                                                                                        : || [Z:-1] KJV (0)  ||
// ||   :   "If we assay to commune with thee, wilt thou be grieved? but who can withhold himself from speaking?"       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Acts 16:7                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "When they had come opposite Mysia, they tried to go into Bithynia, but the Spirit didn't allow them."      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C53.53[-0+++]] (Job 4:2) | [C113.31[-0-00]] (Acts 16:7) dual-witness coordinates              : || [Z:-1] ANCHOR   ||
// ||   : @principle     Multi-command CLI assays allow valid builds and halt forbidden paths with zero drift           : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:088848b89e6f841056e59394:46f7c627335c381634ee72ba6ffde19320cd3057f824daf8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms running several `omniscaffold` commands in sequence works smoothly.         : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Exercises `run_cli_args` across stamp, append, inspect, verify & self-audit.   : || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-3 Clean Water Filter probe verifying Era MCP & `omni` CLI seams  : || [M.8] ENGINE    ||
// ||   :     in memory before Stage-4 spawns real compiled binaries.                                                   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-3 CLI End-to-End Pipeline    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Integrated CLI Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-3 integration suite spanning `cli -> stamp -> inspect -> self-audit`.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc        : Closed `/*! ... */` docs tying probes to all 8 CLI verbs + Era MCP. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Cross-Rung Imports   : `tests/common` + `omniscaffold::{LIB_SEALED, run_self_audit}`.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pipeline Pins        : Rev 5, Stage-3 bit `0x02`, O(1) `INTEG_CLI_SEALED`.                 | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `IntegCliStatus`, 12B FlightCard & 16B ProofSheet.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc | Z=0 THRESHOLD ]-------------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-3 CLI end-to-end suite (`list -> show -> stamp -> inspect -> self-audit`).       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves Era MCP flags, quarantine exit-2 & live `run_self_audit` work seamlessly across all rungs.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block inside O.1.1.                                                    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-3 Integrated CLI Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-3 cross-rung CLI integration suite (`list -> show -> stamp -> inspect -> self-audit`).
 *
 * Emits Stage-3 baton bit `0x02` into `tests/integrated/main.rs` strictly when disk stamping,
 * `inspect`, quarantine rejection (`exit 2`), and live `run_self_audit` all pass zero-error.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Cross-Rung CLI Import Firewall | Z=0 FIREWALL ]--------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports shared workbench helpers and `omniscaffold::{LIB_SEALED, lib_proof_sheet, run_self_audit}`. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Exercises the full vertical `cli -> stamp -> blocks -> lib::run_self_audit` stack in memory.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & Capstone Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Tier-3 Integrated CLI Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    FILTER_TIER_INTEGRATED, ScaffoldFilterReceipt, TempWorkdir,                                                      // | || [O.2] USE_C1    ||
    live_templates_dir, make_filter_receipt,                                                                         // | || [O.2] USE_C1B   ||
    run_cli_capture,                                                                                                 // | || [O.2] USE_C2    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omniscaffold::{LIB_FULL_HUB_MASK, LIB_RUNG_BATON, LIB_SEALED, lib_proof_sheet, run_self_audit};                  // | || [O.2] USE_LIB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Pipeline Pins & Stage-3 Baton | Z=0 PINS ]---------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-3 pipeline bit `0x02` & O(1) `INTEG_CLI_SEALED`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/integrated/main.rs` 2-pipeline convergence (`0x03`).                                   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1`.                                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Pipeline Revision & Stage-3 Bit ([MIN/REQ]) ]------------------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-3 Integrated CLI Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-3 integrated CLI suite ABI revision pin (`Rev 5`). */                                                       // | || [O.3] DOC_REV   ||
pub const INTEG_CLI_REV: u32 = 5;                                                                                  // ==| || [PIN] REV=5     ||
/** Disjoint Stage-3 baton bit for `integrated/cli` (`0x02`). */                                                     // | || [O.3] DOC_BIT   ||
pub const INTEG_CLI_BIT: u32 = 0x02;                                                                               // ==| || [PIN] BIT=0x02  ||
/** Compile-time O(1) seal flag inherited from `LIB_SEALED` (`1`). */                                                // | || [O.3] DOC_SL    ||
pub const INTEG_CLI_SEALED: u32 = if LIB_SEALED == 1 { 1 } else { 0 };                                             // ==| || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Integrated CLI Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `IntegCliStatus`, 12B `IntegCliFlightCard` & 16B `IntegCliProofSheet`.                      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Uniform C-ABI telemetry for Tier-3 CLI end-to-end verification.                                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact 12B and 16B `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum & Proof PODs ([STD]) ]----------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: IntegCliStatus, Flight Card & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Tier-3 `integrated/cli` (`+1/0/-1/-2`). */                                             // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum IntegCliStatus { Proceed = 1, Await = 0, Rollback = -1, Halt = -2 }                                         // | || [O.4] ST_DEF    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for Tier-3 `integrated/cli`. */                                           // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct IntegCliFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for Tier-3 `integrated/cli`. */                                           // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct IntegCliProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Stage-3 bit (`0x02` or `0`). */ pub earned_baton: u32,                                                // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms `stamp`, `inspect`, `verify-templates` & `self-audit` work end-to-end.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Exercises Era MCP CLI flags, JSON mode, quarantine exit-2 & crate self-audit.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 `rust_opening.unit_test` releasing Stage-3 bit `0x02`.           : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-3 End-to-End CLI Pipeline Probes     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sec 1..2 Probes | [B.2] Sec 3..4 Probes | [B.3] Receipt+Status | [B.4] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..2 Probes  : `probe_integ_cli_sec1` (stamp->inspect) & `sec2` (quarantine).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 3..4 Probes  : `probe_integ_cli_sec3` (verify-tpl) & `sec4` (`self-audit`).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Receipt & Status : `integrated_cli_receipt` (`0x02`) & status classifier.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-3 vertical CLI pipeline + `@body_contract`.                | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sec 1 Stamp->Inspect Roundtrip & Sec 2 Quarantine Exit-2 | Z=0 PROBES_12 ]--------------------+ || [B.1] PROBES_12 ||
// || | DOC: WHAT - Runs `stamp` -> `inspect --json` over temp disk and proves CLI quarantine returns exact exit `2`.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies Era MCP CLI invocation semantics and fail-closed secret handling across all 7 hubs.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `probe_integ_cli_sec1` & `probe_integ_cli_sec2` inside B.1.1.                                       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `probe_integ_cli_sec1` & `probe_integ_cli_sec2` ([MIN/REQ]) ]-------------------------------------- | || [B.1.1] S1_S2   ||
// || | - - [ Group B.1.1.a: Stamp->Inspect & Quarantine Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/** Sec 1 integrated probe: runs CLI `stamp` -> `inspect --json` proving 5/5 blocks on temp disk. */                 // | || [B.1] DOC_S1    ||
#[must_use]                                                                                                          // | || [B.1] MU_S1     ||
pub fn probe_integ_cli_sec1() -> i8 {                                                                                // | || [B.1] FN_S1     ||
    let dir = TempWorkdir::new("integ_cli_si");                                                                      // | || [B.1] S1_D      ||
    let target = dir.child("mod_demo.rs");                                                                           // | || [B.1] S1_T      ||
    let tpl = live_templates_dir();                                                                                  // | || [B.1] S1_TPL    ||
    let t_s = target.to_string_lossy().into_owned();                                                                 // | || [B.1] S1_TS     ||
    let tpl_s = tpl.to_string_lossy().into_owned();                                                                  // | || [B.1] S1_PLS    ||
    let (c1, o1, e1) = run_cli_capture(&[                                                                            // | || [B.1] S1_R1A    ||
        "stamp", "rust", "--out", &t_s, "--templates-dir", &tpl_s, "--json",                                         // | || [B.1] S1_R1B    ||
    ]);                                                                                                              // | || [B.1] S1_R1E    ||
    let (c2, o2, e2) = run_cli_capture(&["inspect", &t_s, "--json"]);                                                // | || [B.1] S1_R2     ||
    let ok = c1 == std::process::ExitCode::SUCCESS                                                                   // | || [B.1] S1_C1A    ||
        && e1.is_empty() && o1.contains("\"profile\":\"rust\"")                                                      // | || [B.1] S1_C1     ||
        && c2 == std::process::ExitCode::SUCCESS && e2.is_empty() && o2.contains("\"mask\":31");                     // | || [B.1] S1_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.1] S1_RET    ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
/** Sec 2 integrated probe: proves CLI `stamp rust --out cipher.rs` fails closed with exit `2`. */                   // | || [B.1] DOC_S2    ||
#[must_use]                                                                                                          // | || [B.1] MU_S2     ||
pub fn probe_integ_cli_sec2() -> i8 {                                                                                // | || [B.1] FN_S2     ||
    let argv = ["stamp", "rust", "--out", "src/scripture/cipher.rs", "--json"];                                      // | || [B.1] S2_RUN0   ||
    let (code, _, err) = run_cli_capture(&argv);                                                                     // | || [B.1] S2_RUN    ||
    if code == std::process::ExitCode::from(2) && err.contains("E-SCAF-0203") { 1 } else { -1 }                    // ==| || [B.1] S2_RET    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sec 3 Live `verify-templates` & Sec 4 Live `run_self_audit` | Z=0 PROBES_34 ]---------------+ || [B.2] PROBES_34 ||
// || | DOC: WHAT - Runs CLI `verify-templates --json` and live `run_self_audit` + `lib_proof_sheet` (`0x0100`).        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms the full 8-rung `omniscaffold` crate + `omnicheck` capstone interlock cleanly.             | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `probe_integ_cli_sec3` + `probe_integ_cli_sec4` inside B.2.1.                                       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `probe_integ_cli_sec3` & `probe_integ_cli_sec4` ([MIN/REQ]) ]-------------------------------------- | || [B.2.1] S3_S4   ||
// || | - - [ Group B.2.1.a: Live Verify-Templates & Capstone Self-Audit Probes ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Sec 3 probe: runs CLI `verify-templates --json` against live `validator/templates/`. */                          // | || [B.2] DOC_S3    ||
#[must_use]                                                                                                          // | || [B.2] MU_S3     ||
pub fn probe_integ_cli_sec3() -> i8 {                                                                                // | || [B.2] FN_S3     ||
    let tpl_s = live_templates_dir().to_string_lossy().into_owned();                                                 // | || [B.2] S3_TPL    ||
    let argv = ["verify-templates", "--templates-dir", &tpl_s, "--json"];                                            // | || [B.2] S3_RUN0   ||
    let (code, out, err) = run_cli_capture(&argv);                                                                   // | || [B.2] S3_RUN    ||
    let ok = code == std::process::ExitCode::SUCCESS && err.is_empty()                                               // | || [B.2] S3_C1     ||
        && out.contains("\"families\":21") && out.contains("\"profiles\":43")                                        // | || [B.2] S3_C2A    ||
        && out.contains("\"unique_files\":155");                                                                     // | || [B.2] S3_C2B    ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.2] S3_RET    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
/** Sec 4 probe: runs live `run_self_audit` + `lib_proof_sheet` proving `0x7F` + `0x0100`. */                        // | || [B.2] DOC_S4    ||
#[must_use]                                                                                                          // | || [B.2] MU_S4     ||
pub fn probe_integ_cli_sec4() -> i8 {                                                                                // | || [B.2] FN_S4     ||
    let tpl = live_templates_dir();                                                                                  // | || [B.2] S4_TPL    ||
    let ps = lib_proof_sheet();                                                                                      // | || [B.2] S4_PS     ||
    let Ok(sa) = run_self_audit(Some(&tpl)) else { return -1; };                                                     // | || [B.2] S4_SA     ||
    let ok = INTEG_CLI_SEALED == 1 && ps.earned_baton == LIB_RUNG_BATON                                              // | || [B.2] S4_C1     ||
        && sa.hub_mask == LIB_FULL_HUB_MASK && sa.errors.is_empty() && sa.files_audited >= 4;                        // | || [B.2] S4_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.2] S4_RET    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-3 CLI Receipt & Quad-State Classifier | Z=0 RECEIPT ]-----------------------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes Stage-3 `integrated_cli_receipt` (`0x02`) and `eval_integ_cli_status`.                  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/integrated/main.rs` 2-pipeline convergence cleanly.                                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls Sec 1..4 probes once and emits 16B `ScaffoldFilterReceipt`.                                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `integrated_cli_receipt` & `eval_integ_cli_status` ([MIN/REQ]) ]----------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Stage-3 CLI Receipt Builder ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Emits Stage-3 `integrated/cli` 16B [`ScaffoldFilterReceipt`] (`earned_baton == 0x02`). */                        // | || [B.3] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.3] MU_RC     ||
pub fn integrated_cli_receipt() -> ScaffoldFilterReceipt {                                                           // | || [B.3] FN_RC     ||
    make_filter_receipt(                                                                                             // | || [B.3] RC_0      ||
        FILTER_TIER_INTEGRATED, INTEG_CLI_BIT, 0x0002, 4,                                                            // | || [B.3] RC_1      ||
        probe_integ_cli_sec1(), probe_integ_cli_sec2(),                                                              // | || [B.3] RC_2A     ||
        probe_integ_cli_sec3(), probe_integ_cli_sec4(),                                                              // | || [B.3] RC_2      ||
    )                                                                                                              // ==| || [B.3] RC_RET    ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
/** Classifies Stage-3 `integrated/cli` T4 verdict into [`IntegCliStatus`]. */                                       // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_integ_cli_status(t4: i8) -> IntegCliStatus {                                                       // | || [B.3] FN_EV     ||
    if INTEG_CLI_SEALED != 1 || t4 <= -2 { IntegCliStatus::Halt }                                                    // | || [B.3] EV_H      ||
    else if t4 > 0 { IntegCliStatus::Proceed }                                                                       // | || [B.3] EV_P      ||
    else if t4 == 0 { IntegCliStatus::Await }                                                                        // | || [B.3] EV_A      ||
    else { IntegCliStatus::Rollback }                                                                              // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Proves real CLI workflows from stamping to self-audit succeed end-to-end.              : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Tests `stamp->inspect`, quarantine `exit 2`, `verify-templates` & `self-audit`.  : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 `rust_body.unit_test` releasing Stage-3 pipeline bit `0x02`.     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-3 CLI Pipeline QA   | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), `integ_cli_self_audit` & triad gate.                                  | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` pipeline probes, 16B `integ_cli_proof_sheet` (`0x02`) & `@audit_contract`.        | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, Stage-3 bit `0x02`, `LIB_FULL_HUB_MASK == 0x7F` & 12B/16B POD layouts.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift between `src/lib.rs` and Tier-3 `integrated/cli/`.                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Integ-CLI Calipers ([MIN/REQ]) ]------------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `integ_cli_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(INTEG_CLI_REV == 5 && INTEG_CLI_SEALED == 1);                                                  // | || [A.1] CAL_REV   ||
const _: () = assert!(INTEG_CLI_BIT == 0x02);                                                                        // | || [A.1] CAL_BIT   ||
const _: () = assert!(LIB_FULL_HUB_MASK == 0x7F && LIB_RUNG_BATON == 0x0100);                                        // | || [A.1] CAL_LIB   ||
const _: () = assert!(std::mem::size_of::<IntegCliFlightCard>() == 12);                                              // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<IntegCliProofSheet>() == 16);                                              // | || [A.1] CAL_PS    ||
/** Certifies Tier-3 `integrated/cli` compile-time invariants cleanly. */                                            // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn integ_cli_static_proof() -> bool {                                                                      // | || [A.1] FN_SP     ||
    INTEG_CLI_REV == 5 && INTEG_CLI_SEALED == 1                                                                      // | || [A.1] SP_RET0   ||
        && INTEG_CLI_BIT == 0x02 && LIB_FULL_HUB_MASK == 0x7F                                                      // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `integrated_cli_receipt()` earns exact `0x02` baton cleanly.                               | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms end-to-end CLI pipeline holds before converging into `0x03`.                               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `integ_cli_self_audit` evaluates `integrated_cli_receipt()`.                                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Integ-CLI Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `integ_cli_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs Tier-3 `integrated/cli` self-audit confirming receipt earns `0x02`. */                                      // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn integ_cli_self_audit() -> bool {                                                                              // | || [A.2] FN_SA     ||
    let r = integrated_cli_receipt();                                                                                // | || [A.2] SA_R      ||
    integ_cli_static_proof() && r.earned_baton == INTEG_CLI_BIT && r.t4_verdict == 1                               // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades `integrated/cli` verdict into quad-state T4 weight (`+1/0/-1/-2`).                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `integ_cli_proof_sheet` cleanly.                                                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn integ_cli_triad_gate`.                                                                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `integ_cli_triad_gate` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `integ_cli_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Tier-3 `integrated/cli` T4 verdict (`+1/0/-1/-2`). */                                                     // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn integ_cli_triad_gate(t4: i8) -> i8 { eval_integ_cli_status(t4) as i8 }                                // ==| || [A.3] FN_TG     ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes verifying vertical CLI workflows & `run_self_audit`.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves `stamp->inspect`, quarantine `exit 2`, `verify-templates` & `self-audit` live.               | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Sec 1..4 + `integ_cli_proof_sheet`.                               | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Integ-CLI Tests ([STD]) ]------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Integ-CLI `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_cli_stamp_to_inspect_roundtrip() { assert_eq!(probe_integ_cli_sec1(), 1); }                      // | || [A.4] T1_FN     ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_cli_cipher_quarantine_exits_2() { assert_eq!(probe_integ_cli_sec2(), 1); }                        // | || [A.4] T2_FN     ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_cli_verify_templates_json_live() { assert_eq!(probe_integ_cli_sec3(), 1); }                           // | || [A.4] T3_FN     ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_live_run_self_audit_and_proof_sheet() {                                                               // | || [A.4] T4_FN     ||
    assert_eq!(probe_integ_cli_sec4(), 1);                                                                           // | || [A.4] T4_A1     ||
    let sheet = integ_cli_proof_sheet();                                                                             // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, INTEG_CLI_BIT);                                                                   // | || [A.4] T4_A2     ||
    assert!(integ_cli_self_audit());                                                                                 // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Integ-CLI Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `IntegCliProofSheet` certifying Tier-3 `integrated/cli` (`0x02`).               | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 Flight Card & commit gate cleanly.                                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `integrated_cli_receipt()` once and packs 16B POD.                                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `integ_cli_proof_sheet` ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `integ_cli_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`IntegCliProofSheet`] certifying `integrated/cli` (`0x02`). */                                      // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn integ_cli_proof_sheet() -> IntegCliProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1 = if integ_cli_static_proof() { 1 } else { -2 };                                                          // | || [A.5] PS_S1     ||
    let r = integrated_cli_receipt();                                                                                // | || [A.5] PS_R      ||
    let s2 = r.sec2_validate;                                                                                        // | || [A.5] PS_S2     ||
    let s3 = integ_cli_triad_gate(r.t4_verdict);                                                                     // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    IntegCliProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
        earned_baton: if ok { INTEG_CLI_BIT } else { 0 },                                                            // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 321 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves full CLI pipelines from stamp to self-audit pass reliably end-to-end.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `IntegCliProofSheet` releasing Stage-3 bit `0x02`.               : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-3 `rust_audit.unit_test` over vertical CLI pipeline.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `integ_cli_flight_card`, `is_integ_cli_ready` & status.           | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_integ_cli_rail_label`, `project_integ_cli_tryte5`.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `INTEG_CLI_MODULE_ID`, `INTEG_CLI_CLOSING_SEALED`.                | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_integ_cli`, `commit_integ_cli_baton`.                 | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `IntegCliFlightCard` from Block 4 `integ_cli_proof_sheet` once (`1x`).              | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-3 `integrated/cli` (`0x02`) cleanly for `tests/integrated/main.rs`.                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `integ_cli_flight_card`, `is_integ_cli_ready` & `integ_cli_status`.                                 | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-3 CLI Flight Card & Readiness ([MIN/REQ]) ]-------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `integ_cli_flight_card`, `is_integ_cli_ready` & `integ_cli_status` ] - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`IntegCliFlightCard`] from Block 4 `integ_cli_proof_sheet` (`1x`). */                 // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn integ_cli_flight_card() -> IntegCliFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = integ_cli_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    IntegCliFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Stage-3 `integrated/cli` earns `0x02` cleanly. */                                            // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_integ_cli_ready() -> bool { integ_cli_proof_sheet().earned_baton == INTEG_CLI_BIT }                      // ==| || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-3 CLI pipeline diagnostics. */                                    // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn integ_cli_status() -> &'static str {                                                                          // | || [C.1] FN_STS0   ||
    if is_integ_cli_ready() { "READY" } else { "UNAVAILABLE" }                                                     // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `IntegCliFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps broken CLI pipelines out of Stage-3 convergence.                    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_integ_cli_rail_label` & `project_integ_cli_tryte5`.                  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_integ_cli_rail_label` & `project_integ_cli_tryte5` ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( `stamp->inspect`, quarantine `exit 2`, `verify-templates` & `self-audit` green )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Integrated CLI suite resting cleanly at standby )                                   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: end-to-end CLI pipeline or self-audit failed )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or Rung-8 seal mismatch tripped )                                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`IntegCliFlightCard`] onto its Double-Rail posture label. */                                           // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_integ_cli_rail_label(card: &IntegCliFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`IntegCliFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                   // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_integ_cli_tryte5(card: &IntegCliFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/integrated/cli/mod.rs`.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-3 CLI pipeline identity cleanly.                                                      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and `INTEG_CLI_SEALED`.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `INTEG_CLI_MODULE_ID` & `INTEG_CLI_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/integrated/cli/mod.rs`. */                                       // | || [C.3] DOC_ID    ||
pub const INTEG_CLI_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.integrated.cli";                 // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const INTEG_CLI_CLOSING_SEALED: u32 = INTEG_CLI_SEALED;                                                        // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-3 bit `0x02` commit and pins `@closing_contract`.                            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-3 CLI bit release unless all 4 pipeline probes pass cleanly.                         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_integ_cli` + `commit_integ_cli_baton`.                                         | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_integ_cli` & `commit_integ_cli_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`IntegCliFlightCard`] clears (`+1:PROCEED`). */                                    // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_integ_cli(card: &IntegCliFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    INTEG_CLI_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                       // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x02)` on clean Stage-3 CLI proof, else `Err(micro_si)`. */                                          // | || [C.4] DOC_CMT   ||
pub const fn commit_integ_cli_baton(card: &IntegCliFlightCard) -> Result<u32, i8> {                                  // | || [C.4] FN_CMT    ||
    if can_commit_integ_cli(card) { Ok(INTEG_CLI_BIT) } else { Err(card.micro_si) }                                // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms stamping, inspecting, verifying & self-auditing work together cleanly.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Releases Stage-3 bit `0x02` cleanly into `tests/integrated/main.rs`.             : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-3 `integrated/cli` reconciled on Job 4:2 / Acts 16:7.              : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - End-to-end CLI pipeline & `run_self_audit` verified (`0x02`).             : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-3 CLI pipeline resting cleanly at standby.                          : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Stamp->inspect, quarantine exit-2, or self-audit failed.                : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or Rung-8 seal mismatch halted fail-closed.            : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Malachi 2:13 (open:WEB) [C95.39[-000-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "This again you do: you cover the altar of Yahweh with tears, with weeping, and with sighing, because       : || [C.5] 3RD_TXT   ||
// ||   :   he doesn't regard the offering any more, neither receives it with good will at your hand."                  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+