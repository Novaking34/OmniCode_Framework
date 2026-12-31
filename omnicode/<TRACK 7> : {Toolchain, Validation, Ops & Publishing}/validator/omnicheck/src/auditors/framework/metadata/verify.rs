// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung 6A Metadata Verifier & DAR         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/framework/metadata/verify.rs                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.framework.metadata.verify                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.framework                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 6A - Block 1 Metadata Policy Verification, Coded DAR Reporting & Tier Grading       | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-26                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Rung 6 Framework)                             | || [M.4] SYSTEM    ||
// || | @role          Audit Extracted Block 1 Metadata, Emit Coded DIAG_META_* DAR Diagnostics & Grade 4-Tier Maturity | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-6A Verifier Leaf)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L + T) over extracted lines & tags with deterministic coded CheckReport output                 | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0:MINIMAL | IDEAL=+1:STANDARD | MAX=Full Track 0..7 Audit                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: metadata/mod.rs | below: metadata/{types,scan}, error, core, rules, scripture | out: CLI | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Emits coded `DIAG_META_0101..0108` (`push_dar_issue`) preserving all substring diagnostics.   | || [M.6] INVAR 2   ||
// || |                3. Enforces `-1:OUTDATED` (`errors=0`) & `0:MINIMAL` (`[MIN/REQ]`) vs `+1:STANDARD` (`[STD]`).   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Habakkuk 2:11                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "For the stone shall cry out of the wall, and the beam out of the timber shall answer it."                  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 144:12                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Then our sons will be like well-nurtured plants, our daughters like pillars carved to adorn a palace."     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C93.160[0+++0]] (Habakkuk 2:11) | [C67.36[-00--]] (Psalms 144:12) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every measured stone and carved pillar answers truthfully when Block 1 metadata is verified    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8d72ddd6ae15dd1d4a09bf60:05b9e29d8148ae320f812e04c5cbf7a443df26914add1dab      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns Block 1 scan findings into clear, honest verdicts showing whether a file is    : || [M.8] HUMAN     ||
// ||   :     broken, minimally compliant (`0:MINIMAL`), legacy (`-1:OUTDATED`), or fully polished (`+1:STANDARD`).     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_metadata_with_rules`, `audit_metadata_file_with_rules`, and  : || [M.8] INTERMED  ||
// ||   :     `audit_metadata_files` emitting structured `DIAG_META_*` Tryte5 DAR repair tickets cleanly.               : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-6A (`0x04`) verifier leaf enforcing W^X shebang rules (`Shell`   : || [M.8] ENGINE    ||
// ||   :     exempt), `143`-col Vault / `100`-col Open / RFC-8259 JSON laws, and 16B `MetadataVerifyProofSheet`.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, coded DAR verification contract, and ALGO-02 V2 witness locked; yielding Static X to Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Metadata Verifier Axioms & PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-6A Verifier Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Block 1 metadata verifier imports, pins, status enum & 12B/16B proof PODs.        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs mapping coded `DIAG_META_*` reporting.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rungs `1..5` plus `metadata::{types,scan}` (0 upward).     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins  : Rev 5, baton `0x04` & Rung-6A verifier module identifier.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `MetadataVerifyStatus`, 12B FlightCard & 16B ProofSheet PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Coded DAR Reporting Charter | Z=0 THRESHOLD ]-----------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Block 1 policy scoring, ALGO-02 V1/V2 unseal gates & coded `DIAG_META_*` DAR emissions.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Upgrades bare string errors to Tryte5 DAR repair tickets while preserving every error substring.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A multi-line `/*! ... */` docs with zero rail leakage into generated `cargo doc`.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Coded DAR Map ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-6A (`0x04`) Block 1 Metadata policy verifier, ALGO-02 witness gate, and coded DAR reporter.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101 | Tryte5 244/0xF4 Rollback]`: Missing `BLOCK 1` / `BLOCK 5` banner or JSON key.
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`: Vault `143`-col or `100`-col open-border drift.
 * - `[E-META-0103 | Tryte5 244/0xF4 Rollback]`: Empty `@tag` or empty required JSON string field.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt]`: Passive `wx_safe=true` file carries executable `#!`.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`: Date, contract, archetype, or seal error.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt]`: Verifier self-audit tripped fail-closed.
 *
 * # For Everyday Builders & Non-Programmers
 * Evaluates Block 1 headers into clear tiers (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, or
 * `NULL:ERROR`) with actionable repair advice.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Enforces 4-grain Block 1 compliance, Mode A/B ALGO-02 unseal verification, and structured
 * `CheckReport::push_dar_issue` Tryte5 tickets strictly downward over `metadata::{types,scan}`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path`, Rung 1..5 (`common`, `core`, `rules`, `scripture`) & `types`/`scan`.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Strictly severs the old upward `crate::auditors::cmake` edge out of Rung 6 (`framework/`).          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` (`no_leak=true`).                                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Imports ([MIN/REQ]) ]-------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..5 & Sibling `metadata::{types,scan}` Imports ] - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use crate::common::contracts::parse_contract_kv_tokens;                                                              // | || [O.2] USE_CON   ||
use crate::core::{                                                                                                   // | || [O.2] USE_C0    ||
    AuditScope, CheckReport, MetadataTier, Severity, is_valid_schema_tier, split_class_and_subclass,                 // | || [O.2] USE_C1    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use crate::error::{DarRepairTicket, DarRepairTier, OmniDiagCode};                                                    // | || [O.2] USE_ERR   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RUL   ||
use crate::scripture::{                                                                                              // | || [O.2] USE_S0    ||
    SealMode, SealVersion, compute_file_shape_digest, detect_seal_version, discover_scripture_root,                  // | || [O.2] USE_S1    ||
    group_for_file_id_from_default_ledger, is_local_cipher_available, is_valid_seal_v1_syntax,                       // | || [O.2] USE_S2    ||
    is_valid_seal_v2_syntax, legacy_combinator_gaps_from_default_ledger, load_witness_from_store,                    // | || [O.2] USE_S3    ||
    load_witness_v1_compat, unseal_metadata_payload_v1,                                                              // | || [O.2] USE_S4    ||
    unseal_metadata_payload_v2_with_declared_third, validate_distinct_witness_refs,                                  // | || [O.2] USE_S5    ||
};                                                                                                                   // | || [O.2] USE_SE    ||
use super::scan::{METADATA_SCAN_SEALED, extract_metadata_with_rules, metadata_scan_static_proof};                    // | || [O.2] USE_SCN   ||
use super::types::{                                                                                                  // | || [O.2] USE_T0    ||
    DIAG_META_BANNER_MISSING, DIAG_META_EMPTY_TAG, DIAG_META_GEOMETRY_DRIFT, DIAG_META_MISALIGNED,                   // | || [O.2] USE_T1    ||
    DIAG_META_WX_VIOLATION, ExtractedMetadata, METADATA_TYPES_SEALED, MetadataAssessment,                            // | || [O.2] USE_T2    ||
    MetadataFileKind, metadata_types_static_proof,                                                                   // | || [O.2] USE_T3    ||
};                                                                                                                 // ==| || [O.2] USE_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Verifier Revision & Baton Pins | Z=0 PINS ]--------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04` and Rung-6A verifier module identifier.                              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors intra-capsule `0x01 | 0x02 | 0x04 == 0x07` rollup into `metadata/mod.rs`.                   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by Block 4 `A.1` const calipers.                                                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Verifier Revision, Baton & Module ID ([MIN/REQ]) ]------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rung-6A Verifier Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Rung-6A `metadata::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified compile-time in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Revision drift blocks verifier commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const METADATA_VERIFY_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `metadata::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` combined with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Emitted inside `earned_baton` on valid run.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const METADATA_VERIFY_BATON_BIT: u32 = 0x04;                                                                   // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated Rung-6A verifier leaf module identifier matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Pinned to `"omnicode.track7.validator.omnicheck.auditors.framework.metadata.verify"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty identifier halts commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const METADATA_VERIFY_MODULE_ID: &str =                                                                          // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.framework.metadata.verify";                                      // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Verifier Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `MetadataVerifyStatus`, 12B `MetadataVerifyFlightCard` & 16B `MetadataVerifyProofSheet`.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact Block 1 verification state & DAR escalation codes without heap allocation.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding PODs pinned statically in Block 4 `A.1`.             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Verifier Status & Proof PODs ([STD]) ]------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: MetadataVerifyStatus, 12B Flight Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `metadata::verify` policy evaluation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Block 1 achieved `+1:STANDARD` with zero errors.
 * - `Await (0)`: Block 1 cleared `0:MINIMAL` or `-1:OUTDATED` with zero errors.
 * - `Rollback (-1)`: Block 1 emitted hard DAR repair tickets (`0101..0103`, `0105`).
 * - `Halt (-2)`: Passive `wx_safe` `#!` breach (`0104`) or self-audit trip (`0108`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`) for stack PODs.
 *
 * # Invariants
 * Total ordering matches `Proceed > Await > Rollback > Halt` for monotone meet (`min`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-META-0106 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Clean minimal baseline.
 * - `[W-META-0107 | Tryte5 245/0xF5 Await | 0:AWAIT]`: Prior-generation upgrade notice.
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Policy/seal error.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: W^X passive shebang violation.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Verifier self-audit failure.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum MetadataVerifyStatus {                                                                                      // | || [O.4] ST_DEF    ||
    /**
     * Block 1 cleared full `+1:STANDARD` with zero errors (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Block 1 cleared `0:MINIMAL` or `-1:OUTDATED` with zero errors (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Block 1 tripped hard errors (`Misaligned` / `E-META-0101..0105`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * W^X shebang breach or self-audit invariant tripped (`E-META-0104`/`0108`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding `metadata::verify` Flight Card POD emitted in Block 5.
 *
 * # Fields
 * - `error_count` / `gap_count`: Hard error count and non-blocking upgrade gap count.
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI clarity and micro verdict.
 * - `crypto_verified`: `1` if live cryptographic V1/V2 unseal verified, else `0`.
 * - `reserved`: Explicit zero tail byte (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * `reserved` is always `0`; `error_count > 0` blocks baton commit in Block 5.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Non-zero `error_count`.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `macro_cpi <= 0` trips halt.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct MetadataVerifyFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /**
     * Count of hard errors emitted (`0` on clean `Proceed`/`Await`).
     */                                                                                                              // | || [O.4] FC_D1     ||
    pub error_count: u32,                                                                                            // | || [POD] ERRS      ||
    /**
     * Count of non-blocking upgrade gaps (`0` on `+1:STANDARD`).
     */                                                                                                              // | || [O.4] FC_D2     ||
    pub gap_count: u32,                                                                                              // | || [POD] GAPS      ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_D3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_D4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * `1` if cryptographic V1/V2 unseal succeeded, else `0`.
     */                                                                                                              // | || [O.4] FC_D5     ||
    pub crypto_verified: u8,                                                                                         // | || [POD] CRYPTO    ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding `metadata::verify` Proof Sheet POD synthesized in
 * Block 4.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x04 << 16` when valid, `0` on fault).
 * - `criteria_mask` / `escalation_code`: Four-section pass mask and DAR subcode (`105`/`108`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof cells.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding (pinned in Block 4).
 *
 * # Invariants
 * Interlocks downward on `METADATA_TYPES_SEALED` and `METADATA_SCAN_SEALED`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Escalates `105` on fault.
 * - `[E-META-0108 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Escalates `108` on halt.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct MetadataVerifyProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`METADATA_VERIFY_BATON_BIT = 0x04` in high 16 bits, else `0`).
     */                                                                                                              // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `105` misaligned, `108` halt).
     */                                                                                                              // | || [O.4] PS_D3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_D5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 verification triad verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_D7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_D8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_D9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_D10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_D11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Grades every file's Block 1 header cleanly and explains how to fix any defect found.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `audit_metadata_with_rules` & `audit_metadata_scoped` with Tryte5          : || [O.5] INTERMED  ||
// ||   :   `DIAG_META_0101..0108` DAR repair tickets while preserving 100% of existing human-readable messages.        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x04`) verifier leaf strictly downward over Rungs `1..5`      : || [O.5] ENGINE    ||
// ||   :   and `metadata::{types,scan}` (`0x01|0x02`) with zero upward `cmake` dependency.                             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Block 1 Policy Verifier & Coded DAR       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Entrypoints | [B.2] Seal & Contract Gates | [B.3] Finalizer | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Verifier Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Public Entrypoints : `audit_metadata_with_rules` & `audit_metadata_scoped`.                  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Seal & Grain Gates : W^X shebang check, ALGO-02 V1/V2 unseal & 4-grain gap classification.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Coded Finalizer    : Emits `push_dar_issue` (`DIAG_META_*`) & grades quad-state tier.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY & Gate : Strict zero-`#[test]` Body boundary + `@body_contract`.                 | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Block 1 Metadata Verification Entrypoints | Z=0 ENTRYPOINTS ]---------------------------------+ || [B.1] ENTRY     ||
// || | DOC: WHAT - Runs Block 1 verification for whole files or single block templates with Tryte5 coded reporting.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of public `audit_metadata*` signatures while wiring live `DIAG_META_*` DAR tickets.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Extracts via `metadata::scan`, enforces W^X / dates / seals / contracts, and grades 4-tier result.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_metadata_with_rules` & `audit_metadata_scoped` ([MIN/REQ]) ]-------------------------------- | || [B.1.1] ENTRY   ||
// || | - - [ Group B.1.1.a: Whole-File & Block-Unit Metadata Auditors ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits Block 1 and Block 5 metadata for one whole file, emitting coded `DIAG_META_*` DAR
 * tickets on `Misaligned` violations and recording quad-state tier counters on `report`.
 *
 * # Arguments
 * - `path`: Target file path used for diagnostic attribution and archetype checks.
 * - `text`: Full UTF-8 source contents of the target file.
 * - `kind`: Classified [`MetadataFileKind`] governing framing and gap rules.
 * - `rules`: Active [`RuleSet`] governing required tags, modules, and vault widths.
 * - `report`: Mutable [`CheckReport`] receiving DAR tickets and tier telemetry.
 *
 * # Returns
 * Completed [`MetadataAssessment`] containing the quad-state tier, extracted data, and gaps.
 *
 * # Panics & Invariants
 * Delegates directly to [`audit_metadata_scoped`] with [`AuditScope::WholeFile`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-META-0101 | Tryte5 244/0xF4 Rollback]`, `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]`,
 * `[E-META-0103 | Tryte5 244/0xF4 Rollback]`, `[E-META-0104 | Tryte5 243/0xF3 Halt]`, and
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` via `CheckReport::push_dar_issue`.
 */                                                                                                                  // | || [B.1] DOC_AM    ||
pub fn audit_metadata_with_rules(                                                                                    // | || [B.1] FN_AM     ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, report: &mut CheckReport,                      // | || [B.1] AM_A1     ||
) -> MetadataAssessment {                                                                                            // | || [B.1] AM_SIG    ||
    audit_metadata_scoped(path, text, kind, rules, AuditScope::WholeFile, report)                                  // ==| || [B.1] AM_CALL   ||
}                                                                                                                    // | || [B.1] FN_AME    ||
/**
 * Audits Block 1 metadata with explicit whole-file vs block-unit [`AuditScope`].
 *
 * # Arguments
 * - `path`: Target file path used for diagnostic attribution and archetype checks.
 * - `text`: Full UTF-8 source contents of the file or single-block template fragment.
 * - `kind`: Classified [`MetadataFileKind`] governing framing and W^X policy.
 * - `rules`: Active [`RuleSet`] governing required banners, tags, and vault bounds.
 * - `scope`: Whole-file or single-block [`AuditScope`] controlling Block 5 and template rules.
 * - `report`: Mutable [`CheckReport`] receiving DAR tickets and quad-state tier counters.
 *
 * # Returns
 * Completed [`MetadataAssessment`] carrying final tier, extracted tags, gaps, and seal flag.
 *
 * # Panics & Invariants
 * Pure read-only verification over `text`; never mutates disk or panics on malformed input.
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0101 | Tryte5 244/0xF4 Rollback]` (`DIAG_META_BANNER_MISSING`): missing banner
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_META_GEOMETRY_DRIFT`): border error
 * - `[E-META-0103 | Tryte5 244/0xF4 Rollback]` (`DIAG_META_EMPTY_TAG`): empty `@tag`/JSON key
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt]` (`DIAG_META_WX_VIOLATION`): passive `#!` shebang
 * - `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`): date/seal/contract
 */                                                                                                                  // | || [B.1] DOC_AMS   ||
pub fn audit_metadata_scoped(                                                                                        // | || [B.1] FN_AMS    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                // | || [B.1] AMS_A1    ||
    scope: AuditScope, report: &mut CheckReport,                                                                     // | || [B.1] AMS_A1B   ||
) -> MetadataAssessment {                                                                                            // | || [B.1] AMS_SIG   ||
    let meta = extract_metadata_with_rules(text, kind, rules);                                                       // | || [B.1] AMS_EX    ||
    let mut hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)> = Vec::new();                      // | || [B.1] AMS_HE    ||
    let mut gaps: Vec<String> = Vec::new();                                                                          // | || [B.1] AMS_GP    ||
    let is_tpl = scope.is_template_schema();                                                                         // | || [B.1] AMS_TP    ||
    if meta.has_shebang_line1 && kind.is_passive_wx_data() {                                                         // | || [B.1] AMS_WX0   ||
        hard_errors.push((Some(1), DIAG_META_WX_VIOLATION,                                                           // | || [B.1] AMS_WX1   ||
            format!(                                                                                                 // | || [B.1] AMS_WX2   ||
                "Passive wx_safe {} file forbids executable `#!` shebang on Line 1",                                 // | || [B.1] AMS_WX2B  ||
                kind.shape_tag()),                                                                                   // | || [B.1] AMS_WX2C  ||
            concat!(                                                                                                 // | || [B.1] AMS_WX3   ||
                "Remove `#!` shebang from passive data file ",                                                       // | || [B.1] AMS_WX3B  ||
                "or move executable logic into a `.sh` script")));                                                   // | || [B.1] AMS_WX3C  ||
    }                                                                                                                // | || [B.1] AMS_WXE   ||
    if rules.require_5block && rules.meta_require_block1_5 {                                                         // | || [B.1] AMS_B10   ||
        if !meta.has_block1_banner {                                                                                 // | || [B.1] AMS_B11   ||
            hard_errors.push((None, DIAG_META_BANNER_MISSING,                                                        // | || [B.1] AMS_B12   ||
                "Missing BLOCK 1: METADATA envelope banner".into(),                                                  // | || [B.1] AMS_B13   ||
                "Add BLOCK 1: METADATA banner (or \"block_1_metadata\" in pure JSON)"));                             // | || [B.1] AMS_B14   ||
        }                                                                                                            // | || [B.1] AMS_B15   ||
        if scope.has_block(5) && !meta.has_block5_banner {                                                           // | || [B.1] AMS_B50   ||
            hard_errors.push((None, DIAG_META_BANNER_MISSING,                                                        // | || [B.1] AMS_B51   ||
                "Missing BLOCK 5: CLOSING envelope banner".into(),                                                   // | || [B.1] AMS_B52   ||
                "Add BLOCK 5: CLOSING banner (or \"block_5_closing\" in pure JSON)"));                               // | || [B.1] AMS_B53   ||
        }                                                                                                            // | || [B.1] AMS_B5E   ||
    }                                                                                                                // | || [B.1] AMS_B1E   ||
    for (line_no, key) in &meta.empty_tags {                                                                         // | || [B.1] AMS_EM0   ||
        hard_errors.push((Some(*line_no), DIAG_META_EMPTY_TAG,                                                       // | || [B.1] AMS_EM1   ||
            format!("Declared metadata tag '@{key}' has empty value"),                                               // | || [B.1] AMS_EM2   ||
            "Populate non-empty value for declared metadata tag"));                                                  // | || [B.1] AMS_EM3   ||
    }                                                                                                                // | || [B.1] AMS_EME   ||
    verify_dates_and_seals(                                                                                          // | || [B.1] AMS_VDS0  ||
        path, text, kind, rules, is_tpl, &meta, &mut hard_errors, &mut gaps, report,                                 // | || [B.1] AMS_VDS1  ||
    )                                                                                                              // ==| || [B.1] AMS_VDS   ||
}                                                                                                                    // | || [B.1] FN_AMSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Date, Seal, Contract & 4-Grain Maturity Gates | Z=0 GATES ]---------------------------------+ || [B.2] GATES     ||
// || | DOC: WHAT - Verifies ISO dates, ALGO-02 V1/V2 unseals, `@metadata_contract` pairs & 4-grain maturity rules.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `Shell`, `Json`, `Jsonc` & `Generic` honest at `0:MINIMAL` vs `+1:STANDARD` with `0` drift.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Modular helpers mapping every hard fault to its exact `DIAG_META_*` code and DAR repair action.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Dates, ALGO-02 Witness Unseal & Contract Validators ([MIN/REQ]) ]---------------------------------- | || [B.2.1] GATES   ||
// || | - - [ Group B.2.1.a: `verify_dates_and_seals`, `verify_metadata_contract` & Grain Gaps ] - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Verifies ISO dates, dual-witness ALGO-02 seals, geometry faults, contracts, and grain gaps.
 *
 * # Arguments
 * - `path`: Target file path for diagnostic and archetype attribution.
 * - `text`: Full file contents used for V2 `shape_digest` verification.
 * - `kind`: Classified [`MetadataFileKind`] governing grain ceiling and maturity gaps.
 * - `rules`: Active [`RuleSet`] supplying date, vault, and contract policies.
 * - `is_tpl`: `true` when auditing a template schema allowing placeholder dates and seals.
 * - `meta`: Extracted Block 1 and Block 5 metadata snapshot.
 * - `hard_errors`: Mutable list accumulating `(line_no, OmniDiagCode, message, action)` tuples.
 * - `gaps`: Mutable list accumulating non-fatal maturity upgrade gaps.
 * - `report`: Mutable [`CheckReport`] finalized with emitted DAR tickets and tier counts.
 *
 * # Returns
 * Completed [`MetadataAssessment`] produced by [`finalize_assessment`].
 *
 * # Panics & Invariants
 * Guards 10-byte ISO prefix checks via [`is_valid_iso_date_prefix`] before slicing `[..10]`.
 *
 * # Diagnostic & DAR Codes
 * Records `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` for geometry faults and
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` for date, witness, seal, or contract errors.
 */                                                                                                                  // | || [B.2] DOC_VDS   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] ALW_VDS   ||
fn verify_dates_and_seals(                                                                                           // | || [B.2] FN_VDS    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet,                                                // | || [B.2] VDS_A1    ||
    is_tpl: bool, meta: &ExtractedMetadata,                                                                          // | || [B.2] VDS_A1B   ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VDS_A2    ||
    gaps: &mut Vec<String>,                                                                                          // | || [B.2] VDS_A2B   ||
    report: &mut CheckReport,                                                                                        // | || [B.2] VDS_A3    ||
) -> MetadataAssessment {                                                                                            // | || [B.2] VDS_SIG   ||
    let open_ceiling_cols = match kind {                                                                             // | || [B.2] VDS_OC0   ||
        MetadataFileKind::Md => rules.md_ceiling_cols,                                                               // | || [B.2] VDS_OC1   ||
        MetadataFileKind::Jsonc => 100,                                                                              // | || [B.2] VDS_OC2   ||
        MetadataFileKind::Yaml => rules.yaml_max_line_cols,                                                          // | || [B.2] VDS_OC2B  ||
        MetadataFileKind::Modelfile => rules.modelfile_max_line_cols,                                                // | || [B.2] VDS_OC2C  ||
        _ => rules.adoc_ceiling_cols,                                                                                // | || [B.2] VDS_OC3   ||
    };                                                                                                               // | || [B.2] VDS_OCE   ||
    if let Some(created) = meta.tags.get("created") {                                                                // | || [B.2] VDS_CR0   ||
        let t = created.trim();                                                                                      // | || [B.2] VDS_CR1   ||
        let tp = is_tpl && (t.starts_with("YYYY-MM-DD") || t.starts_with("<YYYY-MM-DD"));                            // | || [B.2] VDS_CR2   ||
        if !tp && !is_valid_iso_date_prefix(created) {                                                               // | || [B.2] VDS_CR3   ||
            hard_errors.push((None, DIAG_META_MISALIGNED,                                                            // | || [B.2] VDS_CR4   ||
                format!("Invalid @created ISO date '{created}' (YYYY-MM-DD required)"),                              // | || [B.2] VDS_CR5   ||
                "Format @created as YYYY-MM-DD"));                                                                   // | || [B.2] VDS_CR6   ||
        }                                                                                                            // | || [B.2] VDS_CR7   ||
    }                                                                                                                // | || [B.2] VDS_CRE   ||
    if let Some(updated) = meta.tags.get("updated") {                                                                // | || [B.2] VDS_UP0   ||
        let t = updated.trim();                                                                                      // | || [B.2] VDS_UP1   ||
        let tp = is_tpl && (t.starts_with("YYYY-MM-DD") || t.starts_with("<YYYY-MM-DD"));                            // | || [B.2] VDS_UP2   ||
        if !tp && !is_valid_iso_date_prefix(updated) {                                                               // | || [B.2] VDS_UP3   ||
            hard_errors.push((None, DIAG_META_MISALIGNED,                                                            // | || [B.2] VDS_UP4   ||
                format!("Invalid @updated ISO date '{updated}' (YYYY-MM-DD required)"),                              // | || [B.2] VDS_UP5   ||
                "Format @updated as YYYY-MM-DD"));                                                                   // | || [B.2] VDS_UP6   ||
        } else if !tp && let Some(created) = meta.tags.get("created")                                                // | || [B.2] VDS_UP7   ||
            && is_valid_iso_date_prefix(created) && updated[..10] < created[..10]                                    // | || [B.2] VDS_UP8   ||
        {                                                                                                            // | || [B.2] VDS_UP9   ||
            hard_errors.push((None, DIAG_META_MISALIGNED,                                                            // | || [B.2] VDS_UPA   ||
                format!(                                                                                             // | || [B.2] VDS_UPB   ||
                    "@updated date '{}' precedes @created date '{}'",                                                // | || [B.2] VDS_UPB2  ||
                    &updated[..10], &created[..10]),                                                                 // | || [B.2] VDS_UPB3  ||
                "Set @updated >= @created"));                                                                        // | || [B.2] VDS_UPC   ||
        }                                                                                                            // | || [B.2] VDS_UPD   ||
    }                                                                                                                // | || [B.2] VDS_UPE   ||
    let kjv_tag = meta.tags.get("scripture_kjv").map(String::as_str);                                                // | || [B.2] VDS_KJV   ||
    let web_tag = meta.tags.get("scripture_web").map(String::as_str);                                                // | || [B.2] VDS_WEB   ||
    let seal_tag = meta.tags.get("scripture_seal").map(String::as_str);                                              // | || [B.2] VDS_SL    ||
    if kjv_tag.is_some() != web_tag.is_some() {                                                                      // | || [B.2] VDS_AS0   ||
        hard_errors.push((None, DIAG_META_MISALIGNED,                                                                // | || [B.2] VDS_AS1   ||
            concat!("Asymmetric dual-witness pair incomplete: ",                                                     // | || [B.2] VDS_AS2   ||
                "both @scripture_kjv and @scripture_web required").into(),                                           // | || [B.2] VDS_AS3   ||
            "Declare both @scripture_kjv and @scripture_web"));                                                      // | || [B.2] VDS_AS4   ||
    }                                                                                                                // | || [B.2] VDS_ASE   ||
    if (kjv_tag.is_some() || web_tag.is_some()) && seal_tag.is_none() {                                              // | || [B.2] VDS_NS0   ||
        hard_errors.push((None, DIAG_META_MISALIGNED,                                                                // | || [B.2] VDS_NS1   ||
            concat!(                                                                                                 // | || [B.2] VDS_NS2A  ||
                "Scripture witness citations declared without ",                                                     // | || [B.2] VDS_NS2B  ||
                "@scripture_seal cryptographic binding",                                                             // | || [B.2] VDS_NS2C  ||
            ).into(),                                                                                                // | || [B.2] VDS_NS2   ||
            "Mint @scripture_seal via omnicheck seal --mint --open"));                                               // | || [B.2] VDS_NS3   ||
    }                                                                                                                // | || [B.2] VDS_NSE   ||
    let mut seal_verified_crypto = false;                                                                            // | || [B.2] VDS_SVC   ||
    let mut legacy_gaps: Vec<String> = Vec::new();                                                                   // | || [B.2] VDS_LG    ||
    let tpl_seal = is_tpl && seal_tag.is_some_and(|s| s.starts_with("OMNI-SEAL-V2:")                                 // | || [B.2] VDS_TPS0  ||
        && (s.contains('<') || s.contains("HEX") || s.contains(":000000000000000000000000:")));                      // | || [B.2] VDS_TPS1  ||
    let pending_md = kind == MetadataFileKind::Md                                                                    // | || [B.2] VDS_PMD   ||
        && seal_tag.is_some_and(|s| s.starts_with("PENDING_"));                                                      // | || [B.2] VDS_PMD2  ||
    if tpl_seal {                                                                                                    // | || [B.2] VDS_TP0   ||
        seal_verified_crypto = false;                                                                                // | || [B.2] VDS_TP1   ||
    } else if pending_md {                                                                                           // | || [B.2] VDS_PM0   ||
        gaps.push("seal:pending-mint (run seal --mint once md ledger row activates)".into());                        // | || [B.2] VDS_PM1   ||
    } else if let Some(seal_val) = seal_tag {                                                                        // | || [B.2] VDS_SV0   ||
        if let Some(early) = verify_seal_binding(                                                                    // | || [B.2] VDS_SV1   ||
            path, text, kind, rules, meta, seal_val, kjv_tag, web_tag,                                               // | || [B.2] VDS_SV2   ||
            hard_errors, gaps, &mut legacy_gaps, &mut seal_verified_crypto,                                          // | || [B.2] VDS_SV3   ||
            report, open_ceiling_cols,                                                                               // | || [B.2] VDS_SV3B  ||
        ) {                                                                                                          // | || [B.2] VDS_SV4   ||
            return early;                                                                                            // | || [B.2] VDS_SV5   ||
        }                                                                                                            // | || [B.2] VDS_SV6   ||
    }                                                                                                                // | || [B.2] VDS_SVE   ||
    for (line_no, msg) in &meta.vault_geometry_errors {                                                              // | || [B.2] VDS_GE0   ||
        hard_errors.push((Some(*line_no), DIAG_META_GEOMETRY_DRIFT, msg.clone(),                                     // | || [B.2] VDS_GE1   ||
            "Align Block 1 border geometry to Option A 143-col or 100-col open-border contract"));                   // | || [B.2] VDS_GE2   ||
    }                                                                                                                // | || [B.2] VDS_GEE   ||
    if kind.supports_vault_140() && rules.meta_require_vault_140 && !meta.has_140_vault_hull {                       // | || [B.2] VDS_VH0   ||
        gaps.push(format!("vault-{} (missing 140-col Block 1 hull)", rules.vault_cols));                             // | || [B.2] VDS_VH1   ||
    }                                                                                                                // | || [B.2] VDS_VHE   ||
    if rules.meta_reject_bare_date && meta.bare_date_line.is_some() {                                                // | || [B.2] VDS_BD0   ||
        gaps.push("legacy:@date (split into @created + @updated)".into());                                           // | || [B.2] VDS_BD1   ||
    }                                                                                                                // | || [B.2] VDS_BDE   ||
    verify_metadata_contract(path, kind, rules, meta, hard_errors);                                                  // | || [B.2] VDS_MC    ||
    collect_grain_gaps(                                                                                              // | || [B.2] VDS_GG    ||
        kind, rules, meta, pending_md, hard_errors, gaps, &mut legacy_gaps, open_ceiling_cols,                       // | || [B.2] VDS_GG2   ||
    );                                                                                                               // | || [B.2] VDS_GG3   ||
    gaps.extend(legacy_gaps);                                                                                        // | || [B.2] VDS_EXL   ||
    let matched_ob = meta.is_open_border_doc && meta.detected_vault_cols == open_ceiling_cols;                       // | || [B.2] VDS_MOB   ||
    if kind.supports_vault_140() && meta.has_140_vault_hull && !matched_ob                                           // | || [B.2] VDS_TR0   ||
        && meta.detected_vault_cols != 0 && meta.detected_vault_cols != rules.vault_cols                             // | || [B.2] VDS_TR1   ||
        && hard_errors.is_empty()                                                                                    // | || [B.2] VDS_TR1B  ||
    {                                                                                                                // | || [B.2] VDS_TR2   ||
        gaps.push(format!("vault-{} (transitional {}-col hull; upgrade to Option A {}+1 LF = {} B)",                 // | || [B.2] VDS_TR3   ||
            rules.vault_cols, meta.detected_vault_cols, rules.vault_cols, rules.vault_cols + 1));                    // | || [B.2] VDS_TR4   ||
    }                                                                                                                // | || [B.2] VDS_TRE   ||
    finalize_assessment(path, meta.clone(), std::mem::take(hard_errors), std::mem::take(gaps),                       // | || [B.2] VDS_FN0   ||
        seal_verified_crypto, rules, report, open_ceiling_cols)                                                      // | || [B.2] VDS_FN1   ||
}                                                                                                                    // | || [B.2] FN_VDSE   ||
/**
 * Verifies ALGO-02 V1 or V2 cryptographic seal syntax, dual witnesses, and Block 5 witness line.
 *
 * # Arguments
 * - `path`: Target file path for early-return assessment finalization.
 * - `text`: Full file contents used to compute V2 `shape_digest`.
 * - `kind`: Classified [`MetadataFileKind`] supplying `shape_tag()`.
 * - `rules`: Active [`RuleSet`] providing V1/V2 seal prefixes.
 * - `meta`: Extracted metadata containing Block 1 tags and Block 5 witness lines.
 * - `seal_val`: Raw `@scripture_seal` token string.
 * - `kjv_tag`: Optional Block 1 `@scripture_kjv` citation.
 * - `web_tag`: Optional Block 1 `@scripture_web` citation.
 * - `hard_errors`: Mutable vector receiving structured `DIAG_META_MISALIGNED` entries.
 * - `gaps`: Mutable vector receiving non-fatal upgrade gaps.
 * - `legacy_gaps`: Mutable vector receiving V1/legacy combinator upgrade notices.
 * - `seal_verified_crypto`: Set to `true` when Mode A cryptographic unsealing succeeds.
 * - `report`: Mutable [`CheckReport`] used on early finalization when required seal tags lack.
 * - `open_cols`: Open-border ceiling width forwarded to [`finalize_assessment`].
 *
 * # Returns
 * `Some(MetadataAssessment)` when a missing core seal dependency forces early finalization,
 * or `None` to continue remaining contract and grain checks.
 *
 * # Panics & Invariants
 * Degrades cleanly under Mode B when local cipher or Scripture store is absent; never panics.
 *
 * # Diagnostic & DAR Codes
 * All malformed seals, missing seal prerequisites, and V1/V2 unseal or third-key mismatches
 * emit `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
 */                                                                                                                  // | || [B.2] DOC_VSB   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] ALW_VSB   ||
fn verify_seal_binding(                                                                                              // | || [B.2] FN_VSB    ||
    path: &Path, text: &str, kind: MetadataFileKind, rules: &RuleSet, meta: &ExtractedMetadata,                      // | || [B.2] VSB_A1    ||
    seal_val: &str, kjv_tag: Option<&str>, web_tag: Option<&str>,                                                    // | || [B.2] VSB_A2    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VSB_A3    ||
    gaps: &mut Vec<String>, legacy_gaps: &mut Vec<String>,                                                           // | || [B.2] VSB_A3B   ||
    seal_verified_crypto: &mut bool, report: &mut CheckReport, open_cols: usize,                                     // | || [B.2] VSB_A4    ||
) -> Option<MetadataAssessment> {                                                                                    // | || [B.2] VSB_SIG   ||
    let seal_ver = match detect_seal_version(seal_val) {                                                             // | || [B.2] VSB_SV0   ||
        None => {                                                                                                    // | || [B.2] VSB_SV1   ||
            let pfx = &rules.meta_seal_prefix;                                                                       // | || [B.2] VSB_SV2A  ||
            let msg = format!(                                                                                       // | || [B.2] VSB_SV2B  ||
                concat!(                                                                                             // | || [B.2] VSB_SV2C  ||
                    "Malformed @scripture_seal '{}' ",                                                               // | || [B.2] VSB_SV2D  ||
                    "(expected {}:<O|C|X>:<24hex>:<48hex>)",                                                         // | || [B.2] VSB_SV2E  ||
                ),                                                                                                   // | || [B.2] VSB_SV2F  ||
                seal_val, pfx,                                                                                       // | || [B.2] VSB_SV2G  ||
            );                                                                                                       // | || [B.2] VSB_SV2H  ||
            hard_errors.push((None, DIAG_META_MISALIGNED, msg, "Remint V2 seal"));                                   // | || [B.2] VSB_SV2I  ||
            return None;                                                                                             // | || [B.2] VSB_SV3   ||
        }                                                                                                            // | || [B.2] VSB_SV4   ||
        Some(SealVersion::V2Triadic) if !is_valid_seal_v2_syntax(seal_val) => {                                      // | || [B.2] VSB_SV5   ||
            let pfx = &rules.meta_seal_prefix;                                                                       // | || [B.2] VSB_SV6A  ||
            let msg = format!(                                                                                       // | || [B.2] VSB_SV6B  ||
                concat!(                                                                                             // | || [B.2] VSB_SV6C  ||
                    "Malformed @scripture_seal '{}' ",                                                               // | || [B.2] VSB_SV6D  ||
                    "(expected {}:<O|C|X>:<24hex>:<48hex>)",                                                         // | || [B.2] VSB_SV6E  ||
                ),                                                                                                   // | || [B.2] VSB_SV6F  ||
                seal_val, pfx,                                                                                       // | || [B.2] VSB_SV6G  ||
            );                                                                                                       // | || [B.2] VSB_SV6H  ||
            hard_errors.push((None, DIAG_META_MISALIGNED, msg, "Remint V2 seal"));                                   // | || [B.2] VSB_SV6I  ||
            return None;                                                                                             // | || [B.2] VSB_SV7   ||
        }                                                                                                            // | || [B.2] VSB_SV8   ||
        Some(SealVersion::V1Legacy) if !is_valid_seal_v1_syntax(seal_val) => {                                       // | || [B.2] VSB_SV9   ||
            let pfx = &rules.meta_legacy_seal_prefix;                                                                // | || [B.2] VSB_SVAA  ||
            let msg = format!(                                                                                       // | || [B.2] VSB_SVAB  ||
                "Malformed @scripture_seal '{seal_val}' (expected {pfx}:<16hex>:<48hex>)");                          // | || [B.2] VSB_SVAC  ||
            hard_errors.push((None, DIAG_META_MISALIGNED, msg, "Upgrade seal to V2"));                               // | || [B.2] VSB_SVAD  ||
            return None;                                                                                             // | || [B.2] VSB_SVB   ||
        }                                                                                                            // | || [B.2] VSB_SVC   ||
        Some(v) => v,                                                                                                // | || [B.2] VSB_SVD   ||
    };                                                                                                               // | || [B.2] VSB_SVE   ||
    let Some(kjv_ref) = kjv_tag else {                                                                               // | || [B.2] VSB_K0    ||
        hard_errors.push((None, DIAG_META_MISALIGNED,                                                                // | || [B.2] VSB_K1A   ||
            "@scripture_seal missing @scripture_kjv".into(),                                                         // | || [B.2] VSB_K1    ||
            "Add @scripture_kjv citation"));                                                                         // | || [B.2] VSB_K2    ||
        return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                             // | || [B.2] VSB_K3    ||
            std::mem::take(gaps), false, rules, report, open_cols));                                                 // | || [B.2] VSB_K4    ||
    };                                                                                                               // | || [B.2] VSB_KE    ||
    let Some(web_ref) = web_tag else {                                                                               // | || [B.2] VSB_W0    ||
        hard_errors.push((None, DIAG_META_MISALIGNED,                                                                // | || [B.2] VSB_W1A   ||
            "@scripture_seal missing @scripture_web".into(),                                                         // | || [B.2] VSB_W1    ||
            "Add @scripture_web citation"));                                                                         // | || [B.2] VSB_W2    ||
        return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                             // | || [B.2] VSB_W3    ||
            std::mem::take(gaps), false, rules, report, open_cols));                                                 // | || [B.2] VSB_W4    ||
    };                                                                                                               // | || [B.2] VSB_WE    ||
    let Some(file_id) = meta.tags.get("id").map(String::as_str) else {                                               // | || [B.2] VSB_I0    ||
        hard_errors.push((None, DIAG_META_MISALIGNED,                                                                // | || [B.2] VSB_I1A   ||
            "@scripture_seal missing @id".into(), "Add @id"));                                                       // | || [B.2] VSB_I1    ||
        return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                             // | || [B.2] VSB_I2    ||
            std::mem::take(gaps), false, rules, report, open_cols));                                                 // | || [B.2] VSB_I3    ||
    };                                                                                                               // | || [B.2] VSB_IE    ||
    let Some(principle) = meta.tags.get("principle").map(String::as_str) else {                                      // | || [B.2] VSB_P0    ||
        hard_errors.push((None, DIAG_META_MISALIGNED, "@scripture_seal missing @principle".into(),                   // | || [B.2] VSB_P1    ||
            "Add @principle"));                                                                                      // | || [B.2] VSB_P2    ||
        return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                             // | || [B.2] VSB_P3    ||
            std::mem::take(gaps), false, rules, report, open_cols));                                                 // | || [B.2] VSB_P4    ||
    };                                                                                                               // | || [B.2] VSB_PE    ||
    if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {                                               // | || [B.2] VSB_DV0   ||
        hard_errors.push((None, DIAG_META_MISALIGNED, e, "Use distinct KJV and WEB verses"));                        // | || [B.2] VSB_DV1   ||
    }                                                                                                                // | || [B.2] VSB_DVE   ||
    match seal_ver {                                                                                                 // | || [B.2] VSB_MT    ||
        SealVersion::V2Triadic => {                                                                                  // | || [B.2] VSB_V2    ||
            if is_local_cipher_available() && let Some(sc_root) = discover_scripture_root() {                        // | || [B.2] VSB_V2A   ||
                let Some(group_tag) = resolve_group_tag(meta, file_id) else {                                        // | || [B.2] VSB_V2G0  ||
                    hard_errors.push((None, DIAG_META_MISALIGNED,                                                    // | || [B.2] VSB_V2G1  ||
                        "@scripture_seal missing @group tag or ledger group entry".into(),                           // | || [B.2] VSB_V2G2  ||
                        "Add @group"));                                                                              // | || [B.2] VSB_V2G2B ||
                    return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                 // | || [B.2] VSB_V2G3  ||
                        std::mem::take(gaps), false, rules, report, open_cols));                                     // | || [B.2] VSB_V2G4  ||
                };                                                                                                   // | || [B.2] VSB_V2GE  ||
                let shape_digest = compute_file_shape_digest(kind.shape_tag(), Some(text));                          // | || [B.2] VSB_SHP   ||
                match (load_witness_from_store(&sc_root, "KJV", kjv_ref),                                            // | || [B.2] VSB_LW0   ||
                    load_witness_from_store(&sc_root, "WEB", web_ref))                                               // | || [B.2] VSB_LW1   ||
                {                                                                                                    // | || [B.2] VSB_LWB   ||
                    (Ok(kjv_w), Ok(web_w)) => {                                                                      // | || [B.2] VSB_OK    ||
                        let decl = meta.has_block5_third_key                                                         // | || [B.2] VSB_DL    ||
                            .then_some(meta.block5_third_key_line.as_str());                                         // | || [B.2] VSB_DL2   ||
                        match unseal_metadata_payload_v2_with_declared_third(                                        // | || [B.2] VSB_UN0   ||
                            seal_val, &sc_root, &kjv_w, &web_w, file_id, &group_tag,                                 // | || [B.2] VSB_UN1   ||
                            principle, &shape_digest, decl,                                                          // | || [B.2] VSB_UN1B  ||
                        ) {                                                                                          // | || [B.2] VSB_UNB   ||
                            Ok((_p, third, _t)) => {                                                                 // | || [B.2] VSB_UOK   ||
                                *seal_verified_crypto = true;                                                        // | || [B.2] VSB_SVC1  ||
                                if !meta.has_block5_third_key {                                                      // | || [B.2] VSB_3K0   ||
                                    let r = &third.reference;                                                        // | || [B.2] VSB_3K1   ||
                                    let msg = format!(                                                               // | || [B.2] VSB_3K2A  ||
                                        concat!(                                                                     // | || [B.2] VSB_3K2B  ||
                                            "OMNI-SEAL-V2 requires Block 5 ",                                        // | || [B.2] VSB_3K2C  ||
                                            "@scripture_third_key matching '{}'",                                    // | || [B.2] VSB_3K2D  ||
                                        ),                                                                           // | || [B.2] VSB_3K2E  ||
                                        r,                                                                           // | || [B.2] VSB_3K2F  ||
                                    );                                                                               // | || [B.2] VSB_3K3   ||
                                    hard_errors.push((None, DIAG_META_MISALIGNED, msg,                               // | || [B.2] VSB_3K2   ||
                                        "Add Block 5 @scripture_third_key"));                                        // | || [B.2] VSB_3K4   ||
                                } else if !echo_matches_reference(                                                   // | || [B.2] VSB_3K5   ||
                                    &meta.block5_third_key_line, &third.reference,                                   // | || [B.2] VSB_3K5B  ||
                                ) {                                                                                  // | || [B.2] VSB_3K5C  ||
                                    let line = &meta.block5_third_key_line;                                          // | || [B.2] VSB_3K6   ||
                                    let r = &third.reference;                                                        // | || [B.2] VSB_3K7   ||
                                    let msg = format!(                                                               // | || [B.2] VSB_3K8A  ||
                                        concat!(                                                                     // | || [B.2] VSB_3K8B  ||
                                            "Block 5 @scripture_third_key '{}' ",                                    // | || [B.2] VSB_3K8C  ||
                                            "does not match derived 3rd key '{}'",                                   // | || [B.2] VSB_3K8D  ||
                                        ),                                                                           // | || [B.2] VSB_3K8E  ||
                                        line, r,                                                                     // | || [B.2] VSB_3K8F  ||
                                    );                                                                               // | || [B.2] VSB_3K8G  ||
                                    hard_errors.push((None, DIAG_META_MISALIGNED, msg,                               // | || [B.2] VSB_3K8H  ||
                                        "Align Block 5 @scripture_third_key"));                                      // | || [B.2] VSB_3K9   ||
                                } else {                                                                             // | || [B.2] VSB_3KA   ||
                                    let low = meta.block5_third_key_line.to_ascii_lowercase();                       // | || [B.2] VSB_3KB   ||
                                    let mode_ok = match third.mode {                                                 // | || [B.2] VSB_3KC   ||
                                        SealMode::Open =>                                                            // | || [B.2] VSB_3KD   ||
                                            !low.contains("(close:") && !low.contains("(cross:"),                    // | || [B.2] VSB_3KD2  ||
                                        SealMode::Close =>                                                           // | || [B.2] VSB_3KE   ||
                                            !low.contains("(open:") && !low.contains("(cross:"),                     // | || [B.2] VSB_3KE2  ||
                                        SealMode::CrossLock => low.contains("(cross:"),                              // | || [B.2] VSB_3KF   ||
                                    };                                                                               // | || [B.2] VSB_3KG   ||
                                    if !mode_ok {                                                                    // | || [B.2] VSB_3KH   ||
                                        let line = &meta.block5_third_key_line;                                      // | || [B.2] VSB_3KI   ||
                                        let m = third.mode.as_str();                                                 // | || [B.2] VSB_3KJ   ||
                                        let msg = format!(                                                           // | || [B.2] VSB_3KK0  ||
                                            concat!(                                                                 // | || [B.2] VSB_3KK1  ||
                                                "Block 5 @scripture_third_key '{}' ",                                // | || [B.2] VSB_3KK2  ||
                                                "mode mismatches V2 {} token",                                       // | || [B.2] VSB_3KK3  ||
                                            ),                                                                       // | || [B.2] VSB_3KK4  ||
                                            line, m,                                                                 // | || [B.2] VSB_3KK5  ||
                                        );                                                                           // | || [B.2] VSB_3KL   ||
                                        hard_errors.push((None, DIAG_META_MISALIGNED, msg,                           // | || [B.2] VSB_3KK   ||
                                            "Match Block 5 3rd-key mode label to V2 seal mode"));                    // | || [B.2] VSB_3KM   ||
                                    }                                                                                // | || [B.2] VSB_3KN   ||
                                }                                                                                    // | || [B.2] VSB_3KE2  ||
                                legacy_gaps.extend(legacy_combinator_gaps_from_default_ledger(                       // | || [B.2] VSB_CG0   ||
                                    file_id, kjv_ref, web_ref,                                                       // | || [B.2] VSB_CG1   ||
                                    Some(third.mode), Some(&third.reference),                                        // | || [B.2] VSB_CG1B  ||
                                ));                                                                                  // | || [B.2] VSB_CGE   ||
                            }                                                                                        // | || [B.2] VSB_UOKE  ||
                            Err(e) => hard_errors.push((                                                             // | || [B.2] VSB_UER   ||
                                None, DIAG_META_MISALIGNED, e, "Remint V2 seal")),                                   // | || [B.2] VSB_UER2  ||
                        }                                                                                            // | || [B.2] VSB_UNE   ||
                    }                                                                                                // | || [B.2] VSB_OKE   ||
                    (Err(e), _) | (_, Err(e)) => hard_errors.push((                                                  // | || [B.2] VSB_LWE   ||
                        None, DIAG_META_MISALIGNED, e, "Fix verse ref")),                                            // | || [B.2] VSB_LWE2  ||
                }                                                                                                    // | || [B.2] VSB_LWX   ||
            } else if resolve_group_tag(meta, file_id).is_none() {                                                   // | || [B.2] VSB_MB0   ||
                hard_errors.push((None, DIAG_META_MISALIGNED,                                                        // | || [B.2] VSB_MB1   ||
                    "@scripture_seal missing @group tag or ledger group entry".into(),                               // | || [B.2] VSB_MB2   ||
                    "Add @group"));                                                                                  // | || [B.2] VSB_MB2B  ||
            }                                                                                                        // | || [B.2] VSB_V2E   ||
        }                                                                                                            // | || [B.2] VSB_V2X   ||
        SealVersion::V1Legacy => {                                                                                   // | || [B.2] VSB_V1    ||
            legacy_gaps.push(format!("legacy:{} (upgrade to {} + @scripture_third_key)",                             // | || [B.2] VSB_V1G   ||
                rules.meta_legacy_seal_prefix, rules.meta_seal_prefix));                                             // | || [B.2] VSB_V1G2  ||
            if meta.has_block5_web_echo                                                                              // | || [B.2] VSB_V1E0  ||
                && !echo_matches_reference(&meta.block5_echo_line, web_ref)                                          // | || [B.2] VSB_V1E0B ||
            {                                                                                                        // | || [B.2] VSB_V1E0C ||
                let echo = &meta.block5_echo_line;                                                                   // | || [B.2] VSB_V1E1  ||
                let msg = format!(                                                                                   // | || [B.2] VSB_V1E2A ||
                    concat!(                                                                                         // | || [B.2] VSB_V1E2B ||
                        "Block 5 WEB echo '{}' does not match ",                                                     // | || [B.2] VSB_V1E2C ||
                        "@scripture_web '{}'",                                                                       // | || [B.2] VSB_V1E2D ||
                    ),                                                                                               // | || [B.2] VSB_V1E2E ||
                    echo, web_ref,                                                                                   // | || [B.2] VSB_V1E2F ||
                );                                                                                                   // | || [B.2] VSB_V1E3  ||
                hard_errors.push((None, DIAG_META_MISALIGNED, msg, "Fix Block 5 echo"));                             // | || [B.2] VSB_V1E2  ||
            }                                                                                                        // | || [B.2] VSB_V1EE  ||
            if is_local_cipher_available() && let Some(sc_root) = discover_scripture_root() {                        // | || [B.2] VSB_V1C0  ||
                let Some(group_tag) = resolve_group_tag(meta, file_id) else {                                        // | || [B.2] VSB_V1G0  ||
                    hard_errors.push((None, DIAG_META_MISALIGNED,                                                    // | || [B.2] VSB_V1G1  ||
                        "@scripture_seal missing @group tag or ledger group entry".into(),                           // | || [B.2] VSB_V1G3  ||
                        "Add @group"));                                                                              // | || [B.2] VSB_V1G3B ||
                    return Some(finalize_assessment(path, meta.clone(), std::mem::take(hard_errors),                 // | || [B.2] VSB_V1G4  ||
                        std::mem::take(gaps), false, rules, report, open_cols));                                     // | || [B.2] VSB_V1G5  ||
                };                                                                                                   // | || [B.2] VSB_V1GE  ||
                match (load_witness_v1_compat(&sc_root, "KJV", kjv_ref),                                             // | || [B.2] VSB_V1L0  ||
                    load_witness_v1_compat(&sc_root, "WEB", web_ref))                                                // | || [B.2] VSB_V1L1  ||
                {                                                                                                    // | || [B.2] VSB_V1LB  ||
                    (Ok(k), Ok(w)) => match unseal_metadata_payload_v1(                                              // | || [B.2] VSB_V1U0  ||
                        seal_val, &k, &w, file_id, &group_tag, principle,                                            // | || [B.2] VSB_V1U1  ||
                    ) {                                                                                              // | || [B.2] VSB_V1UB  ||
                        Ok(_) => *seal_verified_crypto = true,                                                       // | || [B.2] VSB_V1OK  ||
                        Err(e) => hard_errors.push((                                                                 // | || [B.2] VSB_V1ER  ||
                            None, DIAG_META_MISALIGNED, e, "Upgrade V1 seal to V2")),                                // | || [B.2] VSB_V1ER2 ||
                    },                                                                                               // | || [B.2] VSB_V1UE  ||
                    (Err(e), _) | (_, Err(e)) => hard_errors.push((                                                  // | || [B.2] VSB_V1LE  ||
                        None, DIAG_META_MISALIGNED, e, "Fix verse ref")),                                            // | || [B.2] VSB_V1LE2 ||
                }                                                                                                    // | || [B.2] VSB_V1LX  ||
            }                                                                                                        // | || [B.2] VSB_V1CE  ||
        }                                                                                                            // | || [B.2] VSB_V1X   ||
    }                                                                                                                // | || [B.2] VSB_MTE   ||
    None                                                                                                             // | || [B.2] VSB_RET   ||
}                                                                                                                    // | || [B.2] FN_VSBE   ||
/**
 * Verifies the Block 1 M.9 `@metadata_contract` payload, locks, counts, and archetype bounds.
 *
 * # Arguments
 * - `path`: Target file path forwarded to language archetype checks.
 * - `kind`: Classified [`MetadataFileKind`] controlling legacy Shell exemption and archetypes.
 * - `rules`: Active [`RuleSet`] supplying bounded language archetypes and qualifiers.
 * - `meta`: Extracted Block 1 metadata carrying `metadata_contract_line`, audience, and counts.
 * - `hard_errors`: Mutable vector receiving `DIAG_META_MISALIGNED` violations.
 *
 * # Returns
 * `()` after checking `no_leak=true`, `audience`, `schema_tier`, `subsections`, `groups`,
 * and language-specific archetypes.
 *
 * # Panics & Invariants
 * Returns immediately when no `@metadata_contract` line was declared; never panics.
 *
 * # Diagnostic & DAR Codes
 * Every contract mismatch or unbounded archetype emits
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
 */                                                                                                                  // | || [B.2] DOC_VMC   ||
fn verify_metadata_contract(                                                                                         // | || [B.2] FN_VMC    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, meta: &ExtractedMetadata,                                  // | || [B.2] VMC_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VMC_A2    ||
) {                                                                                                                  // | || [B.2] VMC_SIG   ||
    let Some(contract_raw) = meta.metadata_contract_line.as_deref() else { return; };                                // | || [B.2] VMC_GET   ||
    match parse_contract_kv_tokens(contract_raw) {                                                                   // | || [B.2] VMC_MT    ||
        None => hard_errors.push((None, DIAG_META_MISALIGNED,                                                        // | || [B.2] VMC_N0    ||
            "Malformed @metadata_contract payload (expected key=value pairs)".into(),                                // | || [B.2] VMC_N1    ||
            "Write pipe-delimited key=value pairs in @metadata_contract")),                                          // | || [B.2] VMC_N2    ||
        Some(ref pairs)                                                                                              // | || [B.2] VMC_NL0A  ||
            if !meta.has_metadata_contract_no_leak                                                                   // | || [B.2] VMC_NL0B  ||
                && !(kind == MetadataFileKind::Shell                                                                 // | || [B.2] VMC_NL0C  ||
                    && !pairs.iter().any(|(k, _)| k.eq_ignore_ascii_case("schema_tier"))                             // | || [B.2] VMC_NL0D  ||
                    && pairs.iter().any(|(k, v)| {                                                                   // | || [B.2] VMC_NL0E  ||
                        k.eq_ignore_ascii_case("archetype")                                                          // | || [B.2] VMC_NL0F  ||
                            && matches!(                                                                             // | || [B.2] VMC_NL0G0 ||
                                v.to_ascii_lowercase().as_str(),                                                     // | || [B.2] VMC_NL0G1 ||
                                "bash_bootstrap" | "bash_runner",                                                    // | || [B.2] VMC_NL0G2 ||
                            )                                                                                        // | || [B.2] VMC_NL0G  ||
                    })) =>                                                                                           // | || [B.2] VMC_NL0   ||
        {                                                                                                            // | || [B.2] VMC_NL0H  ||
            hard_errors.push((None, DIAG_META_MISALIGNED,                                                            // | || [B.2] VMC_NL1A  ||
                "@metadata_contract missing mandatory no_leak=true lock".into(),                                     // | || [B.2] VMC_NL1   ||
                "Include no_leak=true inside @metadata_contract"));                                                  // | || [B.2] VMC_NL2   ||
        }                                                                                                            // | || [B.2] VMC_NLE   ||
        Some(pairs) => {                                                                                             // | || [B.2] VMC_OK    ||
            let mut schema_tier_val: Option<String> = None;                                                          // | || [B.2] VMC_ST    ||
            let mut contract_arch: Option<String> = None;                                                            // | || [B.2] VMC_CA    ||
            for (k, v) in pairs {                                                                                    // | || [B.2] VMC_LP    ||
                let kl = k.to_ascii_lowercase();                                                                     // | || [B.2] VMC_KL    ||
                let vl = v.to_ascii_lowercase();                                                                     // | || [B.2] VMC_VL    ||
                if kl == "archetype" { contract_arch = Some(vl); }                                                   // | || [B.2] VMC_AR    ||
                else if kl == "audience" {                                                                           // | || [B.2] VMC_AU0   ||
                    if vl == "tri" && !meta.has_tri_audience {                                                       // | || [B.2] VMC_AU1   ||
                        let msg = concat!(                                                                           // | || [B.2] VMC_AU2A  ||
                            "@metadata_contract claims audience=tri without ",                                       // | || [B.2] VMC_AU2B  ||
                            "Everyday + Intermediate + ",                                                            // | || [B.2] VMC_AU2B2 ||
                            "Senior/Systems prose in M.8").to_string();                                              // | || [B.2] VMC_AU2C  ||
                        hard_errors.push((                                                                           // | || [B.2] VMC_AU3   ||
                            None, DIAG_META_MISALIGNED, msg, "Add all 3 M.8 audience lines"));                       // | || [B.2] VMC_AU3B  ||
                    } else if !matches!(vl.as_str(), "dual" | "tri") {                                               // | || [B.2] VMC_AU4   ||
                        hard_errors.push((None, DIAG_META_MISALIGNED,                                                // | || [B.2] VMC_AU5   ||
                            format!("@metadata_contract unknown audience='{v}' (dual|tri)"),                         // | || [B.2] VMC_AU6   ||
                            "Use audience=dual or audience=tri"));                                                   // | || [B.2] VMC_AU7   ||
                    }                                                                                                // | || [B.2] VMC_AUE   ||
                } else if kl == "schema_tier" {                                                                      // | || [B.2] VMC_TI0   ||
                    if !is_valid_schema_tier(&vl) {                                                                  // | || [B.2] VMC_TI1   ||
                        let msg = format!(                                                                           // | || [B.2] VMC_TI2A  ||
                            concat!(                                                                                 // | || [B.2] VMC_TI2B  ||
                                "@metadata_contract unknown schema_tier='{}' ",                                      // | || [B.2] VMC_TI2C  ||
                                "(minimum|standard|extended|template_schema)",                                       // | || [B.2] VMC_TI2D  ||
                            ),                                                                                       // | || [B.2] VMC_TI2E  ||
                            v,                                                                                       // | || [B.2] VMC_TI2F  ||
                        );                                                                                           // | || [B.2] VMC_TI2G  ||
                        hard_errors.push((                                                                           // | || [B.2] VMC_TI3   ||
                            None, DIAG_META_MISALIGNED, msg, "Set valid schema_tier"));                              // | || [B.2] VMC_TI3B  ||
                    } else { schema_tier_val = Some(vl); }                                                           // | || [B.2] VMC_TI4   ||
                } else if kl == "subsections" {                                                                      // | || [B.2] VMC_SB0   ||
                    match vl.parse::<usize>() {                                                                      // | || [B.2] VMC_SB1   ||
                        Ok(exp) if exp != meta.subsections_found.len() => hard_errors.push((None,                    // | || [B.2] VMC_SB2   ||
                            DIAG_META_MISALIGNED, format!(                                                           // | || [B.2] VMC_SB3   ||
                                concat!(                                                                             // | || [B.2] VMC_SB4   ||
                                    "@metadata_contract claims subsections={} ",                                     // | || [B.2] VMC_SB4B  ||
                                    "while Block 1 declares {}"),                                                    // | || [B.2] VMC_SB4C  ||
                                exp, meta.subsections_found.len()),                                                  // | || [B.2] VMC_SB5   ||
                            "Sync subsections count in @metadata_contract")),                                        // | || [B.2] VMC_SB5B  ||
                        Err(_) => hard_errors.push((None, DIAG_META_MISALIGNED,                                      // | || [B.2] VMC_SB6   ||
                            format!("@metadata_contract subsections='{v}' must be an integer"),                      // | || [B.2] VMC_SB7   ||
                            "Set integer subsections count")),                                                       // | || [B.2] VMC_SB8   ||
                        _ => {}                                                                                      // | || [B.2] VMC_SB9   ||
                    }                                                                                                // | || [B.2] VMC_SBE   ||
                } else if kl == "groups" {                                                                           // | || [B.2] VMC_GR0   ||
                    match vl.parse::<usize>() {                                                                      // | || [B.2] VMC_GR1   ||
                        Ok(exp) if exp != meta.groups_found.len() => hard_errors.push((None,                         // | || [B.2] VMC_GR2   ||
                            DIAG_META_MISALIGNED, format!(                                                           // | || [B.2] VMC_GR3   ||
                                "@metadata_contract claims groups={exp} while Block 1 declares {}",                  // | || [B.2] VMC_GR4   ||
                                meta.groups_found.len()),                                                            // | || [B.2] VMC_GR5   ||
                            "Sync groups count in @metadata_contract")),                                             // | || [B.2] VMC_GR5B  ||
                        Err(_) => hard_errors.push((None, DIAG_META_MISALIGNED,                                      // | || [B.2] VMC_GR6   ||
                            format!("@metadata_contract groups='{v}' must be an integer"),                           // | || [B.2] VMC_GR7   ||
                            "Set integer groups count")),                                                            // | || [B.2] VMC_GR8   ||
                        _ => {}                                                                                      // | || [B.2] VMC_GR9   ||
                    }                                                                                                // | || [B.2] VMC_GRE   ||
                }                                                                                                    // | || [B.2] VMC_KVE   ||
            }                                                                                                        // | || [B.2] VMC_LPE   ||
            if let Some(ref tier_v) = schema_tier_val {                                                              // | || [B.2] VMC_LA0   ||
                verify_lang_archetypes(                                                                              // | || [B.2] VMC_LA1   ||
                    path, kind, rules, meta, tier_v, contract_arch.as_deref(), hard_errors,                          // | || [B.2] VMC_LA1B  ||
                );                                                                                                   // | || [B.2] VMC_LA1C  ||
            }                                                                                                        // | || [B.2] VMC_LAE   ||
        }                                                                                                            // | || [B.2] VMC_OKE   ||
    }                                                                                                                // | || [B.2] VMC_MTE   ||
}                                                                                                                    // | || [B.2] FN_VMCE   ||
/**
 * Validates C/C++, Rust, and Go `v0.2.0` bounded archetype tokens and dotted subclasses.
 *
 * # Arguments
 * - `path`: Target file path (used to distinguish `.c`/`.h` vs `.cpp`/`.hpp` C/C++ roots).
 * - `kind`: Classified [`MetadataFileKind`] selecting C/C++, Rust, or Go archetype tables.
 * - `rules`: Active [`RuleSet`] providing bounded archetype, qualifier, and subclass lists.
 * - `meta`: Extracted Block 1 metadata containing M.2 `@archetype` tokens.
 * - `tier_v`: Parsed lowercase `schema_tier` value (`template_schema` allows placeholders).
 * - `contract_arch`: Optional lowercase `archetype` value from `@metadata_contract`.
 * - `hard_errors`: Mutable vector receiving `DIAG_META_MISALIGNED` entries.
 *
 * # Returns
 * `()` after verifying both contract `archetype` and M.2 `@archetype` token membership.
 *
 * # Panics & Invariants
 * Returns immediately for file kinds outside `{C, Rust, Go}`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Unbounded archetypes or illegal dotted subclasses emit
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
 */                                                                                                                  // | || [B.2] DOC_VLA   ||
fn verify_lang_archetypes(                                                                                           // | || [B.2] FN_VLA    ||
    path: &Path, kind: MetadataFileKind, rules: &RuleSet, meta: &ExtractedMetadata,                                  // | || [B.2] VLA_A1    ||
    tier_v: &str, contract_arch: Option<&str>,                                                                       // | || [B.2] VLA_A2    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] VLA_A3    ||
) {                                                                                                                  // | || [B.2] VLA_SIG   ||
    #[allow(clippy::type_complexity)]                                                                                // | || [B.2] ALW_VLA   ||
    let (label, meta_arches, quals, subs, root_ok_fn): (                                                             // | || [B.2] VLA_L0    ||
        &str, &[String], &[String], &[String], fn(&Path, &str) -> bool,                                              // | || [B.2] VLA_L1    ||
    ) = match kind {                                                                                                 // | || [B.2] VLA_L2    ||
        MetadataFileKind::C => ("C/C++", &rules.meta_c_archetypes, &rules.meta_c_qualifiers,                         // | || [B.2] VLA_LC    ||
            &rules.c_subclasses, |p, r| {                                                                            // | || [B.2] VLA_LC1   ||
                let ext_l = p.extension().and_then(|e| e.to_str())                                                   // | || [B.2] VLA_LC2   ||
                    .unwrap_or("").to_ascii_lowercase();                                                             // | || [B.2] VLA_LC2B  ||
                match ext_l.as_str() {                                                                               // | || [B.2] VLA_LC2C  ||
                    "h" | "c" => r == "c_metadata",                                                                  // | || [B.2] VLA_LC3   ||
                    "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx" => r == "cpp_metadata",                              // | || [B.2] VLA_LC4   ||
                    _ => r == "c_metadata" || r == "cpp_metadata",                                                   // | || [B.2] VLA_LC5   ||
                }                                                                                                    // | || [B.2] VLA_LC6   ||
            }),                                                                                                      // | || [B.2] VLA_LCE   ||
        MetadataFileKind::Rust => ("Rust", &rules.meta_rust_archetypes, &rules.meta_rust_qualifiers,                 // | || [B.2] VLA_LR    ||
            &rules.rust_subclasses, |_, r| r == "rust_metadata"),                                                    // | || [B.2] VLA_LRE   ||
        MetadataFileKind::Go => ("Go", &rules.meta_go_archetypes, &rules.meta_go_qualifiers,                         // | || [B.2] VLA_LG    ||
            &rules.go_subclasses, |_, r| r == "go_metadata"),                                                        // | || [B.2] VLA_LGE   ||
        _ => return,                                                                                                 // | || [B.2] VLA_LO    ||
    };                                                                                                               // | || [B.2] VLA_LE    ||
    if let Some(arch_v) = contract_arch {                                                                            // | || [B.2] VLA_C0    ||
        let valid = if meta_arches.iter().any(|a| a == arch_v) { true }                                              // | || [B.2] VLA_C1    ||
            else if let Ok((root, Some(sub))) = split_class_and_subclass(arch_v) {                                   // | || [B.2] VLA_C2    ||
                root_ok_fn(path, root) && subs.iter().any(|c| c == sub)                                              // | || [B.2] VLA_C3    ||
            } else { false };                                                                                        // | || [B.2] VLA_C4    ||
        if !valid {                                                                                                  // | || [B.2] VLA_C5    ||
            hard_errors.push((None, DIAG_META_MISALIGNED, format!(                                                   // | || [B.2] VLA_C6    ||
                "@metadata_contract declares unknown {label} archetype '{arch_v}'"),                                 // | || [B.2] VLA_C7    ||
                "Use bounded archetype or dotted subclass in @metadata_contract"));                                  // | || [B.2] VLA_C8    ||
        }                                                                                                            // | || [B.2] VLA_C9    ||
    }                                                                                                                // | || [B.2] VLA_CE    ||
    if let Some(m2_raw) = meta.tags.get("archetype") {                                                               // | || [B.2] VLA_M0    ||
        let is_tmpl = tier_v == "template_schema";                                                                   // | || [B.2] VLA_M1    ||
        for seg in m2_raw.split(['|', '<', '>']) {                                                                   // | || [B.2] VLA_M2    ||
            let tok = seg.trim();                                                                                    // | || [B.2] VLA_M3    ||
            if tok.is_empty() { continue; }                                                                          // | || [B.2] VLA_M4    ||
            if !is_tmpl && tok.contains(' ') {                                                                       // | || [B.2] VLA_M5    ||
                hard_errors.push((None, DIAG_META_MISALIGNED, format!(                                               // | || [B.2] VLA_M6    ||
                    concat!(                                                                                         // | || [B.2] VLA_M7    ||
                        "Block 1 M.2 @archetype token '{}' is not a bounded ",                                       // | || [B.2] VLA_M7B   ||
                        "v0.2.0 {} category identifier"), tok, label),                                               // | || [B.2] VLA_M7C   ||
                    "Use bounded category identifiers in @archetype"));                                              // | || [B.2] VLA_M8    ||
                continue;                                                                                            // | || [B.2] VLA_M9    ||
            }                                                                                                        // | || [B.2] VLA_MA    ||
            let root = tok.split('.').next().unwrap_or(tok);                                                         // | || [B.2] VLA_MB    ||
            let allowed = meta_arches.iter().any(|a| a == tok)                                                       // | || [B.2] VLA_MC    ||
                || rules.body_archetypes.iter().any(|a| a == root)                                                   // | || [B.2] VLA_MD    ||
                || quals.iter().any(|q| q == tok);                                                                   // | || [B.2] VLA_ME    ||
            if !allowed {                                                                                            // | || [B.2] VLA_MF    ||
                hard_errors.push((None, DIAG_META_MISALIGNED, format!(                                               // | || [B.2] VLA_MG    ||
                    "Block 1 M.2 @archetype declares unbounded {label} token '{tok}'"),                              // | || [B.2] VLA_MH    ||
                    "Use bounded meta/body/qualifier tokens in @archetype"));                                        // | || [B.2] VLA_MI    ||
            }                                                                                                        // | || [B.2] VLA_MJ    ||
        }                                                                                                            // | || [B.2] VLA_ML    ||
    }                                                                                                                // | || [B.2] VLA_ME2   ||
}                                                                                                                    // | || [B.2] FN_VLAE   ||
/**
 * Collects maturity gaps and legacy upgrade notices across all 4 structural framework grains.
 *
 * # Arguments
 * - `kind`: Classified [`MetadataFileKind`] dispatching pure JSON, Generic, or Vault rules.
 * - `rules`: Active [`RuleSet`] defining standard modules, Z-markers, tags, and M.0/M.9 gates.
 * - `meta`: Extracted Block 1 and Block 5 metadata snapshot.
 * - `pending_md`: `true` for Markdown files holding an explicit `PENDING_*` seal placeholder.
 * - `hard_errors`: Mutable vector upgraded to `DIAG_META_MISALIGNED` for incomplete Vaults.
 * - `gaps`: Mutable vector receiving active structural upgrade gaps.
 * - `legacy_gaps`: Mutable vector receiving backward-compatible `-1:OUTDATED` upgrade notices.
 * - `_open_cols`: Reserved open-border ceiling width for signature symmetry.
 *
 * # Returns
 * `()` after appending all grain-specific gaps and legacy transition notices.
 *
 * # Panics & Invariants
 * Pure in-memory inspection; never panics or mutates `meta`.
 *
 * # Diagnostic & DAR Codes
 * - Incomplete closed Sovereign Vaults emit `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`.
 * - Non-fatal gaps route files cleanly into `[I-META-0106 | Tryte5 245/0xF5 Await]` (`Minimal`)
 *   or `[W-META-0107 | Tryte5 245/0xF5 Await]` (`AlignedOutdated`).
 */                                                                                                                  // | || [B.2] DOC_CGG   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] ALW_CGG   ||
fn collect_grain_gaps(                                                                                               // | || [B.2] FN_CGG    ||
    kind: MetadataFileKind, rules: &RuleSet, meta: &ExtractedMetadata, pending_md: bool,                             // | || [B.2] CGG_A1    ||
    hard_errors: &mut Vec<(Option<usize>, OmniDiagCode, String, &'static str)>,                                      // | || [B.2] CGG_A2    ||
    gaps: &mut Vec<String>, legacy_gaps: &mut Vec<String>, _open_cols: usize,                                        // | || [B.2] CGG_A3    ||
) {                                                                                                                  // | || [B.2] CGG_SIG   ||
    if kind == MetadataFileKind::Json {                                                                              // | || [B.2] CGG_JS0   ||
        for req in ["project", "file", "id", "version", "role", "invariants"] {                                      // | || [B.2] CGG_JS1   ||
            if !meta.tags.contains_key(req) { gaps.push(format!("json-key:{req}")); }                                // | || [B.2] CGG_JS2   ||
        }                                                                                                            // | || [B.2] CGG_JS3   ||
        if !meta.has_m0_index { gaps.push("json-std:m0_index".into()); }                                             // | || [B.2] CGG_JS4   ||
        if !meta.has_m9_contract || meta.metadata_contract_line.is_none() {                                          // | || [B.2] CGG_JS5   ||
            gaps.push("json-std:metadata_contract".into());                                                          // | || [B.2] CGG_JS6   ||
        }                                                                                                            // | || [B.2] CGG_JS7   ||
        if !meta.has_tri_audience { gaps.push("json-std:tri_audience".into()); }                                     // | || [B.2] CGG_JS8   ||
        return;                                                                                                      // | || [B.2] CGG_JSR   ||
    }                                                                                                                // | || [B.2] CGG_JSE   ||
    if kind == MetadataFileKind::Generic {                                                                           // | || [B.2] CGG_GN0   ||
        for req in ["project", "file", "id", "version", "role", "invariants"] {                                      // | || [B.2] CGG_GN1   ||
            if !meta.tags.contains_key(req) { gaps.push(format!("generic-min:@{req}")); }                            // | || [B.2] CGG_GN2   ||
        }                                                                                                            // | || [B.2] CGG_GN3   ||
        if !meta.has_m0_index { gaps.push("generic-std:m0-index".into()); }                                          // | || [B.2] CGG_GN4   ||
        if !meta.has_m9_contract || meta.metadata_contract_line.is_none() {                                          // | || [B.2] CGG_GN5   ||
            gaps.push("generic-std:m9-contract".into());                                                             // | || [B.2] CGG_GN6   ||
        }                                                                                                            // | || [B.2] CGG_GN7   ||
        if !meta.has_tri_audience { gaps.push("generic-std:tri-audience".into()); }                                  // | || [B.2] CGG_GN8   ||
        return;                                                                                                      // | || [B.2] CGG_GNR   ||
    }                                                                                                                // | || [B.2] CGG_GNE   ||
    if kind.supports_vault_140() {                                                                                   // | || [B.2] CGG_V0    ||
        for m in &rules.meta_standard_modules {                                                                      // | || [B.2] CGG_M0    ||
            if !meta.modules_found.contains(m) { gaps.push(format!("module:{m}")); }                                 // | || [B.2] CGG_M1    ||
        }                                                                                                            // | || [B.2] CGG_ME    ||
        if !meta.is_open_border_doc {                                                                                // | || [B.2] CGG_Z0    ||
            for z in &rules.meta_z_markers {                                                                         // | || [B.2] CGG_Z1    ||
                if !meta.z_markers_found.contains(z) { gaps.push(format!("z-relief:{z}")); }                         // | || [B.2] CGG_Z2    ||
            }                                                                                                        // | || [B.2] CGG_Z3    ||
        }                                                                                                            // | || [B.2] CGG_ZE    ||
        for tag in rules.all_standard_metadata_tags() {                                                              // | || [B.2] CGG_T0    ||
            if meta.is_open_border_doc                                                                               // | || [B.2] CGG_T1    ||
                && (matches!(tag, "system" | "chassis" | "scale")                                                    // | || [B.2] CGG_T2    ||
                    || (kind == MetadataFileKind::Md && tag == "author"))                                            // | || [B.2] CGG_T3    ||
            {                                                                                                        // | || [B.2] CGG_T4    ||
                continue;                                                                                            // | || [B.2] CGG_T5    ||
            }                                                                                                        // | || [B.2] CGG_T6    ||
            if !meta.tags.contains_key(tag) { gaps.push(format!("tag:@{tag}")); }                                    // | || [B.2] CGG_T7    ||
        }                                                                                                            // | || [B.2] CGG_TE    ||
        if !meta.has_purpose_dual_audience {                                                                         // | || [B.2] CGG_DU0   ||
            gaps.push("purpose-dual-audience (Everyday + Systems/Architects)".into());                               // | || [B.2] CGG_DU1   ||
        }                                                                                                            // | || [B.2] CGG_DUE   ||
        if meta.has_block5_banner && !meta.has_block5_third_key {                                                    // | || [B.2] CGG_50    ||
            if meta.has_block5_web_echo {                                                                            // | || [B.2] CGG_51    ||
                legacy_gaps.push(                                                                                    // | || [B.2] CGG_52    ||
                    concat!(                                                                                         // | || [B.2] CGG_53A   ||
                        "legacy:block5-web-echo (replace @scripture_web_echo ",                                      // | || [B.2] CGG_53B   ||
                        "with @scripture_third_key)",                                                                // | || [B.2] CGG_53C   ||
                    ).into(),                                                                                        // | || [B.2] CGG_53    ||
                );                                                                                                   // | || [B.2] CGG_53D   ||
            } else if rules.meta_require_block5_web_echo && !pending_md {                                            // | || [B.2] CGG_54    ||
                gaps.push("block5-third-key".into());                                                                // | || [B.2] CGG_55    ||
            }                                                                                                        // | || [B.2] CGG_56    ||
        }                                                                                                            // | || [B.2] CGG_5E    ||
        let req_m0_m9 = matches!(kind,                                                                               // | || [B.2] CGG_R0    ||
            MetadataFileKind::Toml | MetadataFileKind::Slate                                                         // | || [B.2] CGG_R1    ||
            | MetadataFileKind::Frame | MetadataFileKind::Tablet                                                     // | || [B.2] CGG_R1B   ||
            | MetadataFileKind::Cmake | MetadataFileKind::Makefile | MetadataFileKind::C                             // | || [B.2] CGG_R2    ||
            | MetadataFileKind::Rust | MetadataFileKind::Go | MetadataFileKind::Shell                                // | || [B.2] CGG_R3    ||
            | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd);                             // | || [B.2] CGG_R3B   ||
        if req_m0_m9 || meta.is_open_border_doc {                                                                    // | || [B.2] CGG_R4    ||
            let (target, pfx) = if req_m0_m9 && meta.has_140_vault_hull {                                            // | || [B.2] CGG_R5    ||
                (&mut *legacy_gaps, "legacy:")                                                                       // | || [B.2] CGG_R5B   ||
            }                                                                                                        // | || [B.2] CGG_R5C   ||
                else { (&mut *gaps, "") };                                                                           // | || [B.2] CGG_R6    ||
            if rules.meta_require_index_m0 && !meta.has_m0_index {                                                   // | || [B.2] CGG_R7    ||
                target.push(format!("{pfx}m0-index"));                                                               // | || [B.2] CGG_R7B   ||
            }                                                                                                        // | || [B.2] CGG_R7C   ||
            if !meta.is_open_border_doc && rules.meta_require_flow_arrow && !meta.has_flow_arrow {                   // | || [B.2] CGG_R8    ||
                target.push(format!("{pfx}flow-arrow"));                                                             // | || [B.2] CGG_R9    ||
            }                                                                                                        // | || [B.2] CGG_RA    ||
            if rules.meta_require_metadata_contract                                                                  // | || [B.2] CGG_RB    ||
                && (!meta.has_m9_contract || meta.metadata_contract_line.is_none())                                  // | || [B.2] CGG_RC    ||
            {                                                                                                        // | || [B.2] CGG_RD    ||
                target.push(format!("{pfx}m9-contract"));                                                            // | || [B.2] CGG_RE    ||
            }                                                                                                        // | || [B.2] CGG_RF    ||
            if kind == MetadataFileKind::Shell && meta.metadata_contract_line.is_some()                              // | || [B.2] CGG_NL0   ||
                && !meta.has_metadata_contract_no_leak                                                               // | || [B.2] CGG_NL1   ||
            {                                                                                                        // | || [B.2] CGG_NL2   ||
                legacy_gaps.push("legacy:v0.2-metadata-no-leak".into());                                             // | || [B.2] CGG_NL3   ||
            }                                                                                                        // | || [B.2] CGG_NLE   ||
        }                                                                                                            // | || [B.2] CGG_RE2   ||
    }                                                                                                                // | || [B.2] CGG_VE    ||
    let pre_v02_asm = kind == MetadataFileKind::Asm && meta.metadata_contract_line.is_none();                        // | || [B.2] CGG_IHA   ||
    if meta.has_140_vault_hull && !gaps.is_empty() && !pending_md && !pre_v02_asm                                    // | || [B.2] CGG_IH0   ||
        && !matches!(                                                                                                // | || [B.2] CGG_IH1   ||
            kind, MetadataFileKind::Shell | MetadataFileKind::Jsonc                                                  // | || [B.2] CGG_IH1B  ||
                | MetadataFileKind::Yaml | MetadataFileKind::Modelfile                                               // | || [B.2] CGG_IH1C  ||
        )                                                                                                            // | || [B.2] CGG_IH1D  ||
    {                                                                                                                // | || [B.2] CGG_IH2   ||
        hard_errors.push((None, DIAG_META_MISALIGNED, format!(                                                       // | || [B.2] CGG_IH3   ||
            "Incomplete {}-col Sovereign Vault missing: {}",                                                         // | || [B.2] CGG_IH4   ||
            meta.detected_vault_cols, gaps.join(", ")),                                                              // | || [B.2] CGG_IH4B  ||
            "Populate missing Sovereign Vault chambers and tags"));                                                  // | || [B.2] CGG_IH5   ||
    }                                                                                                                // | || [B.2] CGG_IHE   ||
    if matches!(kind,                                                                                                // | || [B.2] CGG_V20   ||
        MetadataFileKind::Toml | MetadataFileKind::Slate                                                             // | || [B.2] CGG_V21   ||
        | MetadataFileKind::Frame | MetadataFileKind::Tablet                                                         // | || [B.2] CGG_V21B  ||
        | MetadataFileKind::Cmake | MetadataFileKind::Makefile | MetadataFileKind::C                                 // | || [B.2] CGG_V22   ||
        | MetadataFileKind::Rust | MetadataFileKind::Go                                                              // | || [B.2] CGG_V23   ||
        | MetadataFileKind::Asm | MetadataFileKind::Ld | MetadataFileKind::Systemd)                                  // | || [B.2] CGG_V23B  ||
        && meta.has_140_vault_hull && hard_errors.is_empty()                                                         // | || [B.2] CGG_V24   ||
    {                                                                                                                // | || [B.2] CGG_V25   ||
        let pairs = meta.metadata_contract_line.as_deref()                                                           // | || [B.2] CGG_V26   ||
            .and_then(parse_contract_kv_tokens).unwrap_or_default();                                                 // | || [B.2] CGG_V26B  ||
        let tier = pairs.iter().find(|(k, _)| k.eq_ignore_ascii_case("schema_tier"))                                 // | || [B.2] CGG_V27   ||
            .map(|(_, v)| v.to_ascii_lowercase());                                                                   // | || [B.2] CGG_V28   ||
        let aud = pairs.iter().find(|(k, _)| k.eq_ignore_ascii_case("audience"))                                     // | || [B.2] CGG_V29   ||
            .map(|(_, v)| v.to_ascii_lowercase());                                                                   // | || [B.2] CGG_V2A   ||
        match tier.as_deref() {                                                                                      // | || [B.2] CGG_V2B   ||
            None => legacy_gaps.push(concat!(                                                                        // | || [B.2] CGG_V2C0  ||
                "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended ",                           // | || [B.2] CGG_V2C1  ||
                "in @metadata_contract)").into()),                                                                   // | || [B.2] CGG_V2C2  ||
            Some("minimum") => gaps.push(                                                                            // | || [B.2] CGG_V2D   ||
                "minimal:schema-tier-minimum (explicit v0.2.0 minimum tier)".into()),                                // | || [B.2] CGG_V2D2  ||
            Some(_) => {}                                                                                            // | || [B.2] CGG_V2E   ||
        }                                                                                                            // | || [B.2] CGG_V2F   ||
        if tier.as_deref() != Some("minimum")                                                                        // | || [B.2] CGG_V2G   ||
            && (aud.as_deref() != Some("tri") || !meta.has_tri_audience)                                             // | || [B.2] CGG_V2G2  ||
        {                                                                                                            // | || [B.2] CGG_V2G3  ||
            legacy_gaps.push(                                                                                        // | || [B.2] CGG_V2H   ||
                "legacy:v0.2-tri-audience (upgrade M.8 & @metadata_contract to audience=tri)"                        // | || [B.2] CGG_V2I   ||
                .into());                                                                                            // | || [B.2] CGG_V2I2  ||
        }                                                                                                            // | || [B.2] CGG_V2J   ||
    }                                                                                                                // | || [B.2] CGG_V2E2  ||
}                                                                                                                    // | || [B.2] FN_CGGE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Coded Finalizer & Helpers | Z=0 FINALIZER ]---------------------------------------------------+ || [B.3] FINALIZE  ||
// || | DOC: WHAT - Emits coded `DIAG_META_*` errors onto `CheckReport` and finalizes quad-state `MetadataTier`.        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Every hard failure carries both a machine Tryte5 DAR code and exact human-readable context.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Builds localized `DarRepairTicket::for_framework_room` & calls `report.push_dar_issue` cleanly.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `finalize_assessment`, Date/Echo Helpers & Status Evaluator ([MIN/REQ]) ]-------------------------- | || [B.3.1] FIN     ||
// || | - - [ Group B.3.1.a: `finalize_assessment`, `is_valid_iso_date_prefix` & `eval_metadata_verify_status` ] - - -  | || [GRP] B.3.1.a   ||
/**
 * Maps a Block 1 [`OmniDiagCode`] and message onto its `(room_id, z_depth, DarRepairTier)`.
 *
 * # Arguments
 * - `code`: Structured `DIAG_META_*` diagnostic code being localized.
 * - `msg`: Human-readable error message used to narrow `DIAG_META_MISALIGNED` to M.2/M.3/M.7/M.9.
 *
 * # Returns
 * Tuple `(room_id, z_depth, DarRepairTier)` pinpointing exact Block 1 room and repair tier.
 *
 * # Panics & Invariants
 * Pure read-only routing table; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * Routes `[E-META-0104 | Tryte5 243/0xF3 Halt]` and M.7 Scripture errors to
 * `Tier3CovenantLocked`, `[E-META-0102 | Tryte5 249/0xF9 TrapBounds]` to `Tier1Mechanical`,
 * and semantic faults (`0101`, `0103`, `0105`) to `Tier2Semantic`.
 */                                                                                                                  // | || [B.3] DOC_DRT   ||
fn dar_room_and_tier_for_meta(code: OmniDiagCode, msg: &str) -> (&'static str, i8, DarRepairTier) {                  // | || [B.3] FN_DRT    ||
    if code == DIAG_META_WX_VIOLATION { return ("M.6", 0, DarRepairTier::Tier3CovenantLocked); }                     // | || [B.3] DRT_WX    ||
    if code == DIAG_META_GEOMETRY_DRIFT { return ("M.0", 1, DarRepairTier::Tier1Mechanical); }                       // | || [B.3] DRT_GE    ||
    if code == DIAG_META_BANNER_MISSING { return ("M.1", 1, DarRepairTier::Tier2Semantic); }                         // | || [B.3] DRT_BN    ||
    if code == DIAG_META_EMPTY_TAG { return ("M.1", 0, DarRepairTier::Tier2Semantic); }                              // | || [B.3] DRT_EM    ||
    if msg.contains("scripture") || msg.contains("OMNI-SEAL") || msg.contains("WEB echo")                            // | || [B.3] DRT_S0    ||
        || msg.contains("witness")                                                                                   // | || [B.3] DRT_S1    ||
    {                                                                                                                // | || [B.3] DRT_S2    ||
        return ("M.7", -1, DarRepairTier::Tier3CovenantLocked);                                                      // | || [B.3] DRT_S3    ||
    }                                                                                                                // | || [B.3] DRT_SE    ||
    if msg.contains("@metadata_contract") { return ("M.9", -1, DarRepairTier::Tier2Semantic); }                      // | || [B.3] DRT_M9    ||
    if msg.contains("@created") || msg.contains("@updated") {                                                        // | || [B.3] DRT_M3    ||
        return ("M.3", 0, DarRepairTier::Tier2Semantic);                                                             // | || [B.3] DRT_M3B   ||
    }                                                                                                                // | || [B.3] DRT_M3C   ||
    ("M.2", 0, DarRepairTier::Tier2Semantic)                                                                       // ==| || [B.3] DRT_DF    ||
}                                                                                                                    // | || [B.3] FN_DRTE   ||
/**
 * Emits all hard DAR tickets onto `report`, grades the quad-state [`MetadataTier`], and
 * builds the completed [`MetadataAssessment`].
 *
 * # Arguments
 * - `path`: Target file path attributed on each emitted DAR ticket.
 * - `extracted`: Owned [`ExtractedMetadata`] snapshot attached to the returned assessment.
 * - `hard_errors`: Accumulated `(line_no, OmniDiagCode, message, action)` fault list.
 * - `gaps`: Accumulated non-fatal upgrade debt gaps (`minimal:*`, `legacy:*`, or standard).
 * - `seal_verified_crypto`: Whether Mode A cryptographic unsealing succeeded.
 * - `rules`: Active [`RuleSet`] governing skeleton admission and vault column targets.
 * - `report`: Mutable [`CheckReport`] receiving emitted DAR issues and tier tally.
 * - `open_ceiling_cols`: Expected open-border width (`100`) for open-border docs.
 *
 * # Returns
 * Completed [`MetadataAssessment`] with finalized [`MetadataTier`].
 *
 * # Panics & Invariants
 * Always calls `report.record_metadata_tier(tier)` exactly once per audited file; never panics.
 *
 * # Diagnostic & DAR Codes
 * Non-empty `hard_errors` emits `CheckReport::push_dar_issue` tickets (`E-META-0101..0105`)
 * and grades `Misaligned`; zero errors grade `Standard`, `Minimal` (`I-META-0106`), or
 * `AlignedOutdated` (`W-META-0107`).
 */                                                                                                                  // | || [B.3] DOC_FIN   ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.3] ALW_FIN   ||
fn finalize_assessment(                                                                                              // | || [B.3] FN_FIN    ||
    path: &Path, extracted: ExtractedMetadata,                                                                       // | || [B.3] FIN_A1    ||
    hard_errors: Vec<(Option<usize>, OmniDiagCode, String, &'static str)>, gaps: Vec<String>,                        // | || [B.3] FIN_A2    ||
    seal_verified_crypto: bool, rules: &RuleSet, report: &mut CheckReport, open_ceiling_cols: usize,                 // | || [B.3] FIN_A3    ||
) -> MetadataAssessment {                                                                                            // | || [B.3] FIN_SIG   ||
    let matched_ob = extracted.is_open_border_doc                                                                    // | || [B.3] FIN_MOB   ||
        && extracted.detected_vault_cols == open_ceiling_cols;                                                       // | || [B.3] FIN_MOB2  ||
    let is_trans_140 = extracted.has_140_vault_hull && !matched_ob                                                   // | || [B.3] FIN_T0    ||
        && extracted.detected_vault_cols != 0 && extracted.detected_vault_cols != rules.vault_cols;                  // | || [B.3] FIN_T1    ||
    let has_legacy_gap = gaps.iter().any(|g| g.starts_with("legacy:"));                                              // | || [B.3] FIN_LG    ||
    let only_min_gaps = !gaps.is_empty() && gaps.iter().all(|g| g.starts_with("minimal:"));                          // | || [B.3] FIN_MG    ||
    let is_legacy_rev5 = !extracted.has_skeleton_marker && !extracted.is_structured_json                             // | || [B.3] FIN_LR0   ||
        && (extracted.bare_date_line.is_some() || extracted.has_purpose_dual_audience                                // | || [B.3] FIN_LR1   ||
            || extracted.tags.len() > rules.meta_minimal_max_tags);                                                  // | || [B.3] FIN_LR2   ||
    let tier = if !hard_errors.is_empty() {                                                                          // | || [B.3] FIN_H0    ||
        for (line_no, code, msg, action) in hard_errors {                                                            // | || [B.3] FIN_H1    ||
            let (room, z, rtier) = dar_room_and_tier_for_meta(code, &msg);                                           // | || [B.3] FIN_H1A   ||
            let ticket = DarRepairTicket::for_framework_room(                                                        // | || [B.3] FIN_H1B   ||
                code, 1, room, line_no, Some(z), rtier, action,                                                      // | || [B.3] FIN_H1B2  ||
            );                                                                                                       // | || [B.3] FIN_H1B3  ||
            report.push_dar_issue(path, line_no, Severity::Error, ticket, msg);                                      // | || [B.3] FIN_H2    ||
        }                                                                                                            // | || [B.3] FIN_H3    ||
        MetadataTier::Misaligned                                                                                     // | || [B.3] FIN_H4    ||
    } else if gaps.is_empty() {                                                                                      // | || [B.3] FIN_S     ||
        MetadataTier::Standard                                                                                       // | || [B.3] FIN_SR    ||
    } else if only_min_gaps && rules.meta_allow_minimal_skeleton && !is_trans_140                                    // | || [B.3] FIN_M0    ||
        && extracted.bare_date_line.is_none()                                                                        // | || [B.3] FIN_M1    ||
    {                                                                                                                // | || [B.3] FIN_M2    ||
        MetadataTier::Minimal                                                                                        // | || [B.3] FIN_MR    ||
    } else if extracted.is_structured_json && !has_legacy_gap {                                                      // | || [B.3] FIN_JM    ||
        MetadataTier::Minimal                                                                                        // | || [B.3] FIN_JMR   ||
    } else if !rules.meta_allow_minimal_skeleton || is_trans_140                                                     // | || [B.3] FIN_O0    ||
        || is_legacy_rev5 || has_legacy_gap                                                                          // | || [B.3] FIN_O0B   ||
    {                                                                                                                // | || [B.3] FIN_O0C   ||
        MetadataTier::AlignedOutdated                                                                                // | || [B.3] FIN_OR    ||
    } else {                                                                                                         // | || [B.3] FIN_M3    ||
        MetadataTier::Minimal                                                                                        // | || [B.3] FIN_MR2   ||
    };                                                                                                               // | || [B.3] FIN_TE    ||
    report.record_metadata_tier(tier);                                                                               // | || [B.3] FIN_REC   ||
    MetadataAssessment { tier, extracted, gaps, seal_verified_crypto }                                             // ==| || [B.3] FIN_RET   ||
}                                                                                                                    // | || [B.3] FN_FINE   ||
/**
 * Checks whether a trimmed metadata date string starts with a valid `YYYY-MM-DD` ISO prefix.
 *
 * # Arguments
 * - `val`: Raw `@created` or `@updated` string value.
 *
 * # Returns
 * `true` when the first 10 ASCII bytes match `YYYY-MM-DD` with `MM` in `1..=12` and `DD` in
 * `1..=31`; `false` otherwise.
 *
 * # Panics & Invariants
 * Guards short (`< 10` bytes) and non-ASCII inputs before slicing; never panics on UTF-8.
 *
 * # Diagnostic & DAR Codes
 * Invalid prefixes trigger `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`
 * (`DIAG_META_MISALIGNED`) in [`verify_dates_and_seals`].
 */                                                                                                                  // | || [B.3] DOC_ISO   ||
fn is_valid_iso_date_prefix(val: &str) -> bool {                                                                     // | || [B.3] FN_ISO    ||
    let t = val.trim();                                                                                              // | || [B.3] ISO_T     ||
    if t.len() < 10 || !t.is_ascii() { return false; }                                                               // | || [B.3] ISO_L     ||
    let b = t.as_bytes();                                                                                            // | || [B.3] ISO_B     ||
    if !(b[0..4].iter().all(u8::is_ascii_digit) && b[4] == b'-'                                                      // | || [B.3] ISO_C0    ||
        && b[5..7].iter().all(u8::is_ascii_digit)                                                                    // | || [B.3] ISO_C0B   ||
        && b[7] == b'-' && b[8..10].iter().all(u8::is_ascii_digit))                                                  // | || [B.3] ISO_C1    ||
    {                                                                                                                // | || [B.3] ISO_C2    ||
        return false;                                                                                                // | || [B.3] ISO_C3    ||
    }                                                                                                                // | || [B.3] ISO_CE    ||
    let mon: u8 = t[5..7].parse().unwrap_or(0);                                                                      // | || [B.3] ISO_M     ||
    let day: u8 = t[8..10].parse().unwrap_or(0);                                                                     // | || [B.3] ISO_D     ||
    (1..=12).contains(&mon) && (1..=31).contains(&day)                                                               // | || [B.3] ISO_RET   ||
}                                                                                                                    // | || [B.3] FN_ISOE   ||
/**
 * Checks whether a Block 5 witness line contains the primary Scripture reference citation.
 *
 * # Arguments
 * - `echo_line`: Cleaned Block 5 third-key or legacy WEB witness line.
 * - `kjv_or_web_ref`: Canonical citation string (composite `+` citations match their first part).
 *
 * # Returns
 * `true` when `echo_line` contains the trimmed primary reference substring.
 *
 * # Panics & Invariants
 * Pure read-only substring check; never panics.
 *
 * # Diagnostic & DAR Codes
 * Mismatches trigger `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` inside
 * [`verify_seal_binding`].
 */                                                                                                                  // | || [B.3] DOC_ECM   ||
fn echo_matches_reference(echo_line: &str, kjv_or_web_ref: &str) -> bool {                                           // | || [B.3] FN_ECM    ||
    let first_part = kjv_or_web_ref.split('+').next().unwrap_or(kjv_or_web_ref).trim();                              // | || [B.3] ECM_1     ||
    echo_line.contains(first_part)                                                                                   // | || [B.3] ECM_2     ||
}                                                                                                                    // | || [B.3] FN_ECME   ||
/**
 * Resolves the file's `@group` tag from extracted metadata or the default Scripture ledger.
 *
 * # Arguments
 * - `meta`: Extracted Block 1 metadata carrying optional inline `group`.
 * - `file_id`: Canonical Block 1 `@id` used as fallback ledger lookup key.
 *
 * # Returns
 * `Some(group)` from `meta.group` or ledger lookup, or `None` when neither declares a group.
 *
 * # Panics & Invariants
 * Read-only lookup falling back cleanly when ledger is absent; never panics.
 *
 * # Diagnostic & DAR Codes
 * `None` during V1/V2 seal verification triggers
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]` (`DIAG_META_MISALIGNED`).
 */                                                                                                                  // | || [B.3] DOC_RGT   ||
fn resolve_group_tag(meta: &ExtractedMetadata, file_id: &str) -> Option<String> {                                    // | || [B.3] FN_RGT    ||
    meta.group.clone().or_else(|| group_for_file_id_from_default_ledger(file_id))                                    // | || [B.3] RGT_1     ||
}                                                                                                                    // | || [B.3] FN_RGTE   ||
/**
 * Projects a [`MetadataAssessment`] into its quad-state [`MetadataVerifyStatus`].
 *
 * # Arguments
 * - `assessment`: Completed Block 1 [`MetadataAssessment`] to classify.
 *
 * # Returns
 * [`MetadataVerifyStatus::Proceed`] for `Standard`, [`MetadataVerifyStatus::Await`] for
 * `Minimal` or `AlignedOutdated`, and [`MetadataVerifyStatus::Rollback`] for `Misaligned`.
 *
 * # Panics & Invariants
 * Pure exhaustive match over `assessment.tier`; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * - `MetadataTier::Standard` -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 * - `MetadataTier::Minimal` / `AlignedOutdated` -> `[I-META-0106 | Tryte5 245/0xF5 Await]` /
 *   `[W-META-0107 | Tryte5 245/0xF5 Await]`
 * - `MetadataTier::Misaligned` -> `Rollback` (`[E-META-0101..0105]`)
 */                                                                                                                  // | || [B.3] DOC_EVV   ||
#[must_use]                                                                                                          // | || [B.3] MU_EVV    ||
pub fn eval_metadata_verify_status(assessment: &MetadataAssessment) -> MetadataVerifyStatus {                        // | || [B.3] FN_EVV    ||
    match assessment.tier {                                                                                          // | || [B.3] EVV_MT    ||
        MetadataTier::Standard => MetadataVerifyStatus::Proceed,                                                   // ==| || [B.3] EVV_P     ||
        MetadataTier::Minimal | MetadataTier::AlignedOutdated => MetadataVerifyStatus::Await,                        // | || [B.3] EVV_A     ||
        MetadataTier::Misaligned => MetadataVerifyStatus::Rollback,                                                  // | || [B.3] EVV_R     ||
    }                                                                                                                // | || [B.3] EVV_MTE   ||
}                                                                                                                    // | || [B.3] FN_EVVE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Grades every file's Block 1 header cleanly and explains exactly what needs repair.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Upgrades bare string errors to structured `DIAG_META_0101..0105` DAR tickets     : || [B.4] INTERMED  ||
// ||   :   while preserving every existing substring and adding honest Shell/JSON/JSONC/Generic grading.               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x04`) verifier leaf strictly downward over Rungs `1..5` &    : || [B.4] ENGINE    ||
// ||   :   `metadata::{types,scan}` (`no_leak=true`) with zero upward `auditors::cmake` dependencies.                  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true | zero_unsafe=true : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Metadata Verify 4x4     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Metadata Verifier DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-6A (`0x04`) Block 1 verifier calipers, self-audit, tests & 16B Proof Sheet.     | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers locking `types` + `scan` seals, Rev 5 & 12B/16B.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `metadata_verify_self_audit` proving 4-tier grading + coded DAR emission.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `metadata_verify_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying `DIAG_META_0101..0105`.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `metadata_verify_proof_sheet` (16B POD, 1x eval, baton `0x04`).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Minimal/Outdated) | -1:ROLLBACK (E-META-0101..0105) | NULL:HALT (0108).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Verifier Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks `METADATA_TYPES_SEALED`, `METADATA_SCAN_SEALED`, Rev 5, baton `0x04` & 12B/16B PODs.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers prevent verifier baton or ABI drift before runtime.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions paired with `const fn metadata_verify_static_proof()`. | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, Baton & POD Assertions ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Rung-6A Verifier Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(METADATA_TYPES_SEALED == 1 && metadata_types_static_proof());                                // ==| || [A.1] LOW_1     ||
const _: () = assert!(METADATA_SCAN_SEALED == 1 && metadata_scan_static_proof());                                  // ==| || [A.1] LOW_2     ||
const _: () = assert!(METADATA_VERIFY_REV == 5 && METADATA_VERIFY_BATON_BIT == 0x04);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(core::mem::size_of::<MetadataVerifyFlightCard>() == 12);                                     // ==| || [A.1] FC_PIN    ||
const _: () = assert!(core::mem::size_of::<MetadataVerifyProofSheet>() == 16);                                     // ==| || [A.1] PS_PIN    ||
/**
 * Returns `true` when all static Rung-6A `metadata::verify` invariants hold at compile time.
 *
 * # Arguments
 * None (evaluates lower `types`/`scan` seals, `Rev 5`, baton `0x04`, and `size_of` calipers).
 *
 * # Returns
 * `true` when all static Rung-6A verifier interlocks and 12B/16B `#[repr(C)]` POD sizes match.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation or disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * Any failure maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` inside
 * [`metadata_verify_self_audit`] and [`metadata_verify_proof_sheet`].
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn metadata_verify_static_proof() -> bool {                                                                // | || [A.1] FN_SP     ||
    METADATA_TYPES_SEALED == 1 && METADATA_SCAN_SEALED == 1                                                          // | || [A.1] SP_1      ||
        && metadata_types_static_proof() && metadata_scan_static_proof()                                             // | || [A.1] SP_2      ||
        && METADATA_VERIFY_REV == 5 && METADATA_VERIFY_BATON_BIT == 0x04                                             // | || [A.1] SP_3      ||
        && core::mem::size_of::<MetadataVerifyFlightCard>() == 12                                                    // | || [A.1] SP_4      ||
        && core::mem::size_of::<MetadataVerifyProofSheet>() == 16                                                  // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Quad-State Block 1 Self-Audit) | Z=0 AUDIT ]------------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies Minimal (`0:MINIMAL`), Legacy (`-1:OUTDATED`), Misaligned (`DIAG_META_*`) & W^X traps.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 1 verifier grades every tier accurately and emits structured DAR codes in memory.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `audit_metadata_with_rules` probes returning `Err("[E-META-0108] ...")` on drift.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Quad-State & Coded DAR Self-Audit (`metadata_verify_self_audit`) ([MIN/REQ]) ]--------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `metadata_verify_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying Block 1 quad-state grading and coded DAR codes.
 *
 * # Arguments
 * None (probes skeleton `0:MINIMAL`, legacy `-1:OUTDATED`, and misaligned DAR tickets in memory).
 *
 * # Returns
 * `Ok(())` when all three quad-state tiers and `DIAG_META_MISALIGNED` DAR tickets verify cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` if any tier classification or DAR ticket lookup drifts.
 *
 * # Panics & Invariants
 * Read-only in-memory probes with zero filesystem access; never panics.
 *
 * # Diagnostic & DAR Codes
 * Verifier self-audit failure escalates to `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn metadata_verify_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] FN_SA     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let skel = concat!(                                                                                              // | || [A.2] SA_SK     ||
        "// BLOCK 1:\n// @id omnicode.skeleton\n// BLOCK 2:\n",                                                      // | || [A.2] SA_SK1    ||
        "// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                                                   // | || [A.2] SA_SK2    ||
    );                                                                                                               // | || [A.2] SA_SK3    ||
    let mut r_sk = CheckReport::default();                                                                           // | || [A.2] SA_RSK    ||
    let a_sk = audit_metadata_with_rules(                                                                            // | || [A.2] SA_ASK    ||
        Path::new("sk.rs"), skel, MetadataFileKind::Rust, &rules, &mut r_sk,                                         // | || [A.2] SA_ASK1   ||
    );                                                                                                               // | || [A.2] SA_ASK2   ||
    if a_sk.tier != MetadataTier::Minimal || r_sk.error_count() != 0 {                                               // | || [A.2] SA_C1     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E1     ||
            "[E-META-0108] metadata self-audit failed: ",                                                            // | || [A.2] SA_E1B    ||
            "clean skeleton did not yield 0:MINIMAL"                                                                 // | || [A.2] SA_E1C    ||
        ));                                                                                                          // | || [A.2] SA_E1D    ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let leg = concat!(                                                                                               // | || [A.2] SA_LG0    ||
        "// BLOCK 1:\n// @version 0.1.3-dev\n// @date 2026-11-21\n",                                                 // | || [A.2] SA_LG1    ||
        "// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",                                                      // | || [A.2] SA_LG2    ||
    );                                                                                                               // | || [A.2] SA_LGE    ||
    let mut r_lg = CheckReport::default();                                                                           // | || [A.2] SA_RLG    ||
    let a_lg = audit_metadata_with_rules(                                                                            // | || [A.2] SA_ALG    ||
        Path::new("lg.rs"), leg, MetadataFileKind::Rust, &rules, &mut r_lg,                                          // | || [A.2] SA_ALG1   ||
    );                                                                                                               // | || [A.2] SA_ALG2   ||
    if a_lg.tier != MetadataTier::AlignedOutdated || r_lg.error_count() != 0 {                                       // | || [A.2] SA_C2     ||
        return Err(concat!(                                                                                          // | || [A.2] SA_E2     ||
            "[E-META-0108] metadata self-audit failed: ",                                                            // | || [A.2] SA_E2B    ||
            "clean legacy did not yield -1:OUTDATED"                                                                 // | || [A.2] SA_E2C    ||
        ));                                                                                                          // | || [A.2] SA_E2D    ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let bad = concat!(                                                                                               // | || [A.2] SA_BD     ||
        "// BLOCK 1:\n// @created bad-date\n// @scripture_kjv Gen 1:1\n",                                            // | || [A.2] SA_BD1    ||
        "// BLOCK 2:\n// BLOCK 5:\n",                                                                                // | || [A.2] SA_BD2    ||
    );                                                                                                               // | || [A.2] SA_BD     ||
    let mut r_bd = CheckReport::default();                                                                           // | || [A.2] SA_RBD    ||
    let a_bd = audit_metadata_with_rules(                                                                            // | || [A.2] SA_ABD    ||
        Path::new("bd.rs"), bad, MetadataFileKind::Rust, &rules, &mut r_bd,                                          // | || [A.2] SA_ABD1   ||
    );                                                                                                               // | || [A.2] SA_ABD2   ||
    if a_bd.tier != MetadataTier::Misaligned                                                                         // | || [A.2] SA_C3     ||
        || !r_bd.has_diag_code(DIAG_META_MISALIGNED)                                                                 // | || [A.2] SA_C3B    ||
        || r_bd.first_dar_ticket(DIAG_META_MISALIGNED).is_none()                                                     // | || [A.2] SA_C3C    ||
    {                                                                                                                // | || [A.2] SA_C3D    ||
        return Err("[E-META-0108] metadata self-audit failed: broken metadata missed DAR ticket");                   // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `metadata_verify_triad_gate` over `Option<&MetadataAssessment>` & publishes `DAR_MAP`.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if verifier self-audit breaks before Block 5 commits assessment results.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `metadata_verify_self_audit` + `eval_metadata_verify_status` cleanly.                      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `metadata_verify_triad_gate` & O(1) DAR Fault Localization ] - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&MetadataAssessment>` cleanly.
 *
 * # Arguments
 * - `assessment`: Optional Block 1 [`MetadataAssessment`] (`None` checks standby readiness).
 *
 * # Returns
 * [`MetadataVerifyStatus::Halt`] on self-audit failure, [`eval_metadata_verify_status`] for
 * `Some(a)`, or [`MetadataVerifyStatus::Proceed`] for `None` standby.
 *
 * # Panics & Invariants
 * Fails closed before inspecting `assessment` if [`metadata_verify_self_audit`] fails; never
 * panics.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`
 * - Misaligned tier -> `Rollback` (`[E-META-0101..0105]`)
 * - Standard tier or `None` standby -> `+1:PROCEED` (`Tryte5 246/0xF6 Proceed`)
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn metadata_verify_triad_gate(assessment: Option<&MetadataAssessment>) -> MetadataVerifyStatus {                 // | || [A.3] FN_TG     ||
    if metadata_verify_self_audit().is_err() { return MetadataVerifyStatus::Halt; }                                  // | || [A.3] TG_HL     ||
    match assessment {                                                                                               // | || [A.3] TG_MT     ||
        Some(a) => eval_metadata_verify_status(a),                                                                   // | || [A.3] TG_SM     ||
        None => MetadataVerifyStatus::Proceed,                                                                     // ==| || [A.3] TG_NN     ||
    }                                                                                                                // | || [A.3] TG_MTE    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Metadata Verifier Signal Semantics                  | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=verify_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5                | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests verifying coded `DIAG_META_0101..0105` & 4-grain tiers.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms W^X, JSON, JSONC, Shell & Generic grading alongside `16B` Proof Sheet & Commit Law.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Metadata Verifier Unit Tests ([STD]) ]----------------------------------------- | || [A.4.1] UNIT    ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean `0:MINIMAL` pure JSON verification.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a well-formed pure JSON file grades `Minimal` with `0` hard errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if pure JSON triggers spurious hard errors or wrong tier.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean JSON rests at `[I-META-0106 | Tryte5 245/0xF5 Await]` (`0` errors).
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_metadata_verify_sec1_always_pass_minimal_json_and_generic() {                                            // | || [A.4] T1_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_RL     ||
        let js = concat!(                                                                                            // | || [A.4] T1_JS0    ||
            "{\n  \"block_1_metadata\": {\n    \"project\": \"Omni\",\n    \"file\": \"a.json\",\n",                 // | || [A.4] T1_JS1    ||
            "    \"id\": \"a.id\",\n    \"version\": \"0.2.0-dev\",\n    \"role\": \"cfg\",\n",                      // | || [A.4] T1_JS2    ||
            "    \"invariants\": []\n  },\n  \"block_5_closing\": {}\n}\n",                                          // | || [A.4] T1_JS3    ||
        );                                                                                                           // | || [A.4] T1_JSE    ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T1_RP     ||
        let a = audit_metadata_with_rules(                                                                           // | || [A.4] T1_AUD    ||
            Path::new("a.json"), js, MetadataFileKind::Json, &rules, &mut rep,                                       // | || [A.4] T1_AUD1   ||
        );                                                                                                           // | || [A.4] T1_AUD2   ||
        assert_eq!(a.tier, MetadataTier::Minimal);                                                                   // | || [A.4] T1_A1     ||
        assert_eq!(rep.error_count(), 0);                                                                            // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test confirming coded W^X and missing-banner errors fire.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a `#!` TOML file records both `DIAG_META_WX_VIOLATION` and `BANNER_MISSING`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if passive-data W^X or banner checks fail to emit DAR codes.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-META-0104 | Tryte5 243/0xF3 Halt]` and
     * `[E-META-0101 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_metadata_verify_sec2_never_fail_coded_wx_and_banner_errors() {                                           // | || [A.4] T2_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_RL     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        let _ = audit_metadata_with_rules(                                                                           // | || [A.4] T2_A1     ||
            Path::new("x.toml"), "#!/bin/sh\n", MetadataFileKind::Toml, &rules,                                      // | || [A.4] T2_A1B    ||
            &mut r1);                                                                                                // | || [A.4] T2_A2     ||
        assert!(r1.has_diag_code(DIAG_META_WX_VIOLATION));                                                           // | || [A.4] T2_CK1    ||
        assert!(r1.has_diag_code(DIAG_META_BANNER_MISSING));                                                         // | || [A.4] T2_CK2    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test confirming Shell scripts legally allow Line-1 `#!`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a `#!` `.sh` script avoids `DIAG_META_WX_VIOLATION` and grades `Minimal`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if Shell W^X exemption regresses.
     *
     * # Diagnostic & DAR Codes
     * Confirms Shell scripts never trip `[E-META-0104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_metadata_verify_sec3_invariants_shell_allows_shebang() {                                                 // | || [A.4] T3_FN     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let sh = "#!/usr/bin/env bash\n# BLOCK 1:\n# @id sh.test\n# BLOCK 5:\n";                                     // | || [A.4] T3_SH     ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T3_RP     ||
        let a = audit_metadata_with_rules(                                                                           // | || [A.4] T3_AUD    ||
            Path::new("t.sh"), sh, MetadataFileKind::Shell, &rules, &mut rep,                                        // | || [A.4] T3_AUD1   ||
        );                                                                                                           // | || [A.4] T3_AUD2   ||
        assert!(!rep.has_diag_code(DIAG_META_WX_VIOLATION));                                                         // | || [A.4] T3_CK1    ||
        assert_eq!(a.tier, MetadataTier::Minimal);                                                                   // | || [A.4] T3_CK2    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying verifier Proof Sheet and `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `metadata_verify_proof_sheet` sets `0x000F`, readiness holds, and commit clears.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if Proof Sheet baton or Commit Law fails.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_metadata_verify_sec4_emergence_proof_sheet_and_commit() {                                                // | || [A.4] T4_FN     ||
        let ps = metadata_verify_proof_sheet(None);                                                                  // | || [A.4] T4_PS     ||
        let card = metadata_verify_flight_card(None);                                                                // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_metadata_verify_ready());                                                                         // | || [A.4] T4_RD     ||
        assert_eq!(commit_metadata_verify_baton(&card), Ok(METADATA_VERIFY_BATON_BIT));                              // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `MetadataVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `metadata/mod.rs` verify `verify.rs` in O(1) without cascading re-evaluations.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `metadata_verify_flight_card` and `is_metadata_verify_ready`.                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `metadata_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `metadata::verify` criteria once (`1x`) and synthesizes a 16B
 * [`MetadataVerifyProofSheet`].
 *
 * # Arguments
 * - `assessment`: Optional Block 1 [`MetadataAssessment`] evaluated for Section 3 status.
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`MetadataVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 108` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`) on halt or
 *   `105` (`[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`) on rollback.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn metadata_verify_proof_sheet(                                                                                  // | || [A.5] FN_PS     ||
    assessment: Option<&MetadataAssessment>,                                                                         // | || [A.5] FN_PS1    ||
) -> MetadataVerifyProofSheet {                                                                                      // | || [A.5] FN_PS2    ||
    let s1: i8 = if metadata_verify_static_proof() { 1 } else { -2 };                                                // | || [A.5] PS_S1     ||
    let s2: i8 = if metadata_verify_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S30    ||
        assessment.map_or(1, |a| eval_metadata_verify_status(a) as i8)                                               // | || [A.5] PS_S31    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S32    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && METADATA_VERIFY_SEALED == 1 { s3 } else { -2 };                            // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 == -2 { 108 } else if t4 == -1 { 105 } else { 0 };                                          // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (METADATA_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                        // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_E2     ||
    MetadataVerifyProofSheet {                                                                                       // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves Block 1 checks grade cleanly with zero false errors on JSON, Shell & .gitignore : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 5 compile-time calipers, quad-state self-audit & 16B Proof Sheet.          : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x04`) `rust_audit.lib` bench releasing `0x04` baton strictly : || [A.6] ENGINE    ||
// ||   :   when all coded `DIAG_META_*` and 4-grain verification proofs clear (`no_leak=true`).                        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `metadata_verify_flight_card` & `is_metadata_verify_ready`.                | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_metadata_verify_rail` & `project_metadata_verify_tryte5`.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `METADATA_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_metadata_verify` & `commit_metadata_verify_baton`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `MetadataVerifyFlightCard` via 1x `metadata_verify_proof_sheet` & readiness gate.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and exposes gap/crypto telemetry.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `metadata_verify_flight_card` & `is_metadata_verify_ready` ([MIN/REQ]) ]--------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`MetadataVerifyFlightCard`] by evaluating
 * [`metadata_verify_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `assessment`: Optional Block 1 [`MetadataAssessment`] (`None` for standby probe).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`MetadataVerifyFlightCard`] capturing error count, gap count,
 * live crypto verification flag, and both CPI-/SI rails.
 *
 * # Panics & Invariants
 * Single-pass synthesis avoiding double evaluation of Block 4 checks; saturates gap count.
 *
 * # Diagnostic & DAR Codes
 * - Misaligned tier -> `micro_si = -1` (`[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`)
 * - Self-audit halt -> `macro_cpi = -2`, `micro_si = -2` (`[E-META-0108 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn metadata_verify_flight_card(                                                                                  // | || [C.1] FN_FC     ||
    assessment: Option<&MetadataAssessment>,                                                                         // | || [C.1] FN_FC1    ||
) -> MetadataVerifyFlightCard {                                                                                      // | || [C.1] FN_FC2    ||
    let ps = metadata_verify_proof_sheet(assessment);                                                                // | || [C.1] FC_PS     ||
    let errs = assessment.map_or(0, |a| u32::from(a.tier == MetadataTier::Misaligned));                              // | || [C.1] FC_ER     ||
    let gaps = assessment.map_or(0, |a| u32::try_from(a.gaps.len()).unwrap_or(u32::MAX));                            // | || [C.1] FC_GP     ||
    let crypto = assessment.map_or(0, |a| u8::from(a.seal_verified_crypto));                                         // | || [C.1] FC_CR     ||
    MetadataVerifyFlightCard {                                                                                       // | || [C.1] FC_0      ||
        error_count: errs, gap_count: gaps, macro_cpi: if ps.validity > 0 { 1 } else { -2 },                         // | || [C.1] FC_1      ||
        micro_si: ps.t4_verdict, crypto_verified: crypto, reserved: 0,                                               // | || [C.1] FC_2      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `metadata::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `metadata_verify_proof_sheet(None)` in standby mode).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-META-0108 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_metadata_verify_ready() -> bool {                                                                          // | || [C.1] FN_RD     ||
    metadata_verify_proof_sheet(None).earned_baton != 0                                                            // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `MetadataVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps verifier telemetry uniform with Track 0 Tryte5 (`243..246`) and CPI-SI Double-Rail labels.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_metadata_verify_rail` & `project_metadata_verify_tryte5` ] - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`MetadataVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataVerifyFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-META-0108 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-META-0105 | Tryte5 251/0xFB TrapParityCrc]`, `0` -> `[I-META-0106 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_metadata_verify_rail(card: &MetadataVerifyFlightCard) -> &'static str {                         // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`MetadataVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataVerifyFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` over `card.micro_si`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_metadata_verify_tryte5(card: &MetadataVerifyFlightCard) -> u8 {                                 // | || [C.2] FN_T5     ||
    match card.micro_si { 1 => 246, 0 => 245, -1 => 244, _ => 243 }                                                // ==| || [C.2] T5_RET    ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `METADATA_VERIFY_SEALED = 1` consumed by `metadata/mod.rs`.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton rollup `0x01 | 0x02 | 0x04 == 0x07` inside `metadata/mod.rs`.             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `metadata/mod.rs` `A.1`.             | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `METADATA_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Rung-6A `metadata::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify verifier invariants; consumed by
 * `metadata/mod.rs` to compute `METADATA_FULL_MASK == 0x07` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-META-0108 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const METADATA_VERIFY_SEALED: u32 = 1;                                                                         // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `METADATA_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when hard verification errors or self-audit halt states are present.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_metadata_verify` pure predicate gating `commit_metadata_verify_baton`.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_metadata_verify` & `commit_metadata_verify_baton` ] - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `error_count == 0`, `macro_cpi > 0`, `micro_si >= 0`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_metadata_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-META-0108 | Tryte5 243/0xF3 Halt]` in [`commit_metadata_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_metadata_verify(card: &MetadataVerifyFlightCard) -> bool {                                   // | || [C.4] FN_CAN    ||
    card.error_count == 0 && card.macro_cpi > 0 && card.micro_si >= 0 && card.reserved == 0                        // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_metadata_verify`] before releasing
 * `METADATA_VERIFY_BATON_BIT` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`MetadataVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(METADATA_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("[E-META-0108] ...")` whenever [`can_commit_metadata_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-META-0108 | Tryte5 243/0xF3 Halt]` (`DIAG_META_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_metadata_verify_baton(                                                                           // | || [C.4] FN_CMT    ||
    card: &MetadataVerifyFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT2   ||
    if can_commit_metadata_verify(card) { Ok(METADATA_VERIFY_BATON_BIT) }                                            // | || [C.4] CMT_OK    ||
    else { Err("[E-META-0108] metadata::verify commit law refused baton release") }                                // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Block 1 checking with honest maturity grades and clear repair pointers.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Emits coded `DIAG_META_0101..0105` DAR tickets across all 16 file kinds cleanly. : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-6A (`0x04`) leaf closing with 12B/16B PODs & ALGO-02 V2 witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Block 1 `+1:STANDARD` & ALGO-02 witness clear with zero errors (`0x04`).   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Clean `0:MINIMAL` or `-1:OUTDATED` Block 1 resting with zero hard errors.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing banners, empty tags, bad dates, or seal drift emit `DIAG_META_*`.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Passive `wx_safe` `#!` breach or self-audit failure stops closed (`0108`). : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 24:31 (open:WEB) [C2.136[0+--0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "He said, "Come in, you blessed of Yahweh. Why do you stand outside? For I have prepared the house, and     : || [C.5] 3RD_TXT   ||
// ||   :    room for the camels."                                                                                      : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
